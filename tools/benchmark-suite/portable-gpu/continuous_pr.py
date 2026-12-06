"""Discover bounded benchmark work for the author's open performance PRs."""
import argparse
import hashlib
import json
import os
import re
import subprocess
from collections import defaultdict

UPSTREAM = "lobomfz/VIctory-xmem"
FORK = "tommiehansen/VIctory-xmem"
BRANCH = "prc/continuous-benchmark-coverage-20261206"
PARKED = {402, 584, 585, 595, 618, 650, 652}
NATIVE = {651: "windows-latest", 653: "ubuntu-24.04", 655: "windows-latest", 656: "windows-latest", 652: "windows-latest"}
SHA = re.compile(r"[0-9a-f]{40}")
JOB = re.compile(r"compare #(\d+) (cpu|software|native) ([0-9a-f]{40})")
LEGACY = re.compile(r"compare #(\d+) ([0-9a-f]{40}) ([0-9a-f]{40}) (cpu|software|native)")


def api(path):
	return json.loads(subprocess.check_output(["gh", "api", "--paginate", "--slurp", path], text=True))


def eligible(p):
	title = p["title"].lower()
	return (p["state"] == "open" and p["user"]["login"].lower() == "tommiehansen"
		and (p["head"].get("repo") or {}).get("full_name", "").lower() == FORK.lower()
		and p["base"]["repo"]["full_name"].lower() == UPSTREAM.lower()
		and p["number"] not in PARKED
		and (p["number"] in NATIVE or title.startswith("perf") or title.startswith(("feat(gpu)", "feat(shader)"))))


def routes(p):
	n = p["number"]
	title = p["title"].lower()
	# the private Vulkan path already failed software timing; native here
	# means the targeted capability/exactness fixture, not physical AMD.
	if n != 653:
		mode = "software" if "shader" in title or n == 656 else "cpu"
		os_name = "ubuntu-24.04" if mode == "software" else "windows-latest"
		yield mode, os_name
	if n in NATIVE:
		yield "native", NATIVE[n]


def route_key(n, head, base, mode):
	return hashlib.sha256(f"{n}:{head}:{base}:{mode}".encode()).hexdigest()[:40]


def job_identity(name):
	if m := JOB.fullmatch(name):
		n, mode, key = m.groups()
		return int(n), mode, key
	if m := LEGACY.fullmatch(name):
		n, head, base, mode = m.groups()
		return int(n), mode, route_key(int(n), head, base, mode)
	return None


def plan(prs, history, limit):
	rows = []
	last_pr_route = {}
	for (n, mode, _), attempts in history.items():
		last_pr_route[n, mode] = max(last_pr_route.get((n, mode), 0), max((a[0] for a in attempts), default=0))
	for p in prs:
		if not eligible(p):
			continue
		n, head, base = p["number"], p["head"]["sha"], p["base"]["sha"]
		if not SHA.fullmatch(head) or not SHA.fullmatch(base):
			raise ValueError("invalid PR revision")
		for mode, os_name in routes(p):
			key = route_key(n, head, base, mode)
			attempts = history.get((n, mode, key), [])
			if any(x[1] == "success" for x in attempts):
				continue
			# order by last attempt of the PR/route, even after a new head.
			# otherwise rapidly changing branches can starve stable PRs.
			last = last_pr_route.get((n, mode), 0)
			rows.append((last, 0 if n in (655, 656) else 1, n, mode,
				{"pr": n, "head": head, "base": base, "mode": mode, "os": os_name, "key": key}))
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
	pages = api(f"repos/{FORK}/actions/workflows/prc-paired-coverage.yml/runs?branch={BRANCH}&status=completed&per_page=100")
	runs = [r for page in pages for r in page["workflow_runs"]]
	for run in runs:
		for page in api(f"repos/{FORK}/actions/runs/{run['id']}/jobs?per_page=100"):
			for job in page["jobs"]:
				if key := job_identity(job["name"]):
					history[key].append((run["id"], job["conclusion"]))
	rows, pending = plan(prs, history, a.limit)
	matrix = json.dumps({"include": rows}, separators=(",", ":"))
	print(f"eligible pending routes: {pending}; selected: {len(rows)}")
	print(matrix)
	with open(os.environ["GITHUB_OUTPUT"], "a", encoding="utf-8") as out:
		out.write(f"matrix={matrix}\ncount={len(rows)}\n")
	with open(os.environ["GITHUB_STEP_SUMMARY"], "a", encoding="utf-8") as out:
		out.write(f"Eligible pending routes: {pending}; selected: {len(rows)}\n\n")
		out.write("| PR | Head | Target tip | Route |\n|---|---|---|---|\n")
		for r in rows:
			out.write(f"| #{r['pr']} | `{r['head']}` | `{r['base']}` | {r['mode']} |\n")


if __name__ == "__main__":
	main()
