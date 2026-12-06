#!/usr/bin/env python3
"""Read native DR XV replay logs; keep correctness, preparation and wall separate."""
import argparse
import pathlib
import re
import statistics
import sys
import unittest

ORDER = ("baseline", "semantic", "semantic", "baseline",
         "semantic", "baseline", "baseline", "semantic")
SCENARIOS = ("clean", "sparse", "dense", "burst")
FIELDS = ("wall_ns", "prep_us", "announce_ns", "gpu_interval_us", "pack_us")

def percentile(values, numerator):
	values = sorted(values)
	return values[(len(values) * numerator + 99) // 100 - 1]

def metric(rows, field):
	values = [r[field] for r in rows]
	if field == "p50":
		return percentile(values, 50)
	if field == "p95":
		return percentile(values, 95)
	return statistics.mean(values)

def value(rows, name):
	if name in ("p50", "p95"):
		return percentile([r["wall_ns"] for r in rows], int(name[1:]))
	return metric(rows, name)

def load_block(path, mode):
	groups = {k: [] for k in SCENARIOS}
	seen = set()
	for line in path.read_text(encoding="utf-8-sig", errors="replace").splitlines():
		if "DR15_SAMPLE mode=" not in line:
			continue
		fields = dict(re.findall(r"(\w+)=([\w.]+)", line))
		if fields.get("mode") != mode or not fields.get("scenario", "").isdigit():
			raise ValueError(f"{path}: unexpected sample: {line}")
		kind = int(fields["scenario"])
		frame = int(fields["frame"])
		if kind not in range(4) or frame not in range(16, 272) or frame % 4 != kind or frame in seen:
			raise ValueError(f"{path}: invalid/duplicate frame {frame}")
		seen.add(frame)
		groups[SCENARIOS[kind]].append({k: int(fields[k]) for k in FIELDS})
	if len(seen) != 256 or any(len(rows) != 64 for rows in groups.values()):
		raise ValueError(f"{path}: incomplete samples: {len(seen)}")
	return groups

def assess(blocks, name):
	# A single noisy runner wait is not enough to assign a causal regression.
	# Require consistent direction in ABBA and BAAB and non-overlap of block
	# values before a strong conclusion. Mixed evidence remains inconclusive.
	base = [value(rows, name) for mode, rows in zip(ORDER, blocks) if mode == "baseline"]
	candidate = [value(rows, name) for mode, rows in zip(ORDER, blocks) if mode == "semantic"]
	pairs = [statistics.mean(candidate[:2]) - statistics.mean(base[:2]),
	         statistics.mean(candidate[2:]) - statistics.mean(base[2:])]
	b = value([r for mode, rows in zip(ORDER, blocks) if mode == "baseline" for r in rows], name)
	c = value([r for mode, rows in zip(ORDER, blocks) if mode == "semantic" for r in rows], name)
	if min(pairs) > 0 and min(candidate) > max(base):
		status = "regression"
	elif max(pairs) <= 0 and c <= b:
		status = "non-regressed"
	else:
		status = "inconclusive"
	return b, c, status

def report(blocks):
	lines = ["## DR XV native replay regression assessment",
	         "256 measured frames per mode/scenario, eight isolated ABBA/BAAB blocks.",
	         "Wall includes WARP completion wait; it is not game FPS or GPU timestamp.",
	         "",
	         "| Scenario | Metric | Baseline | Candidate | Absolute | Change | Assessment |",
	         "|---|---|---:|---:|---:|---:|---|"]
	statuses = []
	for kind in SCENARIOS:
		rows = [b[kind] for b in blocks]
		for name in ("wall_ns", "p50", "p95", "prep_us", "announce_ns", "pack_us", "gpu_interval_us"):
			b, c, status = assess(rows, name)
			if name in ("wall_ns", "p50", "p95", "prep_us"):
				statuses.append(status)
			scale = 1000 if name in ("wall_ns", "p50", "p95", "announce_ns") else 1
			pct = f"{(c / b - 1) * 100:+.2f}%" if b else ("0.00%" if c == 0 else "N/A")
			lines.append(f"| {kind} | {name} (us) | {b/scale:.3f} | {c/scale:.3f} | {(c-b)/scale:+.3f} | {pct} | {status} |")
	decision = ("regression" if "regression" in statuses else
	            "inconclusive" if "inconclusive" in statuses else "non-regressed")
	lines.extend(["", f"**Measured performance assessment: {decision}.**",
	              "Exact readback is a separate correctness gate. Inconclusive performance is not promotion evidence."])
	return "\n".join(lines) + "\n", decision

class TestAssessment(unittest.TestCase):
	def test_consistent_regression_and_variance(self):
		def blocks(base, candidate):
			return [[{"wall_ns": v}] for v in
			        (base[0], candidate[0], candidate[1], base[1],
			         candidate[2], base[2], base[3], candidate[3])]
		self.assertEqual(assess(blocks([10]*4, [11]*4), "wall_ns")[2], "regression")
		self.assertEqual(assess(blocks([10]*4, [9]*4), "wall_ns")[2], "non-regressed")
		self.assertEqual(assess(blocks([10, 30, 10, 30], [20]*4), "wall_ns")[2], "inconclusive")

def main():
	p = argparse.ArgumentParser()
	p.add_argument("--self-test", action="store_true")
	p.add_argument("--logs", type=pathlib.Path, default=pathlib.Path("."))
	p.add_argument("--output", type=pathlib.Path, default=pathlib.Path("dr15-replay-assessment.md"))
	p.add_argument("--require-no-regression", action="store_true")
	args = p.parse_args()
	if args.self_test:
		suite = unittest.defaultTestLoader.loadTestsFromTestCase(TestAssessment)
		return 0 if unittest.TextTestRunner().run(suite).wasSuccessful() else 1
	blocks = [load_block(args.logs / f"dr15-replay-{i}.log", mode) for i, mode in enumerate(ORDER)]
	md, decision = report(blocks)
	args.output.write_text(md, encoding="utf-8")
	print(md)
	return int(decision == "regression" or (args.require_no_regression and decision != "non-regressed"))

if __name__ == "__main__":
	sys.exit(main())
