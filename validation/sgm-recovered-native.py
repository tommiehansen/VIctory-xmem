#!/usr/bin/env python3
"""Recovered native replica: one fixed diagnostic replay, observed 3% cap."""
import hashlib
import importlib.util
import json
import os
import pathlib
import statistics
import subprocess
import sys

def digest(p):
	with p.open("rb") as f: return hashlib.file_digest(f,"sha256").hexdigest()

def main():
	root=pathlib.Path("windows-output")
	m=json.loads((root/"manifest.json").read_text())
	assert m["queue_sha"]==os.environ["GITHUB_SHA"] and m["run_id"]==os.environ["GITHUB_RUN_ID"] and m["producer_attempt"]==int(os.environ["GITHUB_RUN_ATTEMPT"])
	assert m["source_manifest_sha256"]==digest(pathlib.Path("job/windows-build.json"))
	payload=root/"payload"
	assert {p.relative_to(payload).as_posix():dict(size=p.stat().st_size,sha256=digest(p)) for p in payload.rglob("*") if p.is_file()}==m["files"]
	for mode,sha in (("baseline","7506b39164271dd1f9d7d451193595b748dcb85d"),("semantic","7f3b6366b675a46ef5d8568b01a4f73b10ad1519")):
		r=dict(line.split("=",1) for line in (payload/f"{mode}-source.txt").read_text(encoding="utf-8-sig").splitlines())
		assert r["source"]==sha and r["sha256"]==digest(payload/f"{mode}.exe")
	out=pathlib.Path("evidence");out.mkdir(exist_ok=True)
	env=os.environ.copy();env.update(VICTORY_D3D12_WARP="1",DR15_REPLAY_FRAMES="1024",VICTORY_HEAP_DEDUP="0",VICTORY_HEAP_JOURNAL="0",VICTORY_DXC=str((payload/"dxc.exe").resolve()))
	def run(mode,test,path,ignored=True):
		args=[str((payload/f"{mode}.exe").resolve()),test,"--exact","--nocapture","--test-threads=1"]
		if ignored: args.append("--ignored")
		env["DR15_REPLAY_MODE"]=mode
		with path.open("wb") as stream:
			r=subprocess.run(args,env=env,stdout=stream,stderr=subprocess.STDOUT,timeout=60,creationflags=subprocess.ABOVE_NORMAL_PRIORITY_CLASS)
		text=path.read_text(errors="replace")
		if r.returncode or "test result: ok. 1 passed; 0 failed;" not in text:
			print(text[-10000:]);raise RuntimeError(str(path))
		return text
	s=run("semantic","host::send::native_event::dr15_native_cardplan_exact",out/"cardplan.log")
	assert "DR15_NATIVE_CARDPLAN_EXACT historical=1 overlap=1 foreign_cut=1 future_cut=1 stale_cut=1 poison=1 clean=1" in s
	assert "DR15_NATIVE_ORDERED_EXACT runs=32 bytes=2048 overlay=1" in s
	assert "DR15_NATIVE_LINEAR_EXACT runs_before=32 runs_after=1 bytes=2048 padding=1 partial=1" in s
	spec=importlib.util.spec_from_file_location("legacy",payload/"dr15-replay-assess.py");a=importlib.util.module_from_spec(spec);spec.loader.exec_module(a)
	names={"baseline":"host::dr15_independent_upstream_exact","semantic":"host::send::native_event::dr15_native_cardplan_replay_exact"}
	def replay(mode,path):
		s=run(mode,names[mode],path)
		if mode=="semantic": assert "DR15_NATIVE_CARDPLAN_REPLAY_EXACT scope=exclusive_read_only_synchronous" in s
		return a.load_block(path,mode)
	for mode in ("baseline","semantic"): replay(mode,out/f"warmup-{mode}.log")
	ab=[];aa=[]
	for i,mode in enumerate(a.ORDER):
		if i%2: 
			y=replay("baseline",out/f"dr15-control-{i}.log");x=replay(mode,out/f"dr15-replay-{i}.log")
		else:
			x=replay(mode,out/f"dr15-replay-{i}.log");y=replay("baseline",out/f"dr15-control-{i}.log")
		ab.append(x);aa.append(y)
	report,old=a.report(ab);(out/"original.md").write_text(report);(out/"aa.md").write_text(a.aa_report(aa))
	def pct(x,y): return (y/x-1)*100 if x else (0. if y==0 else None)
	rows=[]
	for kind in a.SCENARIOS:
		for name in ("wall_ns","p50","p95","prep_us","announce_ns","pack_us","gpu_interval_us"):
			b,c,status=a.assess([x[kind] for x in ab],name);x,y,_=a.assess([x[kind] for x in aa],name)
			paired=[]
			for i in (0,4):
				g=list(zip(a.ORDER[i:i+4],ab[i:i+4]))
				paired.append(pct(statistics.mean(a.value(v[kind],name) for k,v in g if k=="baseline"),statistics.mean(a.value(v[kind],name) for k,v in g if k=="semantic")))
			mean=statistics.mean(paired) if all(v is not None for v in paired) else None
			p=pct(b,c);ok=p is not None and mean is not None and p<=3 and mean<=3
			rows.append(dict(scenario=kind,metric=name,pooled_pct=p,paired_mean_pct=mean,aa_pct=pct(x,y),within_limit=ok))
			print(kind,name,"AB",p,"paired",mean,"AA",pct(x,y),"within_3pct",ok)
	benefit=any(r["metric"]=="wall_ns" and r["pooled_pct"] is not None and r["pooled_pct"]<=-10 for r in rows)
	passed=all(r["within_limit"] for r in rows) and benefit
	(out/"engineering.json").write_text(json.dumps(dict(diagnostic_only=True,release_qualified=False,scored_frames=16384,observed_cap=3,within_limit=passed,actual_benefit=benefit,metrics=rows),indent=2))
	print("SGM_RECOVERED_NATIVE_DIAGNOSTIC",passed,"release_qualified=false")
	return int(not passed)
if __name__=="__main__":sys.exit(main())
