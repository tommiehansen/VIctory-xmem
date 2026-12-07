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

def run(arm):
    env = dict(os.environ, VICTORY_DR34_DEPTH_ARM=arm)
    result = subprocess.run([executables[arm], "dr24_readonly_depth_twin_actual_draws", "--nocapture", "--test-threads=1"],
                            env=env, capture_output=True, text=True)
    if result.returncode:
        print(result.stdout, result.stderr, flush=True)
        result.check_returncode()
    rows = {}
    for key, legacy, ns, copies in rx.findall(result.stdout):
        assert key not in rows and (legacy == "true") == (arm == "baseline")
        rows[key] = (int(ns), int(copies))
    assert len(rows) == 16, (rows, result.stdout)
    return rows

paired = {}
controls = {}
for pair in range(16):
    if pair % 2:
        b, a = run("candidate"), run("baseline")
    else:
        a, b = run("baseline"), run("candidate")
    assert a.keys() == b.keys()
    for key in a:
        assert a[key][0] > 0 and b[key][0] > 0
        pct = (b[key][0] / a[key][0] - 1) * 100
        paired.setdefault(key, []).append(pct)
        print(f"DR34_PROCESS_PAIR {key} pair={pair} order={'BA' if pair % 2 else 'AB'} baseline_ns={a[key][0]} candidate_ns={b[key][0]} baseline_copies={a[key][1]} candidate_copies={b[key][1]} pct={pct:+.6f}", flush=True)
    if pair % 4 == 0:
        a, b = run("baseline"), run("baseline")
        assert a.keys() == b.keys()
        for key in a:
            pct = (b[key][0] / a[key][0] - 1) * 100
            controls.setdefault(key, []).append(pct)
            print(f"DR34_PROCESS_AA {key} pair={pair} a_ns={a[key][0]} b_ns={b[key][0]} pct={pct:+.6f}", flush=True)

fail = []
for key, values in paired.items():
    assert len(values) == 16 and len(controls[key]) == 4
    median = statistics.median(values)
    aa = statistics.median(controls[key])
    print(f"DR34_PROCESS_GATE {key} pct={median:+.6f} aa={aa:+.6f} wins={sum(v <= 0 for v in values)}/16", flush=True)
    if median > 0:
        fail.append(key)
if fail:
    print("FAILED timing gates:", fail, flush=True)
    sys.exit(1)
