import json, os, pathlib, time, urllib.request, zipfile, io
repo = os.environ["GITHUB_REPOSITORY"]
token = os.environ["GH_TOKEN"]
out = pathlib.Path("offline-export")
inputs = pathlib.Path("dr16-inputs")
inputs.mkdir(exist_ok=True)
pins = {
    "prune": (47720959615, "1f714c6bc22cbed5177f8e6bcaf514e4c57b7e2f", "mesh-pruning-dxil", 3),
    "phi": (47720963014, "fed40248b9e1262cbe37c8b7e6c5be0fd3a26adb", "fixed-phi-oracle", 2),
    "range": (47720967488, "16fed6ae5bf2d57052c733ffd124cf8b05905184", "native-range-dxil", 27),
    "allocation": (47721166923, "04d59e9b88023c8b2804362058d7b3ec289941be", "mesh-allocation-dxil", 5),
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
        with zipfile.ZipFile(io.BytesIO(request(f"actions/artifacts/{item['id']}/zip"))) as archive:
            for info in archive.infolist():
                f = pathlib.PurePosixPath(info.filename)
                if f.suffix not in (".dxil", ".words"):
                    continue
                target = d / f.name
                assert not target.exists(), f.name
                target.write_bytes(archive.read(info))
        assert len(list(d.glob("*.dxil"))) == count, (name, count)
        manifest[name] = {"run_id": run_id, "sha": sha, "artifact": item["id"], "status": "verified"}
    except Exception as e:
        manifest[name] = {"run_id": run_id, "sha": sha, "status": "unavailable", "reason": str(e)}
    print("DR16_INPUT", name, json.dumps(manifest[name]), flush=True)
(out / "dr16-inputs.json").write_text(json.dumps(manifest, indent=2))
assert all(v["status"] == "verified" for v in manifest.values()), "incomplete qualified exports"
