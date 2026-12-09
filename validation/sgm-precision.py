#!/usr/bin/env python3
"""Fixed, full-evidence precision replay; original assessment is retained."""
import argparse
import hashlib
import importlib.util
import json
import os
import pathlib
import re
import shutil
import statistics
import subprocess
import sys
import time

ORDER = ("baseline","semantic","semantic","baseline",
         "semantic","baseline","baseline","semantic")
BASE = "5dc1d7dc2b649f7b6bfaf490f551afb4c4bd14dd"
CANDIDATE = "073a47a0b791cd6268601b480c9d7cfebf4fe60e"


def digest(path):
	with path.open("rb") as f:
		return hashlib.file_digest(f, "sha256").hexdigest()


def verify(root):
	m = json.loads((root / "manifest.json").read_text())
	assert m["queue_sha"] == os.environ["GITHUB_SHA"]
	assert m["run_id"] == os.environ["GITHUB_RUN_ID"]
	assert m["producer_attempt"] == int(os.environ["GITHUB_RUN_ATTEMPT"])
	assert m["producer_repository"] == os.environ["GITHUB_REPOSITORY"]
	assert m["source_manifest_sha256"] == digest(pathlib.Path("job/windows-build.json"))
	payload = root / "payload"
	actual = {p.relative_to(payload).as_posix(): {"size":p.stat().st_size,"sha256":digest(p)}
	          for p in payload.rglob("*") if p.is_file()}
	assert actual == m["files"], "artifact inventory mismatch"
	for mode, source in (("baseline",BASE),("semantic",CANDIDATE)):
		fields = dict(line.split("=",1) for line in (payload/f"{mode}-source.txt").read_text(encoding="utf-8-sig").splitlines())
		assert fields["source"] == source and fields["sha256"] == digest(payload/f"{mode}.exe")
	return payload


def execute(payload, binary, mode, test, log, ignored=True):
	env = os.environ.copy()
	env.update(VICTORY_D3D12_WARP="1", DR15_REPLAY_MODE=mode,
	           VICTORY_SGM_RUN_STAGING="1" if mode=="semantic" else "0",
	           VICTORY_HEAP_DEDUP="0", VICTORY_HEAP_JOURNAL="0",
	           VICTORY_DXC=str((payload/"dxc.exe").resolve()))
	args = [str((payload/f"{binary}.exe").resolve()),test,"--exact","--nocapture","--test-threads=1"]
	if ignored:
		args.append("--ignored")
	begin = time.monotonic_ns()
	with log.open("wb") as stream:
		r = subprocess.run(args,env=env,stdout=stream,stderr=subprocess.STDOUT,
		                   creationflags=subprocess.ABOVE_NORMAL_PRIORITY_CLASS,timeout=90)
	s = log.read_text(encoding="utf-8",errors="replace")
	if r.returncode or "test result: ok. 1 passed; 0 failed;" not in s:
		print(s[-12000:])
		raise RuntimeError(f"{log}: failed or missing exact test")
	print(f"{log.name}: {((time.monotonic_ns()-begin)/1e9):.2f}s",flush=True)
	return s


def validate_precision(path, mode):
	s = path.read_text(encoding="utf-8",errors="replace")
	samples = {}
	observations = {}
	for line in s.splitlines():
		if "DR15_SAMPLE mode=" not in line and "DR15_PRECISION mode=" not in line:
			continue
		f = dict(re.findall(r"(\w+)=([\w.]+)",line))
		assert f["mode"] == mode
		frame = int(f["frame"])
		target = samples if "DR15_SAMPLE mode=" in line else observations
		assert frame not in target
		target[frame] = f
	assert set(samples) == set(observations) == set(range(16,1040))
	for frame,row in observations.items():
		n,c,r,b,inline,inline_bytes = (int(row[k]) for k in ("pack_ns","calls","encoded_runs","encoded_bytes","inline_runs","inline_bytes"))
		want = 16 if mode=="semantic" and frame%4==3 else 0
		assert 0 <= c <= 1 and n >= 0 and n//1000 == int(samples[frame]["pack_us"])
		assert (r,b)==(0,0) and (inline,inline_bytes)==(want,want*128)
		assert c or n==0
	return observations


