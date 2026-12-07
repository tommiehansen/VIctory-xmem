import json
import os
import re
import statistics
import subprocess
import sys

# One identical test executable, each arm a fresh process. No in-process
# cross-arm retention; all 14 actual WARP paths and exact pixel gates remain.
command = ["cargo", "test", "--locked", "-p", "victory-gpu", "--release",
           "--lib", "--no-run", "--message-format=json"]
built = subprocess.run(command, capture_output=True, text=True)
if built.returncode:
    print(built.stdout, built.stderr)
    sys.exit(built.returncode)
executables = []
for line in built.stdout.splitlines():
    try:
        item = json.loads(line)
    except ValueError:
        continue
    if item.get("reason") == "compiler-artifact" and item.get("executable") and item.get("profile", {}).get("test") and item.get("target", {}).get("name") == "victory_gpu":
        executables.append(item["executable"])
assert len(executables) == 1, executables
exe = executables[0]
pattern = re.compile(r"DR31_PSO_INDEPENDENT kind=(\w+) split=(true|false) legacy=(true|false) ns=(\d+) exact")
def run(arm):
    env = dict(os.environ, VICTORY_DR31_ARM=arm)
    result = subprocess.run([exe, "dr31_pso_independent_arm", "--nocapture", "--test-threads=1"],
                            env=env, capture_output=True, text=True)
    if result.returncode:
        print(result.stdout, result.stderr)
        raise RuntimeError(f"failed {arm}: {result.returncode}")
    rows = {}
    for kind, split, legacy, ns in pattern.findall(result.stdout):
        assert (legacy == "true") == (arm == "baseline")
        assert (kind, split) not in rows
        rows[kind, split] = int(ns)
    assert len(rows) == 14, rows
    return rows

paired = {}
aa = {}
# 16 independent A/B pairs in balanced order, four independent A/A control
# pairs. A/A is reported only, never subtracted from the strict gate.
for pair in range(20):
    if pair in (0, 5, 10, 15):
        a, b = run("baseline"), run("baseline")
        target = aa
        kind = "AA"
    else:
        if pair % 2:
            b, a = run("candidate"), run("baseline")
        else:
            a, b = run("baseline"), run("candidate")
        target = paired
        kind = "AB"
    assert a.keys() == b.keys()
    for key in a:
        delta = 100 * (b[key] / a[key] - 1)
        target.setdefault(key, []).append(delta)
        print(f"DR31_{kind}_PAIR case={key[0]} split={key[1]} pair={pair} baseline_ns={a[key]} candidate_ns={b[key]} pct={delta:+.6f}", flush=True)

fail = []
for key, values in sorted(paired.items()):
    assert len(values) == 16 and len(aa[key]) == 4
    median = statistics.median(values)
    print(f"DR31_INDEPENDENT_GATE case={key[0]} split={key[1]} pct={median:+.6f} aa={aa[key]}")
    if median > 0:
        fail.append((key, median))
assert not fail, fail
