import json
import math
import os
from pathlib import Path
import re
import shutil
import statistics
import subprocess
import tempfile

root = Path.cwd()
fixtures = root / "tools/dr53-lifetime-tail"
pins = {
    "baseline": "8c4e6633098326b94873f86140974306824b0cce",
    "relay": "c49be1ac74496e984c5e9f493afd1de7970b9a66",
    "lane": "0990c98a11870a52a308e7b8dfd464e88d1d93e9",
}
scratch = Path(tempfile.mkdtemp(prefix="dr53-tail-"))
trees = {}
bins = {}
env = dict(os.environ, VICTORY_D3D12_WARP="1", CARGO_TARGET_DIR=str(scratch / "target"))

for arm, pin in pins.items():
    print("DR53_PIN", arm, pin, flush=True)
    tree = scratch / arm
    subprocess.run(["git", "worktree", "add", "--detach", str(tree), pin], check=True)
    trees[arm] = tree
    sources = tree / "crates/victory-gpu/src"
    for target, fixture, relevant in [
        ("host.rs", "relay.rs", ("baseline", "relay")),
        ("queue/behind.rs", "lane.rs", ("baseline", "lane")),
        ("list.rs", "list.rs", ("baseline",)),
    ]:
        if arm in relevant:
            with (sources / target).open("a", encoding="utf-8") as f:
                f.write((fixtures / fixture).read_text(encoding="utf-8"))
    if arm != "baseline":
        subprocess.run(["cargo","check","--locked","-p","victory-gpu","--features","diagnostics","--all-targets"], cwd=tree, env=env, check=True)
    cmd = ["cargo", "test", "--locked", "-p", "victory-gpu", "--release", "--lib", "--no-run", "--message-format=json"]
    result = subprocess.run(cmd, cwd=tree, env=env, stdout=subprocess.PIPE, text=True, check=True)
    artifacts = [json.loads(line) for line in result.stdout.splitlines() if line.startswith("{")]
    exe = next(a["executable"] for a in artifacts if a.get("reason") == "compiler-artifact" and a.get("executable") and a.get("profile", {}).get("test") and a["target"]["name"] == "victory_gpu")
    bins[arm] = scratch / (arm + ".exe")
    shutil.copyfile(exe, bins[arm])

def measure(arm, track):
    result = subprocess.run([str(bins[arm]), "dr53_causal_tail::" + track, "--nocapture", "--test-threads=1"], cwd=trees[arm], env=env, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True, timeout=180)
    if result.returncode:
        print(result.stdout, flush=True)
        result.check_returncode()
    values = {}
    for kind, submit, land, total in re.findall(r"DR53_SAMPLE " + track + r" (\w+) (\d+) (\d+) (\d+)", result.stdout):
        for phase, ns in zip(("submit", "land", "total"), (submit, land, total)):
            # An empty landing interval is not a GPU retirement measurement.
            if track == "lane" and phase == "land" and kind != "gpu":
                continue
            values.setdefault((kind, phase), []).append(int(ns))
    kinds = ("single", "burst") if track == "relay" else ("single", "ready", "mixed", "blocked", "gpu")
    expected = {(kind, phase) for kind in kinds for phase in ("submit", "land", "total") if not (track == "lane" and phase == "land" and kind != "gpu")}
    assert set(values) == expected and all(len(v) == 128 for v in values.values()), result.stdout
    metrics = {}
    for (kind, phase), samples in values.items():
        metrics[(kind, phase, "median")] = statistics.median(samples)
        metrics[(kind, phase, "p99")] = sorted(samples)[math.ceil(len(samples) * 0.99)-1]
    return metrics

failures = []
# Keep all independently qualified source gates; do not hide later results
# if a prior suite fails.
for arm, tests in [
    ("relay", ["flights_land_in_the_order_they_were_sent","parts_in_one_call_run_in_order_on_the_card","dr20_relay_direct_prefix"]),
    ("lane", ["queue::behind::tests","dr23_lane_direct_head","dr27_lane_causal"]),
]:
    for test in tests:
        result=subprocess.run([str(bins[arm]),test,"--nocapture","--test-threads=1"], cwd=trees[arm], env=env, timeout=300)
        if result.returncode:
            failures.append((arm,test,result.returncode))
for track in ("relay", "lane"):
    measure("baseline", track)
    measure(track, track)
    deltas = {}
    for pair in range(16):
        order = ["baseline", track] if pair % 2 == 0 else [track, "baseline"]
        results = {arm: measure(arm, track) for arm in order}
        for key, baseline in results["baseline"].items():
            candidate = results[track][key]
            assert baseline > 0
            delta = (candidate / baseline - 1) * 100
            deltas.setdefault(key, []).append(delta)
            print("DR53_PAIR", track, *key, pair, "baseline_ns=" + str(baseline), "candidate_ns=" + str(candidate), f"pct={delta:+.6f}", flush=True)
    for key, values in deltas.items():
        pct = statistics.median(values)
        print("DR53_GATE", track, *key, f"{pct:+.6f}", flush=True)
        if pct > 0:
            failures.append((track, *key, pct))
assert not failures, failures
