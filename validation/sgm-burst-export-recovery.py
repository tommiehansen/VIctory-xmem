#!/usr/bin/env python3
"""Recover the successful compiled export after a downstream diagnostic parser error."""
import hashlib
import json
import os
import pathlib
import subprocess
import urllib.request

RUN=48323050992
SHA="d65750377af47d82ea1ac6fb0fcbd33d9d4d0969"
ARTIFACT=16296482079
DIGEST="sha256:e82c6a9da401368ea0ef6ba8229a773172bdc79bb1078977ebc8fc82198c945c"
REPO="tommiehansen/VIctory-xmem"
def api(path):
    req=urllib.request.Request(f"https://api.github.com/repos/{REPO}/{path}",headers={
        "Authorization":f"Bearer {os.environ['GH_TOKEN']}",
        "Accept":"application/vnd.github+json","User-Agent":"sgm-parser-recovery"})
    with urllib.request.urlopen(req,timeout=30) as f:
        return json.load(f)
def digest(p):
    with p.open("rb") as f:
        return hashlib.file_digest(f,"sha256").hexdigest()
r=api(f"actions/runs/{RUN}")
assert r["head_sha"]==SHA and r["run_attempt"]==1 and r["status"]=="completed" and r["conclusion"]=="failure"
assert r["head_repository"]["full_name"]==REPO
jobs=api(f"actions/runs/{RUN}/attempts/1/jobs?per_page=100")["jobs"]
assert any(j["name"]=="windows_export" and j["conclusion"]=="success" and any(s["name"]=="Execute Windows export" and s["conclusion"]=="success" for s in j["steps"]) for j in jobs)
assert any(j["name"]=="screen" and j["conclusion"]=="failure" for j in jobs)
arts=[a for a in api(f"actions/runs/{RUN}/artifacts")["artifacts"] if a["name"]=="windows-input"]
assert len(arts)==1 and arts[0]["id"]==ARTIFACT and not arts[0]["expired"] and arts[0]["digest"]==DIGEST
root=pathlib.Path("windows-output")
raw=(root/"manifest.json").read_bytes()
m=json.loads(raw)
decl=subprocess.check_output(["git","cat-file","blob","HEAD:job/windows-build.json"])
assert m["queue_sha"]==SHA and m["run_id"]==str(RUN) and m["producer_attempt"]==1 and m["producer_repository"]==REPO
assert m["source_manifest_sha256"]==hashlib.sha256(decl).hexdigest()
payload=root/"payload"
files={p.relative_to(payload).as_posix():dict(size=p.stat().st_size,sha256=digest(p)) for p in payload.rglob("*") if p.is_file()}
assert files==m["files"]
d=json.loads(decl)
for mode in ("baseline","semantic"):
    x=dict(l.split("=",1) for l in (payload/f"{mode}-source.txt").read_text(encoding="utf-8-sig").splitlines())
    assert x["source"]==d["baseline" if mode=="baseline" else "candidate"] and x["sha256"]==digest(payload/f"{mode}.exe")
    print(f"EXACT_REUSED_BINARY {mode} {x['source']} {x['sha256']}")
for path,blob in d["inputs"].items():
    assert subprocess.check_output(["git","rev-parse","HEAD:"+path],text=True).strip()==blob
pathlib.Path("recovery-receipt.json").write_text(json.dumps({"original_run":RUN,"original_sha":SHA,"artifact_id":ARTIFACT,"archive_digest":DIGEST,"original_manifest_sha256":hashlib.sha256(raw).hexdigest(),"files":files},indent=2))
# No compilation, no changed binary, no waiver. Corrected screen still mandatory.
