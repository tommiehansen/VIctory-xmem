#!/usr/bin/env python3
"""Manifest for public Windows validation artifacts. Only public source inputs."""
import hashlib
import json
import os
import pathlib
import re
import subprocess

root = pathlib.Path("windows-output")
def sha(path):
	with path.open("rb") as stream:
		return hashlib.file_digest(stream, "sha256").hexdigest()
files = {}
for path in sorted((root / "payload").rglob("*")):
	assert not path.is_symlink() and not getattr(path, "is_junction", lambda: False)()
	if path.is_dir():
		continue
	assert path.is_file()
	rel = path.relative_to(root / "payload").as_posix()
	assert all(re.fullmatch(r"[A-Za-z0-9_.-]+", part) and part not in (".", "..") for part in rel.split("/"))
	assert rel.casefold() not in {name.casefold() for name in files}
	files[rel] = {"size": path.stat().st_size, "sha256": sha(path)}
assert files
raw = subprocess.check_output(["git", "cat-file", "blob", "HEAD:job/windows-build.json"])
assert json.loads(raw) == json.loads(pathlib.Path("job/windows-build.json").read_text(encoding="utf-8"))
data = {"schema": 1, "queue_sha": os.environ["GITHUB_SHA"], "run_id": os.environ["GITHUB_RUN_ID"], "producer_attempt": int(os.environ["GITHUB_RUN_ATTEMPT"]), "source_manifest_sha256": hashlib.sha256(raw).hexdigest(), "files": files, "producer_repository": os.environ["GITHUB_REPOSITORY"]}
(root / "manifest.json").write_text(json.dumps(data, sort_keys=True, indent=2)+"\n", encoding="utf-8")
