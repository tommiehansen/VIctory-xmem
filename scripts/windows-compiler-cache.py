#!/usr/bin/env python3
"""Cross-branch Windows compiler-object snapshots for public validation."""
import base64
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
NAME = "windows-sccache-v1-x64-msvc-0180"
MAX_BYTES = 1100 * 1024 * 1024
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
		require(total <= MAX_BYTES and len(files) < 100000, "compiler cache exceeds bounded snapshot")
		files[rel] = {"size": size, "sha256": sha(path)}
	return files

def exporter_root(script):
	match = re.search(r"(?m)^\s*\$root\s*=\s*Join-Path\s+\$env:RUNNER_TEMP\s+'([A-Za-z0-9_.-]+)'\s*$", script)
	return match.group(1).lower() if match else None

def producer_root(commit):
	path = "/contents/job/windows.ps1?" + urllib.parse.urlencode({"ref": commit})
	try:
		obj = api(path)
		require(obj.get("encoding") == "base64", "unknown exporter encoding")
		return exporter_root(base64.b64decode(obj["content"]).decode("utf-8-sig"))
	except (OSError, ValueError, KeyError, UnicodeError):
		return None

def plan():
	require(os.name == "nt" and os.environ.get("RUNNER_ARCH") == "X64", "Windows x64 cache only")
	ROOT.mkdir(parents=True, exist_ok=True)
	mode_path = pathlib.Path("job/windows-cache-mode")
	mode = mode_path.read_text(encoding="utf-8").strip() if mode_path.is_file() else "normal"
	require(mode in ("normal", "cold"), "invalid Windows cache mode")
	out("GITHUB_OUTPUT", enabled=str(mode == "normal").lower(), name=NAME, run_id="", restore_path=RESTORE, snapshot_path=ROOT / "snapshot")
	if mode == "cold":
		print("WINDOWS_COMPILER_CACHE disabled: declared cold-compile protocol")
		return
	try:
		current_branch = os.environ.get("GITHUB_REF_NAME", "")
		pin_path = pathlib.Path("job/windows-cache-source.json")
		pin = json.loads(pin_path.read_text(encoding="utf-8")) if pin_path.is_file() else None
		hwrt = pin is not None or current_branch.lower().startswith("ci-windows/hwrt-")
		root = exporter_root(pathlib.Path("job/windows.ps1").read_text(encoding="utf-8-sig")) if hwrt else None
		if hwrt:
			require(root is not None, "HWRT exporter must declare stable build root")
			print(f"WINDOWS_COMPILER_CACHE affinity root={root}")
		if pin is not None:
			require(set(pin) == {"run_id", "artifact_id", "queue_sha", "archive_digest", "root"} and pin["root"] == root, "invalid pinned cache source")
			print(f"WINDOWS_COMPILER_CACHE pinned geometry predecessor run={pin['run_id']}")
		items = api("/actions/artifacts?" + urllib.parse.urlencode({"name": NAME, "per_page": 100 if hwrt else 40}))["artifacts"]
		for artifact in sorted(items, key=lambda a: a["id"], reverse=True):
			if artifact["name"] != NAME or artifact["expired"] or artifact["size_in_bytes"] > MAX_BYTES + 32*1024*1024:
				continue
			producer = artifact.get("workflow_run") or {}
			rid = producer.get("id")
			if not rid or rid == RUN:
				continue
			if pin is not None and (rid != pin["run_id"] or artifact["id"] != pin["artifact_id"] or producer.get("head_sha") != pin["queue_sha"] or artifact.get("digest") != pin["archive_digest"]):
				continue
			if hwrt:
				# Rust keys include source/build paths. Never download an unrelated
				# owner's newest snapshot merely because its artifact is recent.
				if not str(producer.get("head_branch", "")).lower().startswith("ci-windows/hwrt-"):
					continue
				if not producer.get("head_sha") or producer_root(producer["head_sha"]) != root:
					continue
			run = api(f"/actions/runs/{rid}")
			if run["path"] != ".github/workflows/ci-windows-export.yml" or run["head_sha"] != producer.get("head_sha") or not run["head_branch"].startswith("ci-windows/"):
				continue
			jobs = api(f"/actions/runs/{rid}/attempts/{run['run_attempt']}/jobs?per_page=100")
			wins = [j for j in jobs["jobs"] if j["name"] == "windows_export" and j["status"] == "completed" and j["conclusion"] == "success"]
			if len(wins) != 1 or not any(s["name"] == "Publish compiled dependency snapshot" and s["conclusion"] == "success" for s in wins[0]["steps"]):
				continue
			(ROOT / "producer.json").write_text(json.dumps({"run_id": rid, "attempt": run["run_attempt"], "artifact_id": artifact["id"], "queue_sha": run["head_sha"]}), encoding="utf-8")
			out("GITHUB_OUTPUT", run_id=rid)
			print(f"WINDOWS_COMPILER_CACHE found prior snapshot run={rid} bytes={artifact['size_in_bytes']} root={root or 'legacy'}")
			return
	except (OSError, ValueError, KeyError) as err:
		print(f"::warning::Compiler-cache lookup unavailable; clean compile: {type(err).__name__}")
	print("WINDOWS_COMPILER_CACHE no compatible prior snapshot; clean compile")

def start():
	ROOT.mkdir(parents=True, exist_ok=True)
	restored = 0
	try:
		producer = json.loads((ROOT / "producer.json").read_text(encoding="utf-8"))
		m = json.loads((RESTORE / "cache-manifest.json").read_text(encoding="utf-8"))
		require(m["schema"] == 1 and m["name"] == NAME and all(m[k] == producer[k] for k in ("run_id", "attempt", "queue_sha")), "cache producer mismatch")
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
	env = dict(os.environ, SCCACHE_DIR=str(OBJECTS), SCCACHE_CACHE_SIZE="1G", CARGO_INCREMENTAL="0", RUSTC_WRAPPER=str(TOOL))
	# Cache keys remain compiler/flags/source/dependency based. Never restore raw Cargo target trees.
	subprocess.run([str(TOOL), "--version"], env=env, check=True)
	subprocess.run([str(TOOL), "--start-server"], env=env, check=True, timeout=60)
	subprocess.run([str(TOOL), "--zero-stats"], env=env, check=True)
	(ROOT / "started.json").write_text(json.dumps({"restored_files": restored, "start": time.time()}), encoding="utf-8")
	out("GITHUB_ENV", SCCACHE_DIR=OBJECTS, SCCACHE_CACHE_SIZE="1G", RUSTC_WRAPPER=TOOL, CARGO_INCREMENTAL="0", SCCACHE_IGNORE_SERVER_IO_ERROR="1")
	print(f"WINDOWS_COMPILER_CACHE ready restored_files={restored}")

def finish():
	out("GITHUB_OUTPUT", publish="false")
	if not (ROOT / "started.json").is_file():
		return
	env = dict(os.environ, SCCACHE_DIR=str(OBJECTS), SCCACHE_CACHE_SIZE="1G")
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
	if not files or (started["restored_files"] and misses == 0):
		return
	snapshot = ROOT / "snapshot"
	snapshot.mkdir()
	OBJECTS.rename(snapshot / "objects")
	m = {"schema": 1, "name": NAME, "run_id": RUN, "attempt": ATTEMPT, "queue_sha": os.environ["GITHUB_SHA"], "files": files}
	(snapshot / "cache-manifest.json").write_text(json.dumps(m, sort_keys=True), encoding="utf-8")
	out("GITHUB_OUTPUT", publish="true")

if __name__ == "__main__":
	{"plan": plan, "start": start, "finish": finish}[sys.argv[1]]()