def replay(payload,binary,mode,path):
	s = execute(payload,binary,mode,"host::dr15_precision_replay_exact",path)
	assert s.count(f"DR15_REPLAY_EXACT mode={mode} frames=1024 warmup=16 bytes=1048576")==1
	return validate_precision(path,mode)


def screen(payload,out):
	execute(payload,"semantic","semantic","host::send::dr15_encoded_layout_exact",out/"layout.log",False)
	s = execute(payload,"semantic","semantic","host::send::dr15_encoded_snapshot_exact",out/"snapshot.log")
	assert "DR15_ENCODED_LAYOUT_EXACT runs=4096 bytes=278528 legacy_bytes=524288 mixed_fallback=1" in s
	replay(payload,"semantic","baseline",out/"default-off.log")
	rows=[]
	for i,mode in enumerate(ORDER[:4]):
		s = execute(payload,mode,mode,"host::dr15_precision_large_screen_exact",out/f"large-{i}.log")
		line = re.findall(r"DR15_PRECISION_SCREEN mode=(\w+) frames=32 wall_ns=(\d+) pack_us=(\d+) pack_ns=(\d+) encoded_bytes=(\d+) exact=1",s)
		assert len(line)==1 and line[0][0]==mode
		_,wall,pack,n,encoded=line[0]
		assert int(encoded)==(32*278528 if mode=="semantic" else 0)
		rows.append((mode,int(wall),int(n)))
	b=[r for r in rows if r[0]=="baseline"]
	c=[r for r in rows if r[0]=="semantic"]
	wall=1-sum(r[1] for r in c)/sum(r[1] for r in b)
	pack=1-sum(r[2] for r in c)/sum(r[2] for r in b)
	print(f"DR15_PRECISION_SCREEN_VERDICT wall_saving={wall:.6f} pack_saving={pack:.6f} diagnostic=1")
	# The original negative screening rule, not a release gate waiver.
	assert wall>0 or pack>=0.10, "negative screen"
	# Small burst diagnostic: unchanged 1024-frame replay, complete ABBA.
	# Not a release gate; retain every sample, no normalization or filtering.
	burst = []
	for i, mode in enumerate(ORDER[:4]):
		log = out/f"small-burst-{i}.log"
		replay(payload,mode,mode,log)
		# Use the canonical parser: sample scenarios are numeric, summaries named.
		spec = importlib.util.spec_from_file_location("assessor",payload/"dr15-replay-assess.py")
		assessor = importlib.util.module_from_spec(spec)
		spec.loader.exec_module(assessor)
		values = [row["wall_ns"] for row in assessor.load_block(log,mode)["burst"]]
		assert len(values) == 256
		burst.append((mode, values))
	def p95(values):
		return sorted(values)[(len(values)*95+99)//100-1]
	b = [p95(v) for m,v in burst if m=="baseline"]
	c = [p95(v) for m,v in burst if m=="semantic"]
	pb = p95([x for m,v in burst if m=="baseline" for x in v])
	pc = p95([x for m,v in burst if m=="semantic" for x in v])
	print(f"DR15_SMALL_BURST_SCREEN p95_baseline={b} p95_candidate={c} pooled_delta_pct={(pc/pb-1)*100:.6f} paired_delta_pct={(statistics.mean(c)/statistics.mean(b)-1)*100:.6f} diagnostic=1",flush=True)

	# Independent diagnostic pass; not scored by the release gate.
	# Read existing submission counters, not a purported GPU timestamp.
	for i, mode in enumerate(ORDER[:4]):
		log=out/f"phase-{i}.log"
		execute(payload,mode,mode,"host::dr15_precision_phase_exact",log)
		validate_precision(log,mode)
		groups=assessor.load_block(log,mode)
		phase={}
		for line in log.read_text(encoding="utf-8",errors="replace").splitlines():
			if "DR15_PHASE mode=" not in line:
				continue
			row=dict(re.findall(r"(\w+)=([\w.]+)",line))
			assert row.pop("mode")==mode
			frame=int(row.pop("frame"))
			assert frame not in phase
			phase[frame]={k:int(v) for k,v in row.items()}
		assert set(phase)==set(range(16,1040))
		burst_phases=[phase[f] for f in range(19,1040,4)]
		rows=groups["burst"]
		assert len(rows)==len(burst_phases)==256
		assert all(p["pre_submit_ns"]<=r["wall_ns"] for r,p in zip(rows,burst_phases))
		threshold=p95([r["wall_ns"] for r in rows])
		tails=[p for r,p in zip(rows,burst_phases) if r["wall_ns"]>=threshold]
		# Nested counters are reported independently, never summed.
		print("DR15_BURST_PHASE "+json.dumps({"mode":mode,"process":i,"exact_frames":1024,"p95_wall_ns":threshold,"tail_count":len(tails),"tail_mean_ns":{k:statistics.mean(p[k] for p in tails) for k in tails[0]},"diagnostic":True},sort_keys=True),flush=True)


def block(payload,out,index):
	for mode in (("baseline","semantic") if index==0 else ("semantic","baseline")):
		replay(payload,mode,mode,out/f"warmup-{mode}.log")
	rows=[]
	for i in range(index*4,index*4+4):
		mode=ORDER[i]
		arms=[(mode,f"dr15-replay-{i}.log"),("baseline",f"dr15-control-{i}.log")]
		if (i+index)%2:
			arms.reverse()
		for label,name in arms:
			time.sleep(0.5)
			replay(payload,label,label,out/name)
			rows.append({"file":name,"mode":label})
	(out/"environment.json").write_text(json.dumps({"block":index,"run":os.environ["GITHUB_RUN_ID"],
	    "priority":"ABOVE_NORMAL","cpu_count":os.cpu_count(),
	    "binaries":{m:digest(payload/f"{m}.exe") for m in ("baseline","semantic")},"rows":rows},indent=2))


def assess(payload,out,inputs):
	spec=importlib.util.spec_from_file_location("legacy",payload/"dr15-replay-assess.py")
	m=importlib.util.module_from_spec(spec);spec.loader.exec_module(m)
	a,b=[json.loads((p/"environment.json").read_text()) for p in inputs]
	assert a["binaries"]==b["binaries"]=={k:digest(payload/f"{k}.exe") for k in ("baseline","semantic")}
	blocks=[];controls=[];hi=[];hi_control=[]
	for i,mode in enumerate(ORDER):
		p=inputs[i//4]
		for label,kind,collection,prec in [(mode,"replay",blocks,hi),("baseline","control",controls,hi_control)]:
			src=p/f"dr15-{kind}-{i}.log"
			data=m.load_block(src,label)
			obs=validate_precision(src,label)
			collection.append(data)
			prec.append({name:[{"pack_ns":int(v["pack_ns"])} for frame,v in obs.items() if frame%4==j]
			             for j,name in enumerate(m.SCENARIOS)})
			shutil.copyfile(src,out/src.name)
	aa=m.aa_report(controls)
	ab,decision=m.report(blocks)
	(out/"aa.md").write_text(aa,encoding="utf-8")
	(out/"ab.md").write_text(ab,encoding="utf-8")
	lines=["# High-resolution pack observation (same original timing boundary)",
	       "No filtering, normalization, tolerance or replacement of original gate."]
	for kind in m.SCENARIOS:
		for label,all_blocks in (("A/B",hi),("A/A",hi_control)):
			base,cand,verdict=m.assess([x[kind] for x in all_blocks],"pack_ns")
			lines.append(f"{kind} {label}: {base:.1f} -> {cand:.1f} ns; {verdict}")
	report="\n".join(lines)+"\n"
	(out/"precision.md").write_text(report,encoding="utf-8")
	print(aa+ab+report)
	return int(decision!="non-regressed")


def main():
	p=argparse.ArgumentParser()
	p.add_argument("stage",choices=("screen","block","assess"))
	p.add_argument("--root",type=pathlib.Path,default=pathlib.Path("windows-output"))
	p.add_argument("--out",type=pathlib.Path,default=pathlib.Path("evidence"))
	p.add_argument("--block",type=int,choices=(0,1))
	p.add_argument("--inputs",type=pathlib.Path,nargs=2)
	a=p.parse_args()
	payload=verify(a.root)
	a.out.mkdir(parents=True,exist_ok=True)
	if a.stage=="screen":
		screen(payload,a.out)
	elif a.stage=="block":
		assert a.block is not None
		block(payload,a.out,a.block)
	else:
		assert a.inputs
		return assess(payload,a.out,a.inputs)
	return 0


if __name__=="__main__":
	sys.exit(main())
