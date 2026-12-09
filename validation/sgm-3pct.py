#!/usr/bin/env python3
"""Prospective 3% maximum regression gate, fixed paired fresh processes."""
import argparse
import hashlib
import importlib.util
import json
import math
import os
import pathlib
import re
import shutil
import statistics
import sys
import time
import unittest

LIMIT=3.0
BLOCKS=16
PER_JOB=4
T_ONE=1.753050356 # one-sided 95%, df=15
T_TWO=2.131449546 # two-sided 95%, df=15
METRICS=("wall_ns","p50","p95","prep_us","announce_ns","pack_ns","gpu_interval_us")
OLD_RUN="48185514752"
OLD_SHA="550c8fa7514c24984d0e3a18c335b62268861a57"
BASE="9a35cea47d2a99a052de46bb61a2489fb7200456"
CANDIDATE="7767df2c8428ba0705ab5c7b7ec57ee1bf1afab3"

def load(name,path):
	s=importlib.util.spec_from_file_location(name,path)
	m=importlib.util.module_from_spec(s)
	s.loader.exec_module(m)
	return m

def digest(path):
	with path.open("rb") as f:
		return hashlib.file_digest(f,"sha256").hexdigest()

def verify_original(root):
	m=json.loads((root/"manifest.json").read_text())
	assert m["queue_sha"]==OLD_SHA and m["run_id"]==OLD_RUN and m["producer_attempt"]==1
	assert m["producer_repository"]==os.environ["GITHUB_REPOSITORY"]
	assert m["source_manifest_sha256"]==digest(pathlib.Path("original-build.json"))
	payload=root/"payload"
	inventory={p.relative_to(payload).as_posix():{"size":p.stat().st_size,"sha256":digest(p)} for p in payload.rglob("*") if p.is_file()}
	assert inventory==m["files"]
	for mode,source in (("baseline",BASE),("semantic",CANDIDATE)):
		fields=dict(line.split("=",1) for line in (payload/f"{mode}-source.txt").read_text(encoding="utf-8-sig").splitlines())
		assert fields["source"]==source and fields["sha256"]==digest(payload/f"{mode}.exe")
	original=json.loads(pathlib.Path("original-build.json").read_text())
	new=json.loads(pathlib.Path("job/windows-build.json").read_text())
	assert {k:v for k,v in original.items() if k!="test_family"}=={k:v for k,v in new.items() if k!="test_family"}
	# The original exporter actually compiled these binaries. This run only
	# revalidates the immutable payload and records its original provenance.
	(root/"original-manifest.json").write_text(json.dumps(m,indent=2)+"\n")
	return payload

def mode_order(index):
	return ("baseline","semantic","semantic","baseline") if index%2==0 else ("semantic","baseline","baseline","semantic")

def replay(runner,payload,binary,mode,path):
	obs=runner.replay(payload,binary,mode,path)
	return obs

def block_job(root,out,job):
	runner=load("runner","validation/sgm-precision.py")
	payload=runner.verify(root)
	out.mkdir(parents=True,exist_ok=True)
	for mode in (("baseline","semantic") if job%2==0 else ("semantic","baseline")):
		replay(runner,payload,mode,mode,out/f"warmup-{mode}.log")
	rows=[]
	for block in range(job*PER_JOB,(job+1)*PER_JOB):
		for pos,mode in enumerate(mode_order(block)):
			arms=[(mode,mode,"ab"),("baseline","baseline","aa")]
			if (block+pos)%2:
				arms.reverse()
			for binary,label,kind in arms:
				time.sleep(.25)
				name=f"{kind}-{block:02d}-{pos}.log"
				replay(runner,payload,binary,label,out/name)
				rows.append({"file":name,"mode":label})
	(out/"environment.json").write_text(json.dumps({"job":job,"rows":rows,"run":os.environ["GITHUB_RUN_ID"],
	  "binaries":{k:digest(payload/f"{k}.exe") for k in ("baseline","semantic")},"cpu_count":os.cpu_count()},indent=2))

def load_replay(m,runner,path,mode):
	data=m.load_block(path,mode)
	obs=runner.validate_precision(path,mode)
	assert "test result: ok. 1 passed; 0 failed;" in path.read_text(errors="replace")
	for j,kind in enumerate(m.SCENARIOS):
		frames=sorted(f for f in obs if f%4==j)
		assert len(data[kind])==len(frames)==256
		for row,frame in zip(data[kind],frames):
			row["pack_ns"]=int(obs[frame]["pack_ns"])
	return data

