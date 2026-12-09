#!/usr/bin/env python3
"""Diagnostic only: separate activation and independently compiled executable effects."""
import itertools
import json
import pathlib
import statistics
import time

import importlib.util

def load(name, path):
	spec = importlib.util.spec_from_file_location(name, path)
	module = importlib.util.module_from_spec(spec)
	spec.loader.exec_module(module)
	return module

runner = load("runner", "validation/sgm-precision.py")
gate = load("gate", "validation/sgm-3pct.py")
payload = runner.verify(pathlib.Path("windows-output"))
assessor = load("assessor", payload / "dr15-replay-assess.py")
out = pathlib.Path("activation-diagnostic")
out.mkdir()
arms = {
	"upstream": ("baseline", "baseline"),
	"off": ("semantic", "baseline"),
	"on": ("semantic", "semantic"),
}

def run(arm, filename):
	binary, mode = arms[arm]
	path = out / filename
	runner.replay(payload, binary, mode, path)
	return gate.load_replay(assessor, runner, path, mode)

def delta(a, b):
	return 100 * (b - a) / a if a else (0.0 if b == 0 else None)

# all six orders twice; no filtering or data-dependent stopping
orders = list(itertools.permutations(arms))
orders += list(reversed(orders))
for arm in arms:
	run(arm, f"warmup-{arm}.log")
blocks = []
for i, order in enumerate(orders):
	block = {}
	for arm in order:
		time.sleep(.25)
		block[arm] = run(arm, f"{i:02d}-{arm}.log")
	blocks.append(block)
results = []
for scenario in assessor.SCENARIOS:
	for metric in gate.METRICS:
		for a, b in (("upstream", "off"), ("off", "on"), ("upstream", "on")):
			av = [assessor.value(block[a][scenario], metric) for block in blocks]
			bv = [assessor.value(block[b][scenario], metric) for block in blocks]
			paired = [delta(x, y) for x, y in zip(av, bv)]
			pooled = delta(
				assessor.value([row for block in blocks for row in block[a][scenario]], metric),
				assessor.value([row for block in blocks for row in block[b][scenario]], metric))
			mean = statistics.mean(paired) if all(x is not None for x in paired) else None
			row = dict(scenario=scenario, metric=metric, contrast=f"{a}->{b}",
				pooled_pct=pooled, paired_pct=mean, block_pct=paired)
			results.append(row)
			print("SGM_ACTIVATION_DIAGNOSTIC", json.dumps(row), flush=True)
assert len(blocks) == 12 and len(results) == 84
report = dict(diagnostic_only=True, release_qualified=False, scored_frames=36*1024,
	orders=orders, arms=arms, results=results)
(out / "report.json").write_text(json.dumps(report, indent=2)+"\n")

