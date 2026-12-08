import subprocess
from collections import defaultdict
from statistics import median
variants=["control","extract","outline","retain_likely","retain_inverted"]
data=defaultdict(lambda:defaultdict(lambda:defaultdict(lambda:[[],[]])))
# Each process runs all original dispersed workloads with its own paired baseline.
# Counterbalance process order over two independent rounds.
for rnd in range(2):
    for v in (variants if rnd==0 else variants[::-1]):
        p=subprocess.run(["./"+v+".exe"],check=True,text=True,capture_output=True)
        for line in p.stdout.splitlines():
            tag,shape,work,block,arm,ns=line.strip().split(",")
            assert tag=="DISPERSED" and arm in ("true","false")
            data[v][shape,work][rnd*12+int(block)][int(arm=="true")].append(int(ns))
for v,work in data.items():
    assert len(work)==15
    passes=0
    for key,rows in sorted(work.items()):
        assert set(rows)==set(range(24))
        assert all(len(a)==len(b)==2 and min(a+b)>0 for a,b in rows.values())
        delta=median([100*(median(b)/median(a)-1) for a,b in rows.values()])
        print("GATE",v,key,"paired_pct",delta)
        passes+=delta<=0
    print("DIAGNOSTIC",v,passes,"/15")
assert set(data)==set(variants)
