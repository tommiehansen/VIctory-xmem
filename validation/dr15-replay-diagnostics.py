#!/usr/bin/env python3
"""Supplemental diagnostics; never used to delete observations or pass qualification."""
import pathlib
import random
import re
import statistics

SCENARIOS = ("clean", "sparse", "dense", "burst")

def load(path):
	groups = {k: [] for k in SCENARIOS}
	gpu = {}
	exact = []
	for line in path.read_text(encoding="utf-8-sig", errors="replace").splitlines():
		f = dict(re.findall(r"(\w+)=([\w.]+)", line))
		if "DR15_REPLAY_EXACT mode=" in line:
			exact.append(f)
		elif "DR15_GPU_SAMPLE mode=" in line:
			gpu[int(f["frame"])] = {k: int(v) for k, v in f.items() if k.endswith("_ns")}
		elif "DR15_SAMPLE mode=" in line:
			k = SCENARIOS[int(f["scenario"])]
			groups[k].append({k: int(v) for k, v in f.items() if k != "mode"})
	if len(exact) != 1:
		raise ValueError(f"{path}: missing/duplicate exact marker")
	frames = int(exact[0]["frames"])
	warm = int(exact[0]["warmup"])
	rows = [r for rs in groups.values() for r in rs]
	if sorted(r["frame"] for r in rows) != list(range(warm, warm+frames)):
		raise ValueError(f"{path}: incomplete or duplicate samples")
	if gpu and set(gpu) != {r["frame"] for r in rows}:
		raise ValueError(f"{path}: incomplete timestamp samples")
	for rs in groups.values():
		rs.sort(key=lambda r:r["frame"])
		for r in rs:
			r.update(gpu.get(r["frame"], {}))
	return groups

def pct(xs, p):
	return sorted(xs)[(len(xs)*p+99)//100-1]

def mean_ci(xs):
	# circular moving-block bootstrap: account for local serial correlation;
	# descriptive within-run interval, not independent runner uncertainty.
	rng = random.Random(15)
	n = len(xs)
	length = min(8, max(1, n // 4))
	draws = []
	for _ in range(1000):
		sample = []
		while len(sample) < n:
			start = rng.randrange(n)
			sample.extend(xs[(start+i)%n] for i in range(length))
		draws.append(statistics.mean(sample[:n]))
	draws.sort()
	return draws[25], draws[974]

def comparison(paths, labels):
	groups = [load(p) for p in paths]
	lines = ["| Scenario | Block | Mode | Mean µs | Median | p95 | p99 | Max | 95% block-bootstrap mean CI |",
	         "|---|---|---|---:|---:|---:|---:|---:|---|"]
	tails = []
	for kind in SCENARIOS:
		for path,label,g in zip(paths,labels,groups):
			rs = g[kind]
			xs = [r["wall_ns"]/1000 for r in rs]
			lo,hi = mean_ci(xs)
			lines.append(f"| {kind} | {path.stem} | {label} | {statistics.mean(xs):.2f} | {statistics.median(xs):.2f} | {pct(xs,95):.2f} | {pct(xs,99):.2f} | {max(xs):.2f} | {lo:.2f}–{hi:.2f} |")
			for r in rs:
				if r["wall_ns"] >= 30_000_000:
					tails.append((path.stem,kind,r))
		means = {}
		for label in dict.fromkeys(labels):
			rs = [r for g,l in zip(groups,labels) if l==label for r in g[kind]]
			xs = [r["wall_ns"]/1000 for r in rs]
			means[label] = statistics.mean(xs)
			without = (sum(xs)-max(xs))/(len(xs)-1)
			lines.append(f"\n{kind} {label}: full mean {means[label]:.2f} µs; leave-one-maximum-out sensitivity {without:.2f} µs (not a gate).")
			if "pre_queue_cpu_ns" in rs[0]:
				avg = lambda field: statistics.mean(r[field]/1000 for r in rs)
				normalized_prep = statistics.mean(r["prep_us"]-r["pre_queue_cpu_ns"]/1000 for r in rs)
				lines.append(f"  - {kind} {label}: normalized prep {normalized_prep:.2f} µs; queue CPU pre/body {avg('pre_queue_cpu_ns'):.2f}/{avg('body_queue_cpu_ns'):.2f}; signal {avg('signal_cpu_ns'):.2f}; GPU upload/body/gap {avg('upload_ns'):.2f}/{avg('consumer_ns'):.2f}/{avg('queue_gap_ns'):.2f}; CPU fence wait {avg('cpu_wait_ns'):.2f}.")
		if len(means)==2:
			x,z=means.values()
			lines.append(f"  - {kind}: full mean change {(z/x-1)*100:+.2f}%.")
	lines.append("\nAll ≥30 ms observations (none removed):")
	for path,kind,r in sorted(tails,key=lambda item:item[2]["wall_ns"],reverse=True):
		lines.append(f"- {path}/{kind}: {r}")
	if not tails:
		lines.append("- none")
	return "\n".join(lines)

def main():
	out = ["# DR XV supplemental diagnostics",
	       "Raw observations remain authoritative. p99 at small n may equal max. Within-block intervals are descriptive. Timestamp lists add diagnostic overhead; one-call samples keep one ExecuteCommandLists. Gap is nonnegative separation, not proof of no overlap. CPU normalized preparation subtracts only the measured pre-consumer queue call. No causal attribution to runner or GPU without evidence."]
	for prefix,labels in [
		("replay",["baseline","inline","inline","baseline","inline","baseline","baseline","inline"]),
		("aa",["A","A-control","A-control","A"]),
		("queue",["separate","inline","inline","separate","inline","separate","separate","inline"]),
		("timing",["baseline","inline","inline","baseline"]),
		("queue-timing",["separate","inline","inline","separate"]),
		("large-64",["baseline","inline","inline","baseline"]),
		("large-256",["baseline","inline","inline","baseline"])]:
		paths=[pathlib.Path(f"dr15-{prefix}-{i}.log") for i in range(len(labels))]
		out.append(f"\n## {prefix}")
		try:
			out.append(comparison(paths,labels))
		except (OSError,ValueError,KeyError) as err:
			out.append(f"Incomplete evidence: {err}")
			pathlib.Path("dr15-replay-diagnostics.md").write_text("\n".join(out),encoding="utf-8")
			raise
	pathlib.Path("dr15-replay-diagnostics.md").write_text("\n".join(out),encoding="utf-8")

if __name__ == "__main__":
	main()
