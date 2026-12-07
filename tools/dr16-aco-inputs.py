import json, os, pathlib, time, urllib.request, zipfile, io
repo = os.environ["GITHUB_REPOSITORY"]
token = os.environ["GH_TOKEN"]
out = pathlib.Path("offline-export")
inputs = pathlib.Path("dr16-inputs")
inputs.mkdir(exist_ok=True)
pins = {
    "range": (47734342325, "a0dc39efd3982ae625e49b99592793e91f663773", "dev2-a5-one-root", 27),
}
class ArtifactRedirect(urllib.request.HTTPRedirectHandler):
    def redirect_request(self, req, fp, code, msg, headers, newurl):
        redirected = super().redirect_request(req, fp, code, msg, headers, newurl)
        if redirected is not None and redirected.host != req.host:
            if redirected.type != "https":
                raise ValueError("non-HTTPS artifact redirect")
            redirected.remove_header("Authorization")
            redirected.remove_header("Accept")
        return redirected

opener = urllib.request.build_opener(ArtifactRedirect())
def request(path):
    req = urllib.request.Request(f"https://api.github.com/repos/{repo}/{path}")
    req.add_unredirected_header("Authorization", f"Bearer {token}")
    req.add_unredirected_header("Accept", "application/vnd.github+json")
    return opener.open(req, timeout=60).read()
def get(path):
    return json.loads(request(path))
manifest = {}
for name, (run_id, sha, artifact, count) in pins.items():
    try:
        # only accept the exact successfully qualified source revision
        deadline = time.monotonic() + 600
        while True:
            run = get(f"actions/runs/{run_id}")
            assert run["head_sha"] == sha, (name, run["head_sha"], sha)
            if run["status"] == "completed":
                break
            if time.monotonic() >= deadline:
                raise TimeoutError(name)
            time.sleep(10)
        assert run["conclusion"] == "success", (name, run["conclusion"])
        items = get(f"actions/runs/{run_id}/artifacts")["artifacts"]
        item = next(i for i in items if i["name"] == artifact and not i["expired"])
        d = inputs / name
        d.mkdir(exist_ok=True)
        assert item["id"] == 16024005837
        with zipfile.ZipFile(io.BytesIO(request(f"actions/artifacts/{item['id']}/zip"))) as archive:
            log = archive.read(next(n for n in archive.namelist() if pathlib.PurePosixPath(n).name == "abi.log")).decode()
            assert log.count("DR12_ABI_GPU_EXACT") == 27 and "DEV2_A5_SHARED_FALLBACK_EXACT" in log
            assert "test result: ok." in log
            (out / "abi-exact.log").write_text(log)
            for info in archive.infolist():
                f = pathlib.PurePosixPath(info.filename)
                if f.suffix not in (".dxil", ".words"):
                    continue
                target = d / f.name
                assert not target.exists(), f.name
                target.write_bytes(archive.read(info))
        assert len(list(d.glob("*.dxil"))) == count and len(list(d.glob("*.words"))) == count
        for width in (2,3,4):
            for offset in (0,12,16):
                assert (d/f"abi-wide{width}-{offset}-1.words").read_text() == (d/f"abi-wide{width}-{offset}-2.words").read_text(), "root word count changed"
        manifest[name] = {"run_id": run_id, "sha": sha, "artifact": item["id"], "status": "verified"}
    except Exception as e:
        manifest[name] = {"run_id": run_id, "sha": sha, "status": "unavailable", "reason": str(e)}
    print("DR16_INPUT", name, json.dumps(manifest[name]), flush=True)
(out / "dr16-inputs.json").write_text(json.dumps(manifest, indent=2))
assert all(v["status"] == "verified" for v in manifest.values()), "incomplete qualified exports"