def paired(m,blocks,kind,metric):
	deltas=[];all_a=[];all_b=[]
	for i,block in enumerate(blocks):
		modes=mode_order(i)
		a=[r for mode,rows in zip(modes,block) if mode=="baseline" for r in rows[kind]]
		b=[r for mode,rows in zip(modes,block) if mode=="semantic" for r in rows[kind]]
		av=statistics.mean(m.value(rows[kind],metric) for mode,rows in zip(modes,block) if mode=="baseline")
		bv=statistics.mean(m.value(rows[kind],metric) for mode,rows in zip(modes,block) if mode=="semantic")
		all_a.extend(a);all_b.extend(b)
		if av==0:
			if bv!=0:
				return None
			deltas.append(0.)
		else:
			deltas.append(100*(bv-av)/av)
	assert len(deltas)==BLOCKS
	a=m.value(all_a,metric); b=m.value(all_b,metric)
	if a==0 and b!=0:
		return None
	mean=statistics.mean(deltas)
	se=statistics.stdev(deltas)/math.sqrt(BLOCKS)
	return {"baseline":a,"candidate":b,"pooled_pct":100*(b-a)/a if a else 0.,
	        "mean_pct":mean,"upper95_pct":mean+T_ONE*se,"lower_two95_pct":mean-T_TWO*se,
	        "upper_two95_pct":mean+T_TWO*se,"block_pct":deltas}

def classify(ab,aa):
	if ab is None:
		return "above_limit"
	if ab["pooled_pct"]>LIMIT or ab["mean_pct"]>LIMIT:
		return "above_limit"
	if aa is None or abs(aa["pooled_pct"])>LIMIT or aa["lower_two95_pct"]< -LIMIT or aa["upper_two95_pct"]>LIMIT:
		return "measurement_inconclusive"
	if ab["upper95_pct"]>LIMIT:
		return "measurement_inconclusive"
	return "pass"

