"""Controlled fixed-order replay. No sample trimming, normalization or gate changes."""
import argparse
import hashlib
import json
import os
import pathlib
import platform
import subprocess
import sys
import time

ORDER = ("baseline", "semantic", "semantic", "baseline",
         "semantic", "baseline", "baseline", "semantic")
TEST = {"baseline": "host::dr15_independent_upstream_exact",
        "semantic": "host::dr15_run_staging_replay_exact"}


def sha256(path):
	return hashlib.sha256(path.read_bytes()).hexdigest()


def run(exe, mode, path):
	env = os.environ.copy()
	env.update(VICTORY_D3D12_WARP="1", DR15_REPLAY_MODE=mode,
	           VICTORY_SGM_RUN_STAGING="1" if mode == "semantic" else "0",
	           VICTORY_HEAP_DEDUP="0", VICTORY_HEAP_JOURNAL="0")
	# The child starts with the same priority in every arm. No real-time class,
	# affinity restriction, concurrent test, compiler or log-pipe reader.
	with path.open("wb") as out:
		result = subprocess.run(
			[str(exe.resolve()), TEST[mode], "--exact", "--ignored",
			 "--nocapture", "--test-threads=1"], env=env, stdout=out,
			stderr=subprocess.STDOUT, timeout=90, check=False,
			creationflags=subprocess.ABOVE_NORMAL_PRIORITY_CLASS)
	if result.returncode:
		print(path.read_text(encoding="utf-8", errors="replace")[-8000:])
		raise RuntimeError(f"{path}: exit {result.returncode}")
	text = path.read_text(encoding="utf-8", errors="replace")
	if text.count(f"DR15_REPLAY_EXACT mode={mode} frames=1024 warmup=16 bytes=1048576") != 1:
		raise RuntimeError(f"{path}: missing exact result")


def main():
	p = argparse.ArgumentParser()
	p.add_argument("--block", type=int, choices=(0, 1), required=True)
	p.add_argument("--binaries", type=pathlib.Path, required=True)
	p.add_argument("--output", type=pathlib.Path, required=True)
	a = p.parse_args()
	out = a.output
	out.mkdir(parents=True, exist_ok=True)
	binaries = {"baseline": a.binaries / "0.exe", "semantic": a.binaries / "1.exe"}
	metadata = {"block": a.block, "source_run": 48176560810,
	            "baseline": "87b44a58beefbb273277cf87ab2192a7126f0d55",
	            "candidate": "de246329dfdf08abbc8f861b666589d9ca7a5a73",
	            "binaries": {k: sha256(v) for k, v in binaries.items()},
	            "platform": platform.platform(), "cpu_count": os.cpu_count(),
	            "processor": platform.processor(), "priority": "ABOVE_NORMAL",
	            "runner_image": os.environ.get("ImageVersion", ""),
	            "runs": []}
	# Both executables get equal fixed process-level warm-up. These two runs
	# are predetermined, retained and explicitly outside the 16 scored runs.
	for mode in (("baseline", "semantic") if a.block == 0 else ("semantic", "baseline")):
		run(binaries[mode], mode, out / f"warmup-{mode}.log")
	for i in range(a.block * 4, a.block * 4 + 4):
		mode = ORDER[i]
		# Alternate the placement of matched A/A controls, rather than always
		# putting them after the measured arm. ABBA/BAAB remains unchanged.
		arms = [(mode, f"dr15-replay-{i}.log"), ("baseline", f"dr15-control-{i}.log")]
		if (i + a.block) % 2:
			arms.reverse()
		for label, name in arms:
			time.sleep(0.5)
			begin = time.monotonic_ns()
			run(binaries[label], label, out / name)
			metadata["runs"].append({"file": name, "mode": label,
			                         "elapsed_ns": time.monotonic_ns() - begin})
			(out / "environment.json").write_text(json.dumps(metadata, indent=2), encoding="utf-8")
			print(f"{name}: exact; {metadata['runs'][-1]['elapsed_ns']/1e9:.2f}s", flush=True)
	return 0


if __name__ == "__main__":
	sys.exit(main())
