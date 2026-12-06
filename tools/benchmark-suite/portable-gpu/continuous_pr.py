"""Discover bounded benchmark work for the author's open performance PRs."""
import argparse
import hashlib
import json
import os
import re
import subprocess
from pathlib import Path
from collections import defaultdict

UPSTREAM = "lobomfz/VIctory-xmem"
FORK = "tommiehansen/VIctory-xmem"
BRANCH = "prc/continuous-benchmark-coverage-20261206"
PARKED = {402, 584, 585, 586, 595, 598, 618, 648, 650, 652}
# These are explicit non-generic gates, not silently parked PRs.
# Reopen a generic route only with a workload that reaches the mechanism.
EXCLUDED_GENERIC = {
	356: "Actual residency telemetry decision/fallback control; physical migration cost remains open.",
	352: "Lowering activation only; independent semantic execution still required.",
	381: "Native guard-path paired fixture; no generic substitution.",
	646: "Native full translation cost, not generic mapping workload.",
	408: "Generic CPU coverage 0/6; physical barrier timing and parity required (prior targeted CPU overhead +406.28%).",
	606: "Pinned actual translated/ACO route completed; no final ISA difference. Require new spill-positive workload.",
	617: "Original private shader captures and whole-dispatch parity required; generated shaders cannot qualify.",
	663: "Diagnostic timestamp lifecycle and overhead, not gameplay FPS.",
	664: "120 matched AMD triplets show increased ISA and VGPRs; suspend unchanged runs until physical net benefit or a materially cheaper architecture.",
	670: "WARP parity and matched AMD shader ISA established; fixed-function depth behavior and physical benefit require AMD execution.",
	672: "Exact direct/guest/thin duplicate-wait activation at pinned head; measure actual recording overhead and physical compute barrier cost, not generic CPU substitution.",
}
DR12_PENDING = ("resource abi", "resource_abi", "gpu memory architecture", "gpu_memory_architecture", "render graph", "render_graph", "semantic gpu memory", "semantic gpu work elimination")

def architecture_route(p):
	return any(name in p["title"].lower() for name in DR12_PENDING)

NATIVE = {356: "windows-latest", 352: "ubuntu-latest", 381: "windows-latest", 646: "windows-latest", 303: "ubuntu-24.04", 565: "windows-latest", 599: "windows-latest", 663: "windows-latest", 601: "windows-latest", 651: "windows-latest", 653: "ubuntu-24.04", 655: "windows-latest", 656: "windows-latest", 657: "windows-latest", 659: "windows-latest", 660: "windows-latest"}
SHA = re.compile(r"[0-9a-f]{40}")
JOB = re.compile(r"compare #(\d+) (cpu|software|native) ([0-9a-f]{40})")
LEGACY = re.compile(r"compare #(\d+) ([0-9a-f]{40}) ([0-9a-f]{40}) (cpu|software|native)")
PROOF = re.compile(r"qualified-route-(\d+)-(cpu|software|native)-([0-9a-f]{40})")
# Verified successful historical routes from run 47590692671. These jobs
# had truncated matrix names, so their identities were checked against
# the discovery matrix, successful jobs and raw artifact names.
LEGACY_VERIFIED = [
	(217, "52b3ad4f443dd3030b7a9a2cc7346ad7ec3b85d4", "b581f7e0a8086158953a64068ba29305d5450d68", "cpu"),
	(222, "268c1737520d004154d46241c22218f7ebd6c79e", "b581f7e0a8086158953a64068ba29305d5450d68", "cpu"),
	(651, "62e9f08e59edda437335b8bb58d818ad7bae8218", "8c4e6633098326b94873f86140974306824b0cce", "cpu"),
	(651, "62e9f08e59edda437335b8bb58d818ad7bae8218", "8c4e6633098326b94873f86140974306824b0cce", "native"),
]
# Run 47593100884: successful routes passed the comparison and
# post-run revision checks. Raw artifact names identify the exact mode.
LEGACY_SECOND = [
	(308, "8904c820e8b8178fe7e181246a20823987fe48d1", "b581f7e0a8086158953a64068ba29305d5450d68", "cpu"),
	(655, "dcbc7c9a6b104f146ad86969774caf9530a88b80", "8c4e6633098326b94873f86140974306824b0cce", "cpu"),
	(655, "dcbc7c9a6b104f146ad86969774caf9530a88b80", "8c4e6633098326b94873f86140974306824b0cce", "native"),
	(656, "5917d4af18b73e1954f88cbfebfe6bdb7bbe1348", "8c4e6633098326b94873f86140974306824b0cce", "software"),
	(656, "5917d4af18b73e1954f88cbfebfe6bdb7bbe1348", "8c4e6633098326b94873f86140974306824b0cce", "native"),
]


def api(path):
	return json.loads(subprocess.check_output(["gh", "api", "--paginate", "--slurp", path], text=True))


def eligible(p):
	title = p["title"].lower()
	return (p["state"] == "open" and p["user"]["login"].lower() == "tommiehansen"
		and (p["head"].get("repo") or {}).get("full_name", "").lower() == FORK.lower()
		and p["base"]["repo"]["full_name"].lower() == UPSTREAM.lower()
		and p["number"] not in PARKED
		and (architecture_route(p) or p["number"] in NATIVE or p["number"] in EXCLUDED_GENERIC or title.startswith("perf") or title.startswith(("feat(gpu)", "feat(shader)"))))


