#!/usr/bin/env python3
"""Read native DR XV replay logs; keep correctness, preparation and wall separate."""
import argparse
import math
import pathlib
import re
import statistics
import sys
import tempfile
import unittest

ORDER = ("baseline", "semantic", "semantic", "baseline",
         "semantic", "baseline", "baseline", "semantic")
SCENARIOS = ("clean", "sparse", "dense", "burst")
CONFIDENCE_ORDER = ORDER * 4  # eight independently started four-process blocks
CONFIDENCE_T90 = 1.4149239276488585  # one-sided Student t, df=7
PRIMARY_FRAMES = 1024
WARM = 16
FIELDS = ("wall_ns", "prep_us", "announce_ns", "gpu_interval_us", "pack_us")
COUNTS = ("logical_bytes", "ranges", "raw_bytes", "raw_runs", "scatter_words")
ANNOUNCE_COUNTS = (0, 1, 1, 16)
RAW_FIELDS = ("raw_announce_ns", "announce_calls")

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
	summaries = {}
	exact = 0
	for line in path.read_text(encoding="utf-8-sig", errors="replace").splitlines():
		if "DR15_REPLAY_EXACT mode=" in line:
			fields = dict(re.findall(r"(\w+)=([\w.]+)", line))
			if fields != {"mode": mode, "frames": str(PRIMARY_FRAMES), "warmup": str(WARM), "bytes": "1048576"}:
				raise ValueError(f"{path}: invalid exact marker")
			exact += 1
			continue
		if "DR15_REPLAY mode=" in line:
			fields = dict(re.findall(r"(\w+)=([\w.]+)", line))
			kind = fields.get("scenario")
			if fields.get("mode") != mode or kind not in SCENARIOS or kind in summaries or fields.get("exact") != "1":
				raise ValueError(f"{path}: invalid/duplicate scenario summary")
			summaries[kind] = fields
			continue
		if "DR15_SAMPLE mode=" not in line:
			continue
		fields = dict(re.findall(r"(\w+)=([\w.]+)", line))
		if fields.get("mode") != mode or not fields.get("scenario", "").isdigit():
			raise ValueError(f"{path}: unexpected sample: {line}")
		kind = int(fields["scenario"])
		frame = int(fields["frame"])
		if kind not in range(4) or frame not in range(WARM, WARM + PRIMARY_FRAMES) or frame % 4 != kind or frame in seen:
			raise ValueError(f"{path}: invalid/duplicate frame {frame}")
		seen.add(frame)
		row = {k: int(fields[k]) for k in FIELDS + RAW_FIELDS}
		if row["announce_calls"] != ANNOUNCE_COUNTS[kind]:
			raise ValueError(f"{path}: wrong announcement count for frame {frame}")
		if row["raw_announce_ns"] < 0 or row["announce_ns"] != (row["raw_announce_ns"] if row["announce_calls"] else 0):
			raise ValueError(f"{path}: inconsistent actual/raw announcement time for frame {frame}")
		groups[SCENARIOS[kind]].append(row)
	if exact != 1 or len(summaries) != 4 or len(seen) != PRIMARY_FRAMES or any(len(rows) != PRIMARY_FRAMES // 4 for rows in groups.values()):
		raise ValueError(f"{path}: incomplete correctness evidence: {len(seen)} frames, {exact} exact markers")
	for kind, rows in groups.items():
		summary = summaries[kind]
		if int(summary["frames"]) != len(rows):
			raise ValueError(f"{path}: mismatched frame count for {kind}")
		for k in FIELDS + RAW_FIELDS:
			if int(summary[k]) != sum(r[k] for r in rows):
				raise ValueError(f"{path}: inconsistent {kind}/{k}")
		counts = {k: int(summary[k]) for k in COUNTS}
		if any(v < 0 for v in counts.values()) or counts["raw_bytes"] + counts["scatter_words"] * 4 != counts["logical_bytes"]:
			raise ValueError(f"{path}: inconsistent logical/native upload accounting")
	return groups

def assess(blocks, name):
	# A single noisy runner wait is not enough to assign a causal regression.
	# Require consistent direction in both ABBA and BAAB. Overlapping
	# block distributions do not erase an observed paired regression.
	# Mixed directions remain inconclusive, and never pass the strict gate.
	base = [value(rows, name) for mode, rows in zip(ORDER, blocks) if mode == "baseline"]
	candidate = [value(rows, name) for mode, rows in zip(ORDER, blocks) if mode == "semantic"]
	pairs = [statistics.mean(candidate[:2]) - statistics.mean(base[:2]),
	         statistics.mean(candidate[2:]) - statistics.mean(base[2:])]
	b = value([r for mode, rows in zip(ORDER, blocks) if mode == "baseline" for r in rows], name)
	c = value([r for mode, rows in zip(ORDER, blocks) if mode == "semantic" for r in rows], name)
	if min(pairs) > 0 and c > b:
		status = "regression"
	elif max(pairs) <= 0 and c <= b:
		status = "non-regressed"
	else:
		status = "inconclusive"
	return b, c, status

def report(blocks):
	lines = ["## DR XV native replay regression assessment",
	         f"{PRIMARY_FRAMES} measured frames per mode/scenario, eight isolated ABBA/BAAB blocks.",
	         "Wall includes WARP completion wait; it is not game FPS or GPU timestamp.",
	         "",
	         "| Scenario | Metric | Baseline | Candidate | Absolute | Change | Assessment |",
	         "|---|---|---:|---:|---:|---:|---|"]
	statuses = []
	for kind in SCENARIOS:
		rows = [b[kind] for b in blocks]
		for name in ("wall_ns", "p50", "p95", "prep_us", "announce_ns", "pack_us", "gpu_interval_us"):
			b, c, status = assess(rows, name)
			# No confirmed regression is acceptable, including component
			# costs that used to be diagnostic-only. End-to-end and prep
			# still require affirmative paired non-regression evidence.
			if status == "regression" or name in ("wall_ns", "p50", "p95", "prep_us"):
				statuses.append(status)
			scale = 1000 if name in ("wall_ns", "p50", "p95", "announce_ns") else 1
			pct = f"{(c / b - 1) * 100:+.2f}%" if b else ("0.00%" if c == 0 else "N/A")
			lines.append(f"| {kind} | {name} (us) | {b/scale:.3f} | {c/scale:.3f} | {(c-b)/scale:+.3f} | {pct} | {status} |")
	decision = ("regression" if "regression" in statuses else
	            "inconclusive" if "inconclusive" in statuses else "non-regressed")
	# Keep the raw empty-loop timer visible, including the previous paired
	# classification. It measures no title write or callback in either arm;
	# every nonempty announcement retains the original measured interval.
	b, c, timer_status = assess([block["clean"] for block in blocks], "raw_announce_ns")
	lines.extend(["", f"Clean empty-loop timer (0 announcements in every frame): {b:.1f} -> {c:.1f} ns; raw paired classification: {timer_status}.",
	              "This timer-only control is not production announcement work. All actual announcement costs and other performance gates remain mandatory.",
	              f"**Measured performance assessment: {decision}.**",
	              "Exact readback is a separate correctness gate. Inconclusive performance is not promotion evidence."])
	return "\n".join(lines) + "\n", decision

def paired_confidence(blocks, name):
	# A fixed four-process block is the sampling unit, not a frame.
	# Each block has two baseline and two candidate processes. Keep
	# every process; never stop early or select favorable repetitions.
	if len(blocks) != len(CONFIDENCE_ORDER):
		raise ValueError("incomplete paired confidence evidence")
	differences = []
	for start in range(0, len(blocks), 4):
		pairs = list(zip(CONFIDENCE_ORDER[start:start+4], blocks[start:start+4]))
		b = statistics.mean(value(rows, name) for mode, rows in pairs if mode == "baseline")
		c = statistics.mean(value(rows, name) for mode, rows in pairs if mode == "semantic")
		differences.append(c-b)
	mean = statistics.mean(differences)
	upper = mean + CONFIDENCE_T90 * statistics.stdev(differences) / math.sqrt(len(differences))
	base = value([r for mode, rows in zip(CONFIDENCE_ORDER, blocks) if mode == "baseline" for r in rows], name)
	candidate = value([r for mode, rows in zip(CONFIDENCE_ORDER, blocks) if mode == "semantic" for r in rows], name)
	qualified = upper <= 0 and candidate <= base and all(statistics.mean(differences[i::2]) <= 0 for i in (0,1))
	return base, candidate, mean, upper, qualified

def confidence_report(blocks, dedup=False):
	scenarios = DEDUP_SCENARIOS if dedup else SCENARIOS
	metrics = ("announce_ns", "wall_ns", "uploaded") if dedup else ("wall_ns", "p50", "p95", "prep_us", "announce_ns", "pack_us", "gpu_interval_us")
	lines = ["## Fixed independent-block 90% one-sided confidence assessment",
	         "32 isolated processes, eight paired ABBA/BAAB blocks. Each block is one observation; no frame-level pseudo-replication.",
	         "The upper bound is for the mean paired block difference (Student t; approximate under independent block sampling).",
	         "Pooled results and both orientation means must also be nonpositive. This is additional evidence, not a waiver of any original gate.",
	         "", "| Scenario | Metric | Baseline | Candidate | Paired mean delta | 90% upper delta | Qualified |",
	         "|---|---|---:|---:|---:|---:|---|"]
	ok = True
	for kind in scenarios:
		rows = [b[kind] for b in blocks]
		for name in metrics:
			b,c,delta,upper,qualified = paired_confidence(rows,name)
			ok &= qualified
			scale = 1e6 if dedup and name != "uploaded" else (1000 if not dedup and name in ("wall_ns","p50","p95","announce_ns") else 1)
			unit = ("bytes" if name == "uploaded" else "ms/16 frames") if dedup else "us"
			lines.append(f"| {kind} | {name} ({unit}) | {b/scale:.3f} | {c/scale:.3f} | {delta/scale:+.3f} | {upper/scale:+.3f} | {'yes' if qualified else 'no'} |")
	lines.append(f"\n**90% paired confidence assessment: {'qualified' if ok else 'not established'}.**")
	return "\n".join(lines)+"\n",ok

class TestAssessment(unittest.TestCase):
	def test_paired_confidence_requires_all_fixed_blocks(self):
		def blocks(delta):
			return [[{"wall_ns": 100 + (delta[i//4] if mode == "semantic" else 0)}] for i,mode in enumerate(CONFIDENCE_ORDER)]
		self.assertTrue(paired_confidence(blocks([-10]*8),"wall_ns")[-1])
		self.assertFalse(paired_confidence(blocks([10]*8),"wall_ns")[-1])
		self.assertFalse(paired_confidence(blocks([-20,20]*4),"wall_ns")[-1])
		self.assertTrue(paired_confidence(blocks([0]*8),"wall_ns")[-1])
		with self.assertRaises(ValueError):
			paired_confidence(blocks([-10]*8)[:-1],"wall_ns")

	def test_component_regression_blocks_promotion(self):
		from unittest.mock import patch
		blocks = [{kind: {} for kind in SCENARIOS} for _ in range(8)]
		def component(rows, name):
			if name == "announce_ns":
				return 10, 11, "regression"
			return 10, 9, "non-regressed"
		with patch(__name__ + ".assess", side_effect=component):
			self.assertEqual(report(blocks)[1], "regression")

	def test_consistent_regression_and_variance(self):
		def blocks(base, candidate):
			return [[{"wall_ns": v}] for v in
			        (base[0], candidate[0], candidate[1], base[1],
			         candidate[2], base[2], base[3], candidate[3])]
		self.assertEqual(assess(blocks([10]*4, [11]*4), "wall_ns")[2], "regression")
		self.assertEqual(assess(blocks([10]*4, [9]*4), "wall_ns")[2], "non-regressed")
		self.assertEqual(assess(blocks([10, 30, 10, 30], [20]*4), "wall_ns")[2], "non-regressed")
		self.assertEqual(assess(blocks([10, 30, 10, 30], [21]*4), "wall_ns")[2], "regression")
		self.assertEqual(assess(blocks([10, 10, 30, 30], [20]*4), "wall_ns")[2], "inconclusive")

	def test_complete_frame_evidence_and_native_counts(self):
		lines = []
		for i in range(WARM, WARM + PRIMARY_FRAMES):
			count = ANNOUNCE_COUNTS[i % 4]
			row = {k: 1 for k in FIELDS}
			row.update(announce_ns=int(count != 0), raw_announce_ns=1, announce_calls=count)
			lines.append(f"DR15_SAMPLE mode=baseline scenario={i%4} frame={i} " + " ".join(f"{k}={v}" for k, v in row.items()))
		for i, kind in enumerate(SCENARIOS):
			count = ANNOUNCE_COUNTS[i]
			frames = PRIMARY_FRAMES // 4
			row = {k: frames for k in FIELDS}
			row.update(announce_ns=frames * int(count != 0), raw_announce_ns=frames, announce_calls=frames * count)
			lines.append(f"DR15_REPLAY mode=baseline scenario={kind} frames={frames} exact=1 " +
			             " ".join(f"{k}={v}" for k, v in row.items()) + " " +
			             " ".join(f"{k}=0" for k in COUNTS))
		lines.append(f"DR15_REPLAY_EXACT mode=baseline frames={PRIMARY_FRAMES} warmup={WARM} bytes=1048576")
		with tempfile.TemporaryDirectory() as tmp:
			path = pathlib.Path(tmp) / "block.log"
			path.write_text("\n".join(lines), encoding="utf-8")
			self.assertEqual(sum(map(len, load_block(path, "baseline").values())), PRIMARY_FRAMES)
			# Reject both a fabricated zero for actual work and an omitted
			# or misclassified clean producer. Raw timing is always retained.
			for index, before, after in ((1, "announce_ns=1", "announce_ns=0"),
			                             (0, "announce_calls=0", "announce_calls=1")):
				bad = list(lines)
				bad[index] = bad[index].replace(before, after, 1)
				path.write_text("\n".join(bad), encoding="utf-8")
				with self.assertRaises(ValueError):
					load_block(path, "baseline")
			path.write_text("\n".join(lines[:-1]), encoding="utf-8")
			with self.assertRaises(ValueError):
				load_block(path, "baseline")

class TestDedupAssessment(unittest.TestCase):
	def test_complete_dedup_evidence_and_regression(self):
		def evidence(mode):
			enabled = int(mode == "semantic")
			n = 16*12*(1<<20)
			upload = 147456 if enabled else n
			lines = [f"DR15_HEAP_DEDUP_EXACT enabled={enabled} frames=16 announced={n} uploaded={upload} announce_ns=100 wall_ns=200 fused_bytes=0",
			         f"DR15_HEAP_DEDUP_DENSITY_EXACT enabled={enabled} bytes=4194304"]
			for kind in ("dense", "concurrent"):
				lines.append(f"DR15_HEAP_DEDUP_WORKLOAD_EXACT scenario={kind} enabled={enabled} frames=16 announced={n} uploaded={n} announce_ns=100 wall_ns=200")
			return lines
		with tempfile.TemporaryDirectory() as tmp:
			blocks = []
			for i, mode in enumerate(ORDER):
				path = pathlib.Path(tmp) / f"dr15-dedup-{i}.log"
				lines = evidence(mode)
				path.write_text("\n".join(lines), encoding="utf-8")
				blocks.append(load_dedup(path, mode))
			self.assertEqual(dedup_report(blocks)[1], "non-regressed")
			for mode, block in zip(ORDER, blocks):
				if mode == "semantic":
					block["dense"][0]["announce_ns"] += 1
			self.assertEqual(dedup_report(blocks)[1], "regression")
			path.write_text("\n".join(lines[:-1]), encoding="utf-8")
			with self.assertRaises(ValueError):
				load_dedup(path, mode)

def aa_report(blocks):
	# A/A uses the same executable, route and workload in every arm.
	# Label processes by their fixed ABBA/BAAB positions only. Environmental
	# variation is disclosed, never subtracted from the primary A/B gate.
	lines = ["## Matched baseline A/A environmental control",
	         "Eight isolated 1024-frame processes, identical production baseline.",
	         "A/A direction is diagnostic only; it cannot waive an A/B failure.",
	         "", "| Scenario | Metric | A | A-control | Delta | Direction |",
	         "|---|---|---:|---:|---:|---|"]
	for kind in SCENARIOS:
		rows = [block[kind] for block in blocks]
		for name in ("wall_ns", "p50", "p95", "prep_us", "announce_ns", "pack_us", "gpu_interval_us"):
			b, c, status = assess(rows, name)
			pct = f"{(c/b-1)*100:+.2f}%" if b else ("0.00%" if c == 0 else "N/A")
			scale = 1000 if name in ("wall_ns", "p50", "p95", "announce_ns") else 1
			lines.append(f"| {kind} | {name} (us) | {b/scale:.3f} | {c/scale:.3f} | {pct} | {status} |")
	return "\n".join(lines)+"\n"

DEDUP_SCENARIOS = ("sparse", "dense", "concurrent")

def load_dedup(path, mode):
	groups = {}
	density_exact = 0
	enabled = str(int(mode == "semantic"))
	for line in path.read_text(encoding="utf-8-sig", errors="replace").splitlines():
		if "DR15_HEAP_DEDUP_DENSITY_EXACT enabled=" in line:
			f = dict(re.findall(r"(\w+)=([\w.]+)", line))
			if f != {"enabled": enabled, "bytes": "4194304"}:
				raise ValueError(f"{path}: invalid density transition marker")
			density_exact += 1
			continue
		sparse = "DR15_HEAP_DEDUP_EXACT enabled=" in line
		if not sparse and "DR15_HEAP_DEDUP_WORKLOAD_EXACT scenario=" not in line:
			continue
		f = dict(re.findall(r"(\w+)=([\w.]+)", line))
		kind = "sparse" if sparse else f.get("scenario")
		if kind not in DEDUP_SCENARIOS or kind in groups or f.get("enabled") != enabled or f.get("frames") != "16":
			raise ValueError(f"{path}: unexpected or repeated workload marker")
		row = {k: int(f[k]) for k in ("announced", "uploaded", "announce_ns", "wall_ns")}
		if row["announced"] != 16*12*(1<<20) or not 0 <= row["uploaded"] <= row["announced"] or not 0 < row["announce_ns"] <= row["wall_ns"]:
			raise ValueError(f"{path}: invalid workload accounting")
		if not int(enabled) and row["uploaded"] != row["announced"]:
			raise ValueError(f"{path}: invalid baseline upload accounting")
		groups[kind] = [row]
	if density_exact != 1 or set(groups) != set(DEDUP_SCENARIOS):
		raise ValueError(f"{path}: incomplete exact dedup evidence")
	return groups

def dedup_report(blocks):
	lines = ["## HeapFeed deduplication: independent paired processes",
	         "Eight ABBA/BAAB processes; 16 exact frames per workload per process.",
	         "Wall includes native completion and full readback comparison.",
	         "", "| Workload | Metric | Baseline | Candidate | Change | Assessment |",
	         "|---|---|---:|---:|---:|---|"]
	statuses = []
	for kind in DEDUP_SCENARIOS:
		rows = [b[kind] for b in blocks]
		for name in ("announce_ns", "wall_ns", "uploaded"):
			b, c, status = assess(rows, name)
			statuses.append(status)
			scale = 1 if name == "uploaded" else 1e6
			unit = "bytes" if name == "uploaded" else "ms/16 frames"
			pct = f"{(c/b-1)*100:+.2f}%" if b else ("0.00%" if c == 0 else "N/A")
			lines.append(f"| {kind} | {name} ({unit}) | {b/scale:.3f} | {c/scale:.3f} | {pct} | {status} |")
	decision = ("regression" if "regression" in statuses else
	            "inconclusive" if "inconclusive" in statuses else "non-regressed")
	lines.extend(["", f"**Measured dedup performance assessment: {decision}.**",
	              "Inconclusive is not a pass. No timing is removed or normalized by A/A."])
	return "\n".join(lines)+"\n", decision

def main():
	p = argparse.ArgumentParser()
	p.add_argument("--self-test", action="store_true")
	p.add_argument("--logs", type=pathlib.Path, default=pathlib.Path("."))
	p.add_argument("--output", type=pathlib.Path, default=pathlib.Path("dr15-replay-assessment.md"))
	p.add_argument("--require-no-regression", action="store_true")
	p.add_argument("--aa-control", action="store_true")
	p.add_argument("--dedup", action="store_true")
	p.add_argument("--paired-confidence", action="store_true")
	args = p.parse_args()
	if args.self_test:
		suite = unittest.TestSuite(unittest.defaultTestLoader.loadTestsFromTestCase(cls) for cls in (TestAssessment, TestDedupAssessment))
		return 0 if unittest.TextTestRunner().run(suite).wasSuccessful() else 1
	if args.paired_confidence:
		loader = load_dedup if args.dedup else load_block
		prefix = "dr15-dedup-" if args.dedup else "dr15-replay-"
		blocks = [loader(args.logs / f"{prefix}{i}.log",mode) for i,mode in enumerate(CONFIDENCE_ORDER)]
		md,qualified = confidence_report(blocks,args.dedup)
		args.output.write_text(md,encoding="utf-8")
		print(md)
		return int(not qualified and args.require_no_regression)
	if args.aa_control:
		blocks = [load_block(args.logs / f"dr15-control-{i}.log", "baseline") for i in range(len(ORDER))]
		md = aa_report(blocks)
		args.output.write_text(md, encoding="utf-8")
		print(md)
		return 0
	if args.dedup:
		blocks = [load_dedup(args.logs / f"dr15-dedup-{i}.log", mode) for i, mode in enumerate(ORDER)]
		md, decision = dedup_report(blocks)
		args.output.write_text(md, encoding="utf-8")
		print(md)
		return int(decision == "regression" or (args.require_no_regression and decision != "non-regressed"))
	blocks = [load_block(args.logs / f"dr15-replay-{i}.log", mode) for i, mode in enumerate(ORDER)]
	md, decision = report(blocks)
	args.output.write_text(md, encoding="utf-8")
	print(md)
	return int(decision == "regression" or (args.require_no_regression and decision != "non-regressed"))

if __name__ == "__main__":
	sys.exit(main())
