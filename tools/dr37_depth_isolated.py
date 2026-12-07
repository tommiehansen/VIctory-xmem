import json
import os
import re
import statistics
import subprocess
import sys

# fresh WARP process for every arm; compare the same 16 complete workloads
import shutil
from pathlib import Path

command = ["cargo", "test", "--locked", "-p", "victory-gpu", "--release", "--lib", "--no-run", "--message-format=json"]
executables = {}
for arm in ("baseline", "candidate"):
    env = dict(os.environ, VICTORY_DR35_COMPILE_ARM=arm)
    build = subprocess.run(command, env=env, capture_output=True, text=True)
    if build.returncode:
        print(build.stdout, build.stderr, flush=True)
        build.check_returncode()
    files = []
    for line in build.stdout.splitlines():
        try:
            record = json.loads(line)
        except json.JSONDecodeError:
            continue
        if (record.get("reason") == "compiler-artifact" and record.get("profile", {}).get("test")
                and record.get("target", {}).get("name") == "victory_gpu" and record.get("executable")):
            files.append(Path(record["executable"]))
    assert len(files) == 1, files
    dest = files[0].with_name(f"dr35-{arm}-{files[0].name}")
    shutil.copy2(files[0], dest)
    executables[arm] = str(dest)
    print(f"DR35_BINARY {arm} {dest}", flush=True)

rx = re.compile(r"DR34_PROCESS (format=\d+ flags=\d+ twin=\w+ placed=\w+ split=\w+) legacy=(\w+) ns=(\d+) copies=(\d+)")

def run(arm, case):
    env = dict(os.environ, VICTORY_DR34_DEPTH_ARM=arm, VICTORY_DR37_DEPTH_CASE=case)
    if case.startswith(("45/1/","45/2/","40/1/false/","40/0/")):
        env["VICTORY_DR37_DEPTH_PROFILE"]="1"
    result = subprocess.run([executables[arm], "dr24_readonly_depth_twin_actual_draws", "--nocapture", "--test-threads=1"],
                            env=env, capture_output=True, text=True)
    if result.returncode:
        print(result.stdout, result.stderr, flush=True)
        result.check_returncode()
    rows = {}
    for key, legacy, ns, copies in rx.findall(result.stdout):
        assert key not in rows and (legacy == "true") == (arm == "baseline")
        rows[key] = (int(ns), int(copies))
    assert len(rows) == 1, (rows, result.stdout)
    for line in result.stdout.splitlines():
        if 'DR37_DEPTH_PROFILE' in line:
            print(line,flush=True)
    return rows

cases=["55/1/true/false","40/1/true/false","45/3/true/false","45/1/true/false","45/2/true/false","40/0/true/false","40/1/false/false","40/1/true/true"]
fail=[]
for prefix in cases:
    for split in ("false","true"):
        case=prefix+"/"+split
        paired=[]
        controls=[]
        for pair in range(20):
            if pair%5==0:
                a,b=run("baseline",case),run("baseline",case)
                target=controls
                label="AA"
            else:
                if pair%2:
                    b,a=run("candidate",case),run("baseline",case)
                else:
                    a,b=run("baseline",case),run("candidate",case)
                target=paired
                label="AB"
            assert a.keys()==b.keys()
            key=next(iter(a))
            aa,ac=a[key]
            bb,bc=b[key]
            pct=(bb/aa-1)*100
            target.append(pct)
            print(f"DR37_DEPTH_PAIR case={case} pair={pair} group={label} baseline_ns={aa} candidate_ns={bb} copies={ac}/{bc} pct={pct:+.6f}",flush=True)
        assert len(paired)==16 and len(controls)==4
        med=statistics.median(paired)
        print(f"DR37_DEPTH_GATE case={case} pct={med:+.6f} aa={statistics.median(controls):+.6f} wins={sum(v<=0 for v in paired)}/16",flush=True)
        if med>0:
            fail.append((case,med))
assert not fail,fail