def routes(p):
	n = p["number"]
	title = p["title"].lower()
	if architecture_route(p):
		return # independent targeted route required after handover
	# the private Vulkan path already failed software timing; native here
	# means the targeted capability/exactness fixture, not physical AMD.
	if n not in (303, 565, 599, 653) and n not in EXCLUDED_GENERIC:
		mode = "software" if "shader" in title or n in (656, 660) else "cpu"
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


def proof_identity(name):
	if m := PROOF.fullmatch(name):
		n, mode, key = m.groups()
		return int(n), mode, key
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
			rows.append((last, 0 if n in (655, 656, 657, 659, 660) else 1, n, mode,
				{"pr": n, "head": head, "base": base, "mode": mode, "os": os_name, "key": key}))
	rows.sort(key=lambda x: x[:4])
	return [r[-1] for r in rows[:limit]], len(rows)


def coverage_audit(prs, history):
	"""Route coverage is not performance qualification."""
	rows=[]
	for p in sorted(prs,key=lambda p:p["number"]):
		if p["user"]["login"].lower()!="tommiehansen" or p["state"]!="open" or (p["head"].get("repo") or {}).get("full_name","").lower()!=FORK.lower():
			continue
		n,head,base=p["number"],p["head"]["sha"],p["base"]["sha"]
		if n in PARKED:
			state,note="parked","Previously recorded negative/blocked mechanism."
		elif architecture_route(p):
			state,note="missing_targeted_dr12_route","Register independent production benchmark after explicit handover."
		elif not eligible(p):
			state,note="nonperformance_or_unclassified","Review actual changed production path; no generic benchmark assumption."
		elif n in EXCLUDED_GENERIC:
			state,note="targeted_gate_open",EXCLUDED_GENERIC[n]
		else:
			state,note="route_evidence_only","Route result requires independent scope and net-benefit review."
		routes_seen=[]
		for mode,_ in routes(p) if eligible(p) else ():
			key=route_key(n,head,base,mode)
			attempts=history.get((n,mode,key),[])
			routes_seen.append(dict(mode=mode,key=key,qualified_route_runs=[r for r,status in attempts if status=="success"]))
		rows.append(dict(pr=n,title=p["title"],head=head,base=base,state=state,note=note,routes=routes_seen))
	return rows


def main():
	p = argparse.ArgumentParser()
	p.add_argument("--limit", type=int, default=8)
	a = p.parse_args()
	if not 1 <= a.limit <= 20:
		p.error("limit must be 1..20")
	prs = [x for page in api(f"repos/{UPSTREAM}/pulls?state=open&per_page=100") for x in page]
	history = defaultdict(list)
	for n, head, base, mode in LEGACY_VERIFIED:
		history[(n, mode, route_key(n, head, base, mode))].append((47590692671, "success"))
	for n, head, base, mode in LEGACY_SECOND:
		history[(n, mode, route_key(n, head, base, mode))].append((47593100884, "success"))
	pages = api(f"repos/{FORK}/actions/workflows/prc-paired-coverage.yml/runs?branch={BRANCH}&status=completed&per_page=100")
	runs = [r for page in pages for r in page["workflow_runs"]]
	for run in runs:
		for page in api(f"repos/{FORK}/actions/runs/{run['id']}/jobs?per_page=100"):
			for job in page["jobs"]:
				if key := job_identity(job["name"]):
					history[key].append((run["id"], "attempted" if job["conclusion"] == "success" else job["conclusion"]))
		# A qualified marker is uploaded only after the actual comparison
		# and its final author/head/base validation have succeeded. Unlike
		# matrix job display names, this identity is not truncated.
		for page in api(f"repos/{FORK}/actions/runs/{run['id']}/artifacts?per_page=100"):
			for artifact in page["artifacts"]:
				if key := proof_identity(artifact["name"]):
					history[key].append((run["id"], "success"))
	rows, pending = plan(prs, history, a.limit)
	audit=coverage_audit(prs,history)
	Path("coverage-audit.json").write_text(json.dumps(audit,indent=2)+"\n")
	print(f"coverage audit: {len(audit)} authored open PRs; targeted/missing gates are not qualified")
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
		out.write("\n### Explicit non-generic gates (not performance qualified)\n\n")
		for p in sorted(prs, key=lambda x: x["number"]):
			if eligible(p) and p["number"] in EXCLUDED_GENERIC:
				out.write(f"- #{p['number']} `{p['head']['sha']}`: {EXCLUDED_GENERIC[p['number']]}\n")
		out.write("\n### All authored open PR route audit (not a profitability verdict)\n\n")
		out.write("| PR | Head | State | Routes |\n|---|---|---|---|\n")
		for item in audit:
			route_note=", ".join(r["mode"]+":"+str(len(r["qualified_route_runs"])) for r in item["routes"]) or "none"
			out.write(f"| #{item['pr']} | {item['head']} | {item['state']} | {route_note} |\n")
		out.write("\nParked unchanged mechanisms: " + ", ".join(f"#{n}" for n in sorted(PARKED)) + "\n")


if __name__ == "__main__":
	main()
