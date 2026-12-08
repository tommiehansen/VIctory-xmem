#!/usr/bin/env python3
"""Prospective baseline-only resolution calibration; never promote a candidate."""
import hashlib
import importlib.util
import itertools
import json
import math
import os
import pathlib
import statistics
import sys
import time

ORDER=("A","B","B","A","B","A","A","B")*4
METRICS=("wall_ns","p50","p95","prep_us","announce_ns","pack_us","gpu_interval_us","pack_ns")
T95=2.364624251


def load(name,path):
	s=importlib.util.spec_from_file_location(name,path)
	m=importlib.util.module_from_spec(s)
	s.loader.exec_module(m)
	return m


def digest(path):
	with path.open("rb") as f:
		return hashlib.file_digest(f,"sha256").hexdigest()


def main():
	root=pathlib.Path("windows-output")
	m=json.loads((root/"manifest.json").read_text())
	assert m["queue_sha"]=="550c8fa7514c24984d0e3a18c335b62268861a57"
	assert m["run_id"]=="48185514752" and m["producer_attempt"]==1
	assert m["producer_repository"]=="tommiehansen/VIctory-xmem"
	assert m["source_manifest_sha256"]==digest(pathlib.Path("job/windows-build.json"))
	payload=root/"payload"
	inventory={p.relative_to(payload).as_posix():{"size":p.stat().st_size,"sha256":digest(p)} for p in payload.rglob("*") if p.is_file()}
	assert inventory==m["files"]
	receipt=dict(line.split("=",1) for line in (payload/"baseline-source.txt").read_text(encoding="utf-8-sig").splitlines())
	assert receipt["source"]=="8c7bcbaad895821e29619c3e31b9358065326f01"
	assert receipt["sha256"]==digest(payload/"baseline.exe")
	runner=load("runner","validation/sgm-precision.py")
	assess=load("legacy",payload/"dr15-replay-assess.py")
	out=pathlib.Path("calibration")
	out.mkdir(exist_ok=True)
	for i in range(2):
		runner.replay(payload,"baseline","baseline",out/f"warmup-{i}.log")
	data=[]
	for i,label in enumerate(ORDER):
		# Same executable and same environment for both labels. One runner,
		# fresh processes, no compiler or concurrent timing tasks.
		time.sleep(0.25)
		log=out/f"aa-{i:02d}-{label}.log"
		obs=runner.replay(payload,"baseline","baseline",log)
		d=assess.load_block(log,"baseline")
		for j,kind in enumerate(assess.SCENARIOS):
			for row,frame in zip(d[kind],sorted(f for f in obs if f%4==j)):
				row["pack_ns"]=int(obs[frame]["pack_ns"])
		data.append(d)
	assert len(data)==32
	results=[]
	for kind in assess.SCENARIOS:
		for name in METRICS:
			deltas=[];refs=[]
			for block in range(8):
				start=4*block
				rows=[(label,assess.value(d[kind],name)) for label,d in zip(ORDER[start:start+4],data[start:start+4])]
				a=statistics.mean(v for label,v in rows if label=="A")
				b=statistics.mean(v for label,v in rows if label=="B")
				refs.append(a);deltas.append(b-a)
			mean=statistics.mean(deltas)
			half=T95*statistics.stdev(deltas)/math.sqrt(8)
			# Conditional sign-flip diagnostic; no frame-level pseudo-replication.
			null=[abs(statistics.mean(v*sign for v,sign in zip(deltas,signs))) for signs in itertools.product((-1,1),repeat=8)]
			p=sum(v>=abs(mean)-1e-12 for v in null)/len(null)
			ref=statistics.mean(refs)
			row={"scenario":kind,"metric":name,"baseline":ref,"mean_delta":mean,
			     "ci95_low":mean-half,"ci95_high":mean+half,
			     "halfwidth_pct":100*half/ref if ref else None,
			     "max_abs_block_delta":max(map(abs,deltas)),"sign_flip_p":p,"blocks":deltas}
			results.append(row)
			print(f"{kind:6s} {name:16s} ref={ref:.3f} delta={mean:+.3f} CI95=[{mean-half:+.3f},{mean+half:+.3f}] p={p:.4f}")
	(out/"resolution.json").write_text(json.dumps({"source":receipt["source"],"sha256":receipt["sha256"],
	    "same_executable":True,"processes":32,"scored_frames":32768,"warmup_processes":2,
	    "order":ORDER,"cpu_count":os.cpu_count(),"release_qualified":False,
	    "method":"Fixed eight independent process blocks, approximate t95 paired mean interval. Diagnostic only; no equivalence margin or gate substitution.",
	    "results":results},indent=2)+"\n")
	return 0


if __name__=="__main__":
	sys.exit(main())
