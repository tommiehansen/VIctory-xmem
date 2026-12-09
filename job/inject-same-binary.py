#!/usr/bin/env python3
# test-only source injection; run the pinned timestamp adapter first
import json
import pathlib
import subprocess
import sys

root = pathlib.Path(sys.argv[1]).resolve()
draft = json.loads(pathlib.Path(sys.argv[2]).read_text(encoding="utf-8"))
timestamps = pathlib.Path(sys.argv[3]).resolve()
def blob(path):
	return subprocess.check_output(["git", "-C", str(root), "hash-object", str(path.resolve())], text=True).strip()
assert subprocess.check_output(["git", "-C", str(root), "rev-parse", "HEAD"], text=True).strip() == draft["candidate"]
host = root / "crates/victory-gpu/src/host.rs"
resource = root / "crates/victory-gpu/src/resource.rs"
assert blob(host) == draft["source_blob"]
assert blob(resource) == draft["producer_preflight"]["resource_blob"]
assert blob(timestamps) == draft["producer_preflight"]["timestamp_adapter_blob"]
subprocess.run([sys.executable, str(timestamps), str(root)], check=True)
h = host.read_text(encoding="utf-8")
r = resource.read_text(encoding="utf-8")
patch = draft["host_replacement"]
anchor = draft["producer_preflight"]["fixture_anchor"]
assert h.count(patch["exact_original"]) == 1
assert r.count(anchor) == 1
assert "fn dev838_same_binary_array_clear()" not in r
host.write_text(h.replace(patch["exact_original"], patch["replacement"], 1), encoding="utf-8")
resource.write_text(r.replace(anchor, draft["additional_fixture"] + anchor, 1), encoding="utf-8")
