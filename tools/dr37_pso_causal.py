import json
import os
import re
import statistics
import subprocess

build=subprocess.run(["cargo","test","--locked","-p","victory-gpu","--release","--lib","--no-run","--message-format=json"],capture_output=True,text=True)
if build.returncode:
    print(build.stdout,build.stderr,flush=True)
    build.check_returncode()
exe=[]
for line in build.stdout.splitlines():
    try:
        row=json.loads(line)
    except ValueError:
        continue
    if row.get("reason")=="compiler-artifact" and row.get("executable") and row.get("profile",{}).get("test") and row.get("target",{}).get("name")=="victory_gpu":
        exe.append(row["executable"])
assert len(exe)==1,exe
pattern=re.compile(r"DR37_PSO_CAUSAL kind=(\w+) split=(true|false) legacy=(true|false) ns=(\d+) init_ns=(\d+) phases=(\[[^\]]+\]) queue=(\[[^\]]+\]) batches=(\d+) exact")
cases=["depth_mask_zero","stencil_disabled","stencil_write","depth_write"]
def run(case,split,arm):
    env=dict(os.environ,VICTORY_DR31_ARM=arm,VICTORY_DR37_CASE=case,VICTORY_DR37_SPLIT=split)
    proc=subprocess.run([exe[0],"dr31_pso_independent_arm","--nocapture","--test-threads=1"],env=env,capture_output=True,text=True)
    if proc.returncode:
        print(proc.stdout,proc.stderr,flush=True)
        proc.check_returncode()
    rows=pattern.findall(proc.stdout)
    assert len(rows)==1,proc.stdout
    k,s,l,ns,init,phases,queue,batches=rows[0]
    assert (k,s,l)==(case,split,str(arm=="baseline").lower())
    return [int(ns),int(init),*json.loads(phases),*json.loads(queue),int(batches)]
for case in cases:
    for split in ["false","true"]:
        groups={"AB":[],"AA":[]}
        for pair in range(20):
            if pair%5==0:
                a,b=run(case,split,"baseline"),run(case,split,"baseline")
                group="AA"
            else:
                if pair%2:
                    b,a=run(case,split,"candidate"),run(case,split,"baseline")
                else:
                    a,b=run(case,split,"baseline"),run(case,split,"candidate")
                group="AB"
            delta=[y-x for x,y in zip(a,b)]
            groups[group].append([100*(b[0]/a[0]-1),*delta])
            print(f"DR37_PSO_PAIR case={case} split={split} group={group} pair={pair} a={a} b={b}",flush=True)
        for group,rows in groups.items():
            assert len(rows)==(16 if group=="AB" else 4)
            med=[statistics.median(v) for v in zip(*rows)]
            print(f"DR37_PSO_PHASES case={case} split={split} group={group} median={med}",flush=True)
# diagnostic only; not a replacement for the complete strict qualification
