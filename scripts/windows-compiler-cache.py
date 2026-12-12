#!/usr/bin/env python3
"""Cross-branch Windows compiler-object snapshots for public validation."""
import hashlib
import json
import os
import pathlib
import re
import shutil
import subprocess
import sys
import time
import urllib.error
import urllib.parse
import urllib.request
import zipfile

VERSION = "0.18.0"
ARCHIVE = f"sccache-v{VERSION}-x86_64-pc-windows-msvc.zip"
ARCHIVE_SHA256 = "8965c74d5e8a225244f741e18ad2f3f504f48228dc1bac948fc22761a348363d"
LEGACY_NAME = "windows-sccache-v1-x64-msvc-0180"
PREFIX = "windows-sccache-v2-x64-msvc-0180-"
def capacity():
	path = pathlib.Path('job/windows-cache-capacity')
	value = path.read_text(encoding='utf-8').strip() if path.is_file() else '1G'
	require(value in ('1G', '2G'), 'invalid cache capacity')
	return value

def snapshot_limit():
	return (2200 if capacity() == '2G' else 1100) * 1024 * 1024
ROOT = pathlib.Path(os.environ["RUNNER_TEMP"]) / "ci-windows-compiler-v1"
RESTORE = ROOT / "restore"
OBJECTS = ROOT / "objects"
TOOL = ROOT / "bin" / "sccache.exe"
REPO = os.environ["GITHUB_REPOSITORY"]
RUN = int(os.environ["GITHUB_RUN_ID"])
ATTEMPT = int(os.environ["GITHUB_RUN_ATTEMPT"])

def require(condition, message):
	if not condition:
		raise ValueError(message)

def sha(path):
	with path.open("rb") as stream:
		return hashlib.file_digest(stream, "sha256").hexdigest()

def out(path, **values):
	with open(os.environ[path], "a", encoding="utf-8") as stream:
		for key, value in values.items():
			require("\n" not in str(value) and "\r" not in str(value), "invalid output")
			stream.write(f"{key}={value}\n")

def api(path):
	require(re.fullmatch(r"[A-Za-z0-9_.-]+/[A-Za-z0-9_.-]+", REPO), "invalid repo")
	request = urllib.request.Request("https://api.github.com/repos/" + REPO + path, headers={
		"Authorization": "Bearer " + os.environ["GH_TOKEN"],
		"Accept": "application/vnd.github+json",
		"User-Agent": "windows-validation-compiler-cache",
	})
	with urllib.request.urlopen(request, timeout=25) as response:
		return json.load(response)

def inventory(root):
	require(root.is_dir() and not root.is_symlink(), "invalid cache root")
	files = {}
	total = 0
	for path in sorted(root.rglob("*")):
		require(not path.is_symlink() and not getattr(path, "is_junction", lambda: False)(), "cache link not allowed")
		if path.is_dir():
			continue
		require(path.is_file(), "not a regular cache file")
		rel = path.relative_to(root).as_posix()
		require(all(re.fullmatch(r"[A-Za-z0-9_.-]+", x) and x not in (".", "..") for x in rel.split("/")), "unsafe cache name")
		size = path.stat().st_size
		total += size
		require(total <= snapshot_limit() and len(files) < 100000, "compiler cache exceeds bounded snapshot")
		files[rel] = {"size": size, "sha256": sha(path)}
	return files

def family(branch):
	# owner + related workload; never use an unbounded branch/revision key
	name = branch.removeprefix("ci-windows/").lower()
	name = re.sub(r"-20[0-9]{6}(?:-[0-9]+)?$", "", name)
	name = re.sub(r"-(?:v[0-9]+|[0-9]{3})$", "", name)
	parts = name.split("-")
	if parts[0] == "sgm":
		parts = parts[:3]
	elif len(parts) >= 2 and re.fullmatch(r"dev[0-9]*", parts[0]):
		parts = parts[:2]
	else:
		parts = parts[:2]
	value = "-".join(parts)
	require(re.fullmatch(r"[a-z0-9][a-z0-9-]{0,47}", value), "invalid cache family")
	return value

