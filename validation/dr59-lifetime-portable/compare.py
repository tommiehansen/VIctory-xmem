#!/usr/bin/env python3
import math
import pathlib
import re
import statistics
import subprocess
import sys

out=pathlib.Path(sys.argv[1])
evidence=pathlib.Path(sys.argv[2])
kinds=("cpu_single","cpu_burst","cpu_blocked","gpu_ready","gpu_blocked")
def run(arm,pair):
    r=subprocess.run([str(out/("baseline" if arm=="aa" else "candidate" if arm=="cc" else arm))],text=True,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,check=True,timeout=180)
    (evidence/f"{pair}-{arm}.log").write_text(r.stdout)
    assert len(re.findall(r"^DR59_EXACT ",r.stdout,re.M))==5
    results={}
    for k in kinds:
        samples=[list(map(int,x)) for x in re.findall(rf"^DR59_SAMPLE {k} (\d+) (\d+) (\d+) (\d+)$",r.stdout,re.M)]
        assert len(samples)==128,(k,len(samples))
        for i,phase in enumerate(("submit","land","total","gpu")):
            if phase=="gpu" and not k.startswith("gpu"):continue
            v=sorted(row[i] for row in samples)
            results[k,phase,"median"]=statistics.median(v)
            results[k,phase,"p99"]=v[math.ceil(len(v)*.99)-1]
    return results
arms=("baseline","candidate","aa","cc")
deltas={}
for pair in range(16):
    # ABBA order with independent A/A and C/C controls, rotated each block.
    start=(pair//2)%len(arms)
    order=arms[start:]+arms[:start]
    if pair%2:order=tuple(reversed(order))
    a={arm:run(arm,pair) for arm in order}
    for key,b in a["baseline"].items():
        assert b>0 and a["candidate"][key]>0
        for arm,den in [("candidate","baseline"),("aa","baseline"),("cc","candidate")]:
            x,y=a[arm][key],a[den][key]
            pct=(x/y-1)*100
            print("DR61_PAIR",arm,*key,pair,y,x,f"{pct:+.9f}",flush=True)
            deltas.setdefault((arm,*key),[]).append(pct)
for key,values in deltas.items():
    p=statistics.median(values)
    print("DR61_GATE",*key,f"{p:+.9f}","PASS" if p<=0 else "FAIL",flush=True)
assert len(deltas)==102
assert all(len(x)==16 for x in deltas.values())
print("DR61_COLLECTED 64 arms 5 workloads 128 measured samples each")