def assessment(root,out,inputs):
	runner=load("runner","validation/sgm-precision.py")
	payload=runner.verify(root)
	m=load("legacy",payload/"dr15-replay-assess.py")
	out.mkdir(parents=True,exist_ok=True)
	ab=[];aa=[]
	for job,p in enumerate(inputs):
		meta=json.loads((p/"environment.json").read_text())
		assert meta["job"]==job and meta["run"]==os.environ["GITHUB_RUN_ID"]
		assert meta["binaries"]=={k:digest(payload/f"{k}.exe") for k in ("baseline","semantic")}
		assert len(meta["rows"])==PER_JOB*8
		for block in range(job*PER_JOB,(job+1)*PER_JOB):
			x=[];y=[]
			for pos,mode in enumerate(mode_order(block)):
				for label,arm,coll in ((mode,"ab",x),("baseline","aa",y)):
					name=f"{arm}-{block:02d}-{pos}.log"
					assert sum(z=={"file":name,"mode":label} for z in meta["rows"])==1
					coll.append(load_replay(m,runner,p/name,label))
					shutil.copyfile(p/name,out/name)
			ab.append(x);aa.append(y)
	assert len(ab)==len(aa)==BLOCKS
	results=[]
	for kind in m.SCENARIOS:
		for metric in METRICS:
			x=paired(m,ab,kind,metric)
			y=paired(m,aa,kind,metric)
			verdict=classify(x,y)
			results.append({"scenario":kind,"metric":metric,"ab":x,"aa":y,"verdict":verdict})
			if x and y:
				print(f"{kind:6s} {metric:16s} AB={x['pooled_pct']:+.3f}% upper95={x['upper95_pct']:+.3f}% AA95=[{y['lower_two95_pct']:+.3f},{y['upper_two95_pct']:+.3f}]% {verdict}")
			else:
				print(f"{kind} {metric}: zero baseline mismatch; {verdict}")
	# Keep the original strict report on every consecutive original 8-arm set;
	# it is historical/diagnostic, not substituted for the approved new gate.
	for i in range(0,BLOCKS,2):
		old,status=m.report(ab[i]+ab[i+1])
		(out/f"original-ab-{i//2}.md").write_text(old,encoding="utf-8")
		(out/f"original-aa-{i//2}.md").write_text(m.aa_report(aa[i]+aa[i+1]),encoding="utf-8")
	# Require a demonstrable benefit on the actual pack path, not just
	# tolerance of neutral work: at least one 95% upper bound below zero.
	benefit=any(r["metric"]=="pack_ns" and r["verdict"]=="pass" and r["ab"]["upper95_pct"]<0 for r in results)
	verdict="above_limit" if any(r["verdict"]=="above_limit" for r in results) else ("pass" if benefit and all(r["verdict"]=="pass" for r in results) else "measurement_inconclusive")
	report={"max_regression_pct":LIMIT,"blocks":BLOCKS,"scored_frames":BLOCKS*8*1024,
	        "method":"Fixed block-level approximate t intervals. All endpoints must pass (intersection-union). Pooled and paired mean above 3% never pass. Raw quantized pack_us retained; pack_ns is gating. A/A two-sided 95% interval must be contained in +/-3%. No filtering.",
	        "benefit":benefit,"verdict":verdict,"results":results}
	(out/"qualification.json").write_text(json.dumps(report,indent=2)+"\n")
	print("SGM_3PCT_VERDICT",verdict,"benefit",benefit)
	# Preserve the strict statistical result above. Apply the user-approved
	# observed engineering cap separately, with actual pack-path improvement.
	engineering_ok=all(r["ab"] is not None and r["ab"]["pooled_pct"]<=LIMIT and r["ab"]["mean_pct"]<=LIMIT for r in results)
	engineering_benefit=any(r["metric"]=="pack_ns" and r["ab"] is not None and r["ab"]["pooled_pct"]<=-10 and r["ab"]["mean_pct"]<=-10 for r in results)
	for r in results:
		if r["ab"] is not None: print("ENGINEERING",r["scenario"],r["metric"],"pooled",r["ab"]["pooled_pct"],"paired",r["ab"]["mean_pct"])
	(out/"engineering.json").write_text(json.dumps({"within_limit":engineering_ok,"actual_pack_benefit":engineering_benefit,"strict_statistical_verdict":verdict,"release_qualified":False,"physical_required":True,"scored_frames":BLOCKS*8*1024,"results":results},indent=2)+"\n")
	print("SGM_ENGINEERING",engineering_ok and engineering_benefit,"release_qualified=false")
	return int(not (engineering_ok and engineering_benefit))

class GateTests(unittest.TestCase):
	def test_limits(self):
		def x(p=0,u=1,l=-1,t=1,m=0):
			return dict(pooled_pct=p,mean_pct=m,upper95_pct=u,lower_two95_pct=l,upper_two95_pct=t)
		self.assertEqual(classify(x(),x()),"pass")
		self.assertEqual(classify(x(p=3.001),x()),"above_limit")
		self.assertEqual(classify(x(m=3.001),x()),"above_limit")
		self.assertEqual(classify(x(u=3.001),x()),"measurement_inconclusive")
		self.assertEqual(classify(x(),x(l=-3.001)),"measurement_inconclusive")
		self.assertEqual(classify(x(),x(t=3.001)),"measurement_inconclusive")
		self.assertEqual(classify(None,x()),"above_limit")
		self.assertEqual(classify(x(p=3,u=3),x(l=-3,t=3)),"pass")

def main():
	p=argparse.ArgumentParser()
	p.add_argument("stage",choices=("verify","block","assess","self-test"))
	p.add_argument("--root",type=pathlib.Path,default=pathlib.Path("windows-output"))
	p.add_argument("--out",type=pathlib.Path,default=pathlib.Path("evidence"))
	p.add_argument("--job",type=int,choices=range(4))
	p.add_argument("--inputs",type=pathlib.Path,nargs=4)
	a=p.parse_args()
	if a.stage=="self-test":
		return int(not unittest.TextTestRunner().run(unittest.defaultTestLoader.loadTestsFromTestCase(GateTests)).wasSuccessful())
	if a.stage=="verify":
		verify_original(a.root)
	elif a.stage=="block":
		assert a.job is not None
		block_job(a.root,a.out,a.job)
	else:
		assert a.inputs
		return assessment(a.root,a.out,a.inputs)
	return 0
if __name__=="__main__":
	sys.exit(main())