def exact_export_reuse():
	# never start a second compilation for a byte-identical approved export
	raw = subprocess.check_output(["git", "cat-file", "blob", "HEAD:job/windows-build.json"])
	build = json.loads(raw)
	require(build.get("repository") == REPO, "unexpected build repository")
	inputs = build.get("inputs")
	require(isinstance(inputs, dict) and "job/windows.ps1" in inputs and len(inputs) <= 64, "invalid exporter inputs")
	for path, blob in inputs.items():
		require(re.fullmatch(r"job/[A-Za-z0-9_.-]+(?:/[A-Za-z0-9_.-]+)*", path) and re.fullmatch(r"[a-f0-9]{40}", blob), "invalid build input")
		require(all(part not in (".", "..") for part in pathlib.PurePosixPath(path).parts), "invalid build path")
	local = {}
	for line in subprocess.check_output(["git", "ls-tree", "-r", "HEAD", "job"], text=True).splitlines():
		meta, path = line.split("\t", 1)
		mode, kind, blob = meta.split()
		require(kind == "blob" and mode in ("100644", "100755"), "nonregular build input")
		local[path] = blob
	build_blob = local.pop("job/windows-build.json")
	require(local == inputs, "undeclared or changed exporter input")
	if pathlib.Path("job/windows-cache-mode").is_file() and pathlib.Path("job/windows-cache-mode").read_text().strip() == "cold":
		return
	if ATTEMPT > 1:
		# an explicit rerun of an existing immutable producer is intentional
		return
	fam = family(os.environ["GITHUB_REF_NAME"])
	try:
		runs = api("/actions/runs?status=success&per_page=100")["workflow_runs"]
		related = [r for r in runs if r["id"] != RUN and r.get("path") == ".github/workflows/ci-windows-export.yml" and r.get("event") == "push" and r.get("head_branch", "").startswith("ci-windows/") and family(r["head_branch"]) == fam and (r.get("head_repository") or {}).get("full_name") == REPO]
		for run in related[:12]:
			try:
				file = api("/contents/job/windows-build.json?ref=" + run["head_sha"])
			except urllib.error.HTTPError as err:
				if err.code == 404:
					continue
				raise
			if file.get("sha") != build_blob:
				continue
			commit = api("/git/commits/" + run["head_sha"])
			tree = api("/git/trees/" + commit["tree"]["sha"] + "?recursive=1")
			require(not tree["truncated"], "truncated producer tree")
			old = {x["path"]: x["sha"] for x in tree["tree"] if x["type"] == "blob" and x["path"].startswith("job/")}
			if old != {**inputs, "job/windows-build.json": build_blob}:
				continue
			if any(x.get("mode") not in ("100644", "100755") for x in tree["tree"] if x["type"] == "blob" and x["path"].startswith("job/")):
				continue
			jobs = api(f"/actions/runs/{run['id']}/attempts/{run['run_attempt']}/jobs?per_page=100")["jobs"]
			wins = [j for j in jobs if j["name"] == "windows_export" and j["conclusion"] == "success" and any(st["name"] == "Execute Windows export" and st["conclusion"] == "success" for st in j["steps"])]
			if len(wins) != 1:
				continue
			artifacts = api(f"/actions/runs/{run['id']}/artifacts?per_page=100")["artifacts"]
			matches = [x for x in artifacts if x["name"] == "windows-input" and not x["expired"] and re.fullmatch(r"sha256:[a-f0-9]{64}", x.get("digest") or "") and (x.get("workflow_run") or {}).get("head_sha") == run["head_sha"]]
			if len(matches) != 1:
				continue
			artifact = matches[0]
			pointer = {"repository": REPO, "run_id": run["id"], "attempt": run["run_attempt"], "queue_sha": run["head_sha"], "artifact_id": artifact["id"], "archive_digest": artifact["digest"], "source_manifest_sha256": hashlib.sha256(raw).hexdigest()}
			print("WINDOWS_EXPORT_REUSE " + json.dumps(pointer, sort_keys=True), flush=True)
			with open(os.environ["GITHUB_STEP_SUMMARY"], "a", encoding="utf-8") as stream:
				stream.write("Exact prior Windows export exists. No compilation or artifact download performed. Use the original approved producer pointer below.\n\n```json\n" + json.dumps(pointer, indent=2) + "\n```\n")
			# do not claim new Windows validation or produce a misleading new artifact
			sys.exit(78)
	except (OSError, ValueError, KeyError) as err:
		print("::warning::Exact reuse lookup unavailable; compile normally: " + type(err).__name__)
	print("WINDOWS_EXPORT_REUSE no exact related prior producer")

