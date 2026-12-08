import json,os,re,statistics,subprocess,tempfile,shutil
from pathlib import Path
root=Path.cwd()
tmp=Path(tempfile.mkdtemp(prefix="batch4-queue-"))
base="56f83d7a82ec77c785d439f53d381813538ea9ae"
head=subprocess.check_output(["git","rev-parse","HEAD"],text=True).strip()
env=dict(os.environ,CARGO_TARGET_DIR=str(tmp/"target"))
bins={}
for arm,pin in [("base",base),("candidate",head)]:
    tree=tmp/arm
    subprocess.run(["git","worktree","add","--detach",str(tree),pin],check=True)
    with (tree/"crates/victory-gpu/src/descriptor/host.rs").open("a",encoding="utf-8") as f: f.write((root/"tools/dev-batch4-313/lifecycle.rs").read_text())
    p=subprocess.run(["cargo","test","--locked","--release","-p","victory-gpu","--lib","--no-run","--message-format=json"],cwd=tree,env=env,stdout=subprocess.PIPE,text=True,check=True)
    exe=next(x["executable"] for x in map(json.loads,p.stdout.splitlines()) if x.get("reason")=="compiler-artifact" and x.get("executable") and x.get("profile",{}).get("test") and x["target"]["name"]=="victory_gpu")
    bins[arm]=tmp/(arm+".exe")
    shutil.copyfile(exe,bins[arm])
oracle=None
def measure(arm):
    global oracle
    p=subprocess.run([str(bins[arm]),"batch4_queue_lifecycle","--ignored","--nocapture","--test-threads=1"],env=env,cwd=tmp/arm,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True,timeout=180)
    if p.returncode: print(p.stdout,flush=True);p.check_returncode()
    d=re.search(r"BATCH4_QUEUE_LIFECYCLE_ORACLE ([0-9a-f]{16})",p.stdout).group(1)
    if oracle is None: oracle=d
    assert oracle==d,(arm,oracle,d)
    groups={}
    for count,ready,sample,*t in re.findall(r"BATCH4_QUEUE_LIFECYCLE count=(\d+) ready=(\d+) sample=(\d+) build_ns=(\d+) mutate_ns=(\d+) select_ns=(\d+)",p.stdout):
        a=list(map(int,t));groups.setdefault((count,ready),[]).append(a+[sum(a)])
    assert len(groups)==6 and all(len(a)==4 for a in groups.values())
    return {k:[statistics.median(c) for c in zip(*v)] for k,v in groups.items()}
measure("base");measure("candidate")
pairs={}
for block in range(12):
    order=["base","candidate","candidate","base"] if block%2==0 else ["candidate","base","base","candidate"]
    arms=[(a,measure(a)) for a in order]
    for pair in (dict(arms[:2]),dict(arms[2:])):
        for case,b in pair["base"].items():
            for i,metric in enumerate(["build","mutate","select","total"]):
                pairs.setdefault((case,metric),[]).append((b[i],pair["candidate"][case][i]))
bad=[]
for ((count,ready),metric),p in pairs.items():
    assert len(p)==24
    d=statistics.median(100*(c/b-1) for b,c in p)
    print(f"BATCH4_QUEUE_LIFE_GATE count={count} ready={ready} metric={metric} baseline_ns={statistics.median(b for b,c in p)} candidate_ns={statistics.median(c for b,c in p)} pct={d:.6f}",flush=True)
    if d>0: bad.append((count,ready,metric,d))
print("BATCH4_QUEUE_LIFECYCLE_EXACT",oracle,flush=True)
assert not bad,bad
