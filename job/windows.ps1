$ErrorActionPreference = 'Stop'
$script = @'
set -euo pipefail
out="$(cygpath -u "$CI_ARTIFACT_DIR")"
mkdir -p "$out"
git init -q "$RUNNER_TEMP/recorded-srv-ownership"
cd "$RUNNER_TEMP/recorded-srv-ownership"
git fetch --depth=1 --no-tags https://github.com/tommiehansen/VIctory-xmem.git 587cd603c38489f14ae5ee654c8f0f8df5272e3e
git checkout --detach FETCH_HEAD
test "$(git rev-parse HEAD)" = "587cd603c38489f14ae5ee654c8f0f8df5272e3e"
git rev-parse HEAD > "$out/candidate.source.txt"
sha256sum crates/victory-gpu/src/{descriptor/host.rs,host.rs} > "$out/candidate.source.sha256"
rustc -Vv > "$out/toolchain.txt"
cargo test --locked --release -p victory-gpu --lib --no-run --message-format=json-render-diagnostics > "$out/build.json"
exe="$(python -c 'import json,sys; xs=[x["executable"] for l in open(sys.argv[1]) if (x:=json.loads(l)).get("reason")=="compiler-artifact" and x.get("executable") and x.get("profile",{}).get("test") and x.get("target",{}).get("name")=="victory_gpu"]; assert len(xs)==1,xs; print(xs[0])' "$out/build.json")"
cp "$exe" "$out/candidate.exe"
"$out/candidate.exe" --list | tr -d '\r' > "$out/test-list.txt"
name=descriptor::host::b10_recorded_texture_srv_lifetime
grep -Fx "$name: test" "$out/test-list.txt"
VICTORY_D3D12_WARP=1 "$out/candidate.exe" --exact "$name" --ignored --nocapture --test-threads=1 2>&1 | tee "$out/lease.warp.log"
grep -F 'B10_RECORDED_SRV_EXACT physical=false dispatches=18 datasets=2 replay=1 remirror=1 pending=1 recycle=1' "$out/lease.warp.log"
grep -F '1 passed; 0 failed' "$out/lease.warp.log"
'@
& 'C:/Program Files/Git/bin/bash.exe' -lc $script
if ($LASTEXITCODE -ne 0) { throw "Windows immutable descriptor lease proof failed: $LASTEXITCODE" }