def plan():
	require(os.name == "nt" and os.environ.get("RUNNER_ARCH") == "X64", "Windows x64 cache only")
	ROOT.mkdir(parents=True, exist_ok=True)
	mode_path = pathlib.Path("job/windows-cache-mode")
	mode = mode_path.read_text(encoding="utf-8").strip() if mode_path.is_file() else "normal"
	require(mode in ("normal", "cold"), "invalid Windows cache mode")
	fam = family(os.environ["GITHUB_REF_NAME"])
	name = PREFIX + fam + ("-2g" if capacity() == "2G" else "")
	out("GITHUB_OUTPUT", enabled=str(mode == "normal").lower(), name=name, restore_name="", run_id="", restore_path=RESTORE, snapshot_path=ROOT / "snapshot")
	(ROOT / "family.json").write_text(json.dumps({"name": name, "family": fam}), encoding="utf-8")
	if mode == "cold":
		print("WINDOWS_COMPILER_CACHE disabled: declared cold-compile protocol")
		return
	try:
		# prefer independent workload-specific snapshots. Seed once from the
		# previous shared cache, prioritizing related runs when available.
		for snapshot_name in dict.fromkeys((name, PREFIX + fam, LEGACY_NAME)):
			items = api("/actions/artifacts?" + urllib.parse.urlencode({"name": snapshot_name, "per_page": 100}))["artifacts"]
			if not items:
				continue
			related = set()
			if snapshot_name == LEGACY_NAME:
				recent = api("/actions/runs?status=success&per_page=100")["workflow_runs"]
				for run in recent:
					try:
						if family(run["head_branch"]) == fam:
							related.add(run["id"])
					except (ValueError, KeyError):
						continue
			items = sorted(items, key=lambda x: ((x.get("workflow_run") or {}).get("id") in related, x["id"]), reverse=True)
			for artifact in items[:20]:
				if artifact["name"] != snapshot_name or artifact["expired"] or artifact["size_in_bytes"] > snapshot_limit() + 32*1024*1024:
					continue
				producer = artifact.get("workflow_run") or {}
				rid = producer.get("id")
				if not rid or rid == RUN:
					continue
				run = api(f"/actions/runs/{rid}")
				if run["path"] != ".github/workflows/ci-windows-export.yml" or run["head_sha"] != producer.get("head_sha") or not run["head_branch"].startswith("ci-windows/") or run["conclusion"] != "success":
					continue
				if snapshot_name != LEGACY_NAME and family(run["head_branch"]) != fam:
					continue
				jobs = api(f"/actions/runs/{rid}/attempts/{run['run_attempt']}/jobs?per_page=100")
				wins = [j for j in jobs["jobs"] if j["name"] == "windows_export" and j["status"] == "completed" and j["conclusion"] == "success"]
				if len(wins) != 1 or not any(st["name"] == "Publish compiled dependency snapshot" and st["conclusion"] == "success" for st in wins[0]["steps"]):
					continue
				(ROOT / "producer.json").write_text(json.dumps({"run_id": rid, "attempt": run["run_attempt"], "artifact_id": artifact["id"], "queue_sha": run["head_sha"], "name": snapshot_name}), encoding="utf-8")
				out("GITHUB_OUTPUT", run_id=rid, restore_name=snapshot_name)
				print(f"WINDOWS_COMPILER_CACHE family={fam} source={snapshot_name} run={rid} bytes={artifact['size_in_bytes']}")
				return
	except (OSError, ValueError, KeyError) as err:
		print(f"::warning::Compiler-cache lookup unavailable; clean compile: {type(err).__name__}")
	print(f"WINDOWS_COMPILER_CACHE family={fam} no compatible prior snapshot; clean compile")

