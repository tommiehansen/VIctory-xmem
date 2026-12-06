"""Discover bounded benchmark work for the author's open performance PRs."""
import argparse
import json
import os
import re
import subprocess
from collections import defaultdict

UPSTREAM = "lobomfz/VIctory-xmem"
FORK = "tommiehansen/VIctory-xmem"
BRANCH = "prc/continuous-benchmark-coverage-20261206"
PARKED = {402, 584, 585, 595, 618}
NATIVE = {650: "windows-latest", 651: "windows-latest", 652: "windows-latest", 653: "ubuntu-24.04"}
SHA = re.compile(r"[0-9a-f]{40}")
JOB = re.compile(r"compare #(\d+) ([0-9a-f]{40}) ([0-9a-f]{40}) (cpu|software|native)")


def api(path):
	return json.loads(subprocess.check_output(["gh", "api", "--paginate", "--slurp", path], text=True))


def eligible(p):
	title = p["title"].lower()
	return (p["state"] == "open" and p["user"]["login"].lower() == "tommiehansen"
		and (p["head"].get("repo") or {}).get("full_name", "").lower() == FORK.lower()
		and p["base"]["repo"]["full_name"].lower() == UPSTREAM.lower()
		and p["number"] not in PARKED
		and (title.startswith("perf") or title.startswith(("feat(gpu)", "feat(shader)"))))


def routes(p):
	n = p["number"]
	title = p["title"].lower()
	mode = "software" if "shader" in title or n == 653 else "cpu"
	os_name = "ubuntu-24.04" if mode == "software" else "windows-latest"
	yield mode, os_name
	if n in NATIVE:
		yield "native", NATIVE[n]


def plan(prs, history, limit):
	rows = []
	for p in prs:
		if not eligible(p):
			continue
		n, head, base = p["number"], p["head"]["sha"], p["base"]["sha"]
		if not SHA.fullmatch(head) or not SHA.fullmatch(base):
			raise ValueError("invalid PR revision")
		for mode, os_name in routes(p):
			key = (n, head, base, mode)
			attempts = history.get(key, [])
			if any(x[1] == "success" for x in attempts):
				continue
			# Retry unsuccessful work after never-attempted work; do not starve
			# newer candidates with a persistent unsupported adapter.
			last = max((x[0] for x in attempts), default=0)
			rows.append((last, 0 if n in NATIVE else 1, n, mode,
				{"pr": n, "head": head, "base": base, "mode": mode, "os": os_name}))
	rows.sort(key=lambda x: x[:4])
	return [r[-1] for r in rows[:limit]], len(rows)


def main():
	p = argparse.ArgumentParser()
	p.add_argument("--limit", type=int, default=8)
	a = p.parse_args()
	if not 1 <= a.limit <= 20:
		p.error("limit must be 1..20")
	prs = [x for page in api(f"repos/{UPSTREAM}/pulls?state=open&per_page=100") for x in page]
	history = defaultdict(list)
	pages = api(f"repos/{FORK}/actions/workflows/prc-paired-coverage.yml/runs?branch={BRANCH}&status=completed&per_page=20")
	runs = [r for page in pages for r in page["workflow_runs"]][:20]
	for run in runs:
		for page in api(f"repos/{FORK}/actions/runs/{run['id']}/jobs?per_page=100"):
			for job in page["jobs"]:
				m = JOB.fullmatch(job["name"])
				if m:
					n, h, b, mode = m.groups()
					history[(int(n), h, b, mode)].append((run["id"], job["conclusion"]))
	rows, pending = plan(prs, history, a.limit)
	matrix = json.dumps({"include": rows}, separators=(",", ":"))
	print(f"eligible pending routes: {pending}; selected: {len(rows)}")
	print(matrix)
	with open(os.environ["GITHUB_OUTPUT"], "a", encoding="utf-8") as out:
		out.write(f"matrix={matrix}\ncount={len(rows)}\n")


if __name__ == "__main__":
	main()
