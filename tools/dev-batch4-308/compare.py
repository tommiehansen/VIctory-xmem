import os,json,re,statistics,subprocess,tempfile,shutil
from pathlib import Path
root=Path.cwd()
tmp=Path(tempfile.mkdtemp(prefix="batch4-front-"))
base="56f83d7a82ec77c785d439f53d381813538ea9ae"
head=subprocess.check_output(["git","rev-parse","HEAD"],text=True).strip()
env=dict(os.environ,VICTORY_D3D12_WARP="1",CARGO_TARGET_DIR=str(tmp/"target"))
bins={}
for arm,pin in [("base",base),("candidate",head)]:
    tree=tmp/arm
    subprocess.run(["git","worktree","add","--detach",str(tree),pin],check=True)
    with (tree/"crates/victory-gpu/src/host.rs").open("a",encoding="utf-8") as f:
        f.write((root/f"tools/dev-batch4-308/{arm}.rs").read_text())
    p=subprocess.run(["cargo","test","--locked","--release","-p","victory-gpu","--features","diagnostics","--lib","--no-run","--message-format=json"],cwd=tree,env=env,stdout=subprocess.PIPE,text=True,check=True)
    exe=next(x["executable"] for x in map(json.loads,p.stdout.splitlines()) if x.get("reason")=="compiler-artifact" and x.get("executable") and x.get("profile",{}).get("test") and x["target"]["name"]=="victory_gpu")
    bins[arm]=tmp/(arm+".exe")
    shutil.copyfile(exe,bins[arm])
def run(arm,block,pos):
    tree="base" if arm=="base" else "candidate"
    e=dict(env,PRC_ARM=arm,PRC_BLOCK=str(block),PRC_POS=str(pos),VICTORY_RECORD_REFRESH_FRONT="1" if arm=="enabled" else "0")
    p=subprocess.run([str(bins[tree]),"prc_native_front_lifecycle","--ignored","--nocapture","--test-threads=1"],env=e,cwd=tmp/tree,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True,timeout=180)
    if p.returncode:
        print(p.stdout,flush=True)
        p.check_returncode()
    rows={}
    for line in p.stdout.splitlines():
        if "FRONT308 arm=" not in line: continue
        row=dict(re.findall(r"(\w+)=([^ ]+)",line))
        assert row["oracle"]=="exact"
        rows[row["case"]]=row
        print(line,flush=True)
    assert set(rows)=={"small","wide_once","wide_reuse","wide_mutate"}
    return rows
pairs={}
for block in range(12):
    order=["base","disabled","enabled","enabled","disabled","base"] if block%2==0 else ["enabled","disabled","base","base","disabled","enabled"]
    runs=[(arm,run(arm,block,pos)) for pos,arm in enumerate(order)]
    for trio in (dict(runs[:3]),dict(runs[3:])):
        for case,b in trio["base"].items():
            for arm in ("disabled","enabled"):
                c=trio[arm][case]
                for metric in ("total","prep","record"):
                    def value(r):
                        if metric=="total": return sum(int(r[k]) for k in ("record_ns","close_ns","reset_ns","submit_ns","invalidation_ns"))
                        return int(r["prep_us" if metric=="prep" else "record_ns"])
                    a,z=value(b),value(c)
                    assert a>0
                    pairs.setdefault((case,arm,metric),[]).append((a,z))
bad=[]
material=[]
for (case,arm,metric),p in pairs.items():
    assert len(p)==24
    pct=statistics.median(100*(c/b-1) for b,c in p)
    print(f"BATCH4_FRONT_GATE case={case} arm={arm} metric={metric} baseline={statistics.median(b for b,c in p)} candidate={statistics.median(c for b,c in p)} pct={pct:.6f}",flush=True)
    if metric=="total" and pct>0: bad.append((case,arm,metric,pct))
    if metric=="record" and (arm=="disabled" or case=="wide_once") and pct>0: bad.append((case,arm,metric,pct))
    if arm=="enabled" and case in ("wide_reuse","wide_mutate") and metric=="prep": material.append(pct)
assert not bad,bad
assert min(material)<=-10,material