def start():
	ROOT.mkdir(parents=True, exist_ok=True)
	restored = 0
	try:
		producer = json.loads((ROOT / "producer.json").read_text(encoding="utf-8"))
		m = json.loads((RESTORE / "cache-manifest.json").read_text(encoding="utf-8"))
		require(m["schema"] == 1 and m["name"] == producer["name"] and all(m[k] == producer[k] for k in ("run_id", "attempt", "queue_sha")), "cache producer mismatch")
		files = inventory(RESTORE / "objects")
		require(m["files"] == files and files, "cache snapshot integrity mismatch")
		require(not OBJECTS.exists(), "unexpected compiler cache directory")
		(RESTORE / "objects").rename(OBJECTS)
		restored = len(files)
	except (OSError, ValueError, KeyError) as err:
		print(f"WINDOWS_COMPILER_CACHE cold start: {type(err).__name__}")
		if OBJECTS.exists():
			shutil.rmtree(OBJECTS)
	OBJECTS.mkdir(exist_ok=True)
	( ROOT / "bin").mkdir(exist_ok=True)
	archive = ROOT / ARCHIVE
	url = f"https://github.com/mozilla/sccache/releases/download/v{VERSION}/{ARCHIVE}"
	with urllib.request.urlopen(url, timeout=60) as response, archive.open("wb") as stream:
		shutil.copyfileobj(response, stream)
	require(sha(archive) == ARCHIVE_SHA256, "sccache distribution checksum mismatch")
	with zipfile.ZipFile(archive) as z:
		entries = [n for n in z.namelist() if pathlib.PurePosixPath(n).name == "sccache.exe"]
		require(len(entries) == 1, "unexpected sccache release contents")
		with z.open(entries[0]) as source, TOOL.open("wb") as dest:
			shutil.copyfileobj(source, dest)
	env = dict(os.environ, SCCACHE_DIR=str(OBJECTS), SCCACHE_CACHE_SIZE=capacity(), CARGO_INCREMENTAL="0", RUSTC_WRAPPER=str(TOOL))
	# Cache keys remain compiler/flags/source/dependency based. Never restore raw Cargo target trees.
	subprocess.run([str(TOOL), "--version"], env=env, check=True)
	subprocess.run([str(TOOL), "--start-server"], env=env, check=True, timeout=60)
	subprocess.run([str(TOOL), "--zero-stats"], env=env, check=True)
	(ROOT / "started.json").write_text(json.dumps({"restored_files": restored, "start": time.time(), "source_name": producer.get("name") if restored else None}), encoding="utf-8")
	out("GITHUB_ENV", SCCACHE_DIR=OBJECTS, SCCACHE_CACHE_SIZE=capacity(), RUSTC_WRAPPER=TOOL, CARGO_INCREMENTAL="0", SCCACHE_IGNORE_SERVER_IO_ERROR="1")
	print(f"WINDOWS_COMPILER_CACHE ready restored_files={restored}")

def finish():
	out("GITHUB_OUTPUT", publish="false")
	if not (ROOT / "started.json").is_file():
		return
	env = dict(os.environ, SCCACHE_DIR=str(OBJECTS), SCCACHE_CACHE_SIZE=capacity())
	stats = subprocess.check_output([str(TOOL), "--show-stats", "--stats-format=json"], env=env, text=True, timeout=30)
	subprocess.run([str(TOOL), "--stop-server"], env=env, check=True, timeout=30)
	stats = json.loads(stats)
	started = json.loads((ROOT / "started.json").read_text(encoding="utf-8"))
	counts = stats.get("stats", {})
	def count(key):
		value = counts.get(key, 0)
		return value if isinstance(value, int) else sum(value.get("counts", {}).values())
	hits, misses = count("cache_hits"), count("cache_misses")
	files = inventory(OBJECTS)
	size = sum(f["size"] for f in files.values())
	print(f"WINDOWS_COMPILER_CACHE_RESULT restored_files={started['restored_files']} hits={hits} misses={misses} files={len(files)} bytes={size}")
	with open(os.environ["GITHUB_STEP_SUMMARY"], "a", encoding="utf-8") as stream:
		stream.write(f"\n## Windows compiled dependencies\n\nRestored objects: {started['restored_files']}; compiler cache hits: {hits}; misses: {misses}; stored bytes: {size}.\n")
	report = {"restored_files": started["restored_files"], "hits": hits, "misses": misses, "files": len(files), "bytes": size, "stats": stats}
	pathlib.Path("windows-output").mkdir(exist_ok=True)
	pathlib.Path("windows-output/compiler-cache-report.json").write_text(json.dumps(report, indent=2, sort_keys=True), encoding="utf-8")
	# Skip expensive re-upload on a pure hit. A new snapshot includes old and new content-addressed objects.
	name = json.loads((ROOT / "family.json").read_text(encoding="utf-8"))["name"]
	if not files or (started["restored_files"] and misses == 0 and started.get("source_name") == name):
		return
	snapshot = ROOT / "snapshot"
	snapshot.mkdir()
	OBJECTS.rename(snapshot / "objects")
	m = {"schema": 1, "name": name, "run_id": RUN, "attempt": ATTEMPT, "queue_sha": os.environ["GITHUB_SHA"], "files": files}
	(snapshot / "cache-manifest.json").write_text(json.dumps(m, sort_keys=True), encoding="utf-8")
	out("GITHUB_OUTPUT", publish="true")

if __name__ == "__main__":
	{"plan": plan, "start": start, "finish": finish, "exact-reuse": exact_export_reuse}[sys.argv[1]]()
