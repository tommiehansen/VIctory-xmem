$ErrorActionPreference = 'Stop'
$script = @'
set -euo pipefail
out="$(cygpath -u "$CI_ARTIFACT_DIR")"
mkdir -p "$out"
git init -q "$RUNNER_TEMP/immutable-descriptor-proof"
cd "$RUNNER_TEMP/immutable-descriptor-proof"
git fetch --depth=1 --no-tags https://github.com/tommiehansen/VIctory-xmem.git dfe12453c1a9f203d001e857831d7a818e334b55
git checkout --detach FETCH_HEAD
test "$(git rev-parse HEAD)" = "dfe12453c1a9f203d001e857831d7a818e334b55"
git rev-parse HEAD > "$out/candidate.source.txt"
sha256sum crates/victory-gpu/src/descriptor/host.rs > "$out/candidate.source.sha256"
rustc -Vv > "$out/toolchain.txt"
cargo test --locked --release -p victory-gpu --lib --no-run --message-format=json > "$out/build.json"
exe="$(python -c 'import json,sys; xs=[x["executable"] for l in open(sys.argv[1]) if (x:=json.loads(l)).get("reason")=="compiler-artifact" and x.get("executable") and x.get("profile",{}).get("test") and x.get("target",{}).get("name")=="victory_gpu"]; assert len(xs)==1,xs; print(xs[0])' "$out/build.json")"
cp "$exe" "$out/candidate.exe"
"$out/candidate.exe" --list | tr -d '\r' > "$out/test-list.txt"
name=descriptor::host::b10_immutable_descriptor_recording_lease
grep -Fx "$name: test" "$out/test-list.txt"
VICTORY_D3D12_WARP=1 "$out/candidate.exe" --exact "$name" --ignored --nocapture --test-threads=1 2>&1 | tee "$out/lease.warp.log"
grep -F 'B10_IMMUTABLE_LEASE_EXACT physical=false dispatches=18 datasets=2 replay=1 remirror=1 pending=1 recycle=1' "$out/lease.warp.log"
grep -F '1 passed; 0 failed' "$out/lease.warp.log"
'@
& 'C:/Program Files/Git/bin/bash.exe' -lc $script
if ($LASTEXITCODE -ne 0) { throw "Windows immutable descriptor lease proof failed: $LASTEXITCODE" }
