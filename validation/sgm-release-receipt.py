#!/usr/bin/env python3
"""Read only a successful exact-source producer. No rebuild or gate waiver."""
import hashlib
import json
import os
import pathlib
import subprocess
import sys
import urllib.request

RUN=48328729152
SHA="ba0af9d21ede0ebb363c89fc2cac72114b453fd2"
REPO="tommiehansen/VIctory-xmem"
def digest(path):
    with path.open("rb") as stream:
        return hashlib.file_digest(stream, "sha256").hexdigest()
def api(path):
    request=urllib.request.Request(f"https://api.github.com/repos/{REPO}/{path}",headers={
        "Authorization":f"Bearer {os.environ['GH_TOKEN']}",
        "Accept":"application/vnd.github+json","User-Agent":"sgm-exact-release-receipt"})
    with urllib.request.urlopen(request,timeout=30) as r:
        return json.load(r)
def verify_receipt():
    r=api(f"actions/runs/{RUN}")
    assert r["head_sha"]==SHA and r["status"]=="completed" and r["conclusion"]=="success"
    assert r["run_attempt"]==1 and r["head_repository"]["full_name"]==REPO
    j=api(f"actions/runs/{RUN}/attempts/1/jobs?per_page=100")["jobs"]
    assert any(x["name"]=="windows_export" and x["conclusion"]=="success" and any(s["name"]=="Execute Windows export" and s["conclusion"]=="success" for s in x["steps"]) for x in j)
    assert any(x["name"]=="screen" and x["conclusion"]=="success" for x in j)
    arts=[a for a in api(f"actions/runs/{RUN}/artifacts")["artifacts"] if a["name"]=="windows-input"]
    assert len(arts)==1 and not arts[0]["expired"] and arts[0]["digest"].startswith("sha256:")
    receipt=dict(run=RUN,sha=SHA,attempt=1,artifact=arts[0]["id"],archive_digest=arts[0]["digest"])
    pathlib.Path("producer-receipt.json").write_text(json.dumps(receipt,indent=2))
    print(receipt)
def verify_payload():
    root=pathlib.Path("windows-output")
    receipt=json.loads(pathlib.Path("producer-receipt.json").read_text())
    assert receipt["run"]==RUN and receipt["sha"]==SHA
    raw=(root/"manifest.json").read_bytes()
    m=json.loads(raw)
    assert m["queue_sha"]==SHA and m["run_id"]==str(RUN) and m["producer_attempt"]==1 and m["producer_repository"]==REPO
    manifest=pathlib.Path("job/windows-build.json")
    assert m["source_manifest_sha256"]==digest(manifest)
    payload=root/"payload"
    files={p.relative_to(payload).as_posix():dict(size=p.stat().st_size,sha256=digest(p)) for p in payload.rglob("*") if p.is_file()}
    assert m["files"]==files
    decl=json.loads(manifest.read_text())
    for arm in ("baseline","semantic"):
        x=dict(l.split("=",1) for l in (payload/f"{arm}-source.txt").read_text(encoding="utf-8-sig").splitlines())
        assert x["source"]==decl["baseline" if arm=="baseline" else "candidate"] and x["sha256"]==digest(payload/f"{arm}.exe")
    (root/"original-manifest.json").write_bytes(raw)
if __name__=="__main__":
    verify_payload() if len(sys.argv)>1 and sys.argv[1]=="verify-payload" else verify_receipt()
