$ErrorActionPreference = 'Stop'
$script = @'
set -euo pipefail
out="$(cygpath -u "$CI_ARTIFACT_DIR")"
mkdir -p "$out"
git init -q "$RUNNER_TEMP/current-tsharp-probe"
cd "$RUNNER_TEMP/current-tsharp-probe"
git fetch --depth=1 --no-tags https://github.com/tommiehansen/VIctory-xmem.git 2cffba529e1425d9615f8c86ea6dbc8f923f49d0
git checkout --detach FETCH_HEAD
test "$(git rev-parse HEAD)" = "2cffba529e1425d9615f8c86ea6dbc8f923f49d0"
git rev-parse HEAD > "$out/candidate.source.txt"
sha256sum crates/victory-gpu/src/{descriptor/host.rs,records.rs,draw.rs} crates/victory-shader/src/emit/{lower.rs,shader.rs} > "$out/candidate.source.sha256"
rustc -Vv > "$out/toolchain.txt"
cargo test --locked --release -p victory-gpu --lib --no-run --message-format=json-render-diagnostics > "$out/build.json"
exe="$(python -c 'import json,sys; xs=[x["executable"] for l in open(sys.argv[1]) if (x:=json.loads(l)).get("reason")=="compiler-artifact" and x.get("executable") and x.get("profile",{}).get("test") and x.get("target",{}).get("name")=="victory_gpu"]; assert len(xs)==1,xs; print(xs[0])' "$out/build.json")"
cp "$exe" "$out/candidate.exe"
"$out/candidate.exe" --list | tr -d '\r' > "$out/test-list.txt"
name=descriptor::host::tests::b10_current_tsharp_activation
grep -Fx "$name: test" "$out/test-list.txt"
VICTORY_D3D12_WARP=1 "$out/candidate.exe" --exact "$name" --ignored --nocapture --test-threads=1 2>&1 | tee "$out/lease.warp.log"
grep -E 'DEV2_CURRENT_TSHARP physical=false vsharp=(true|false) tsharp=(true|false) exact=1' "$out/lease.warp.log"
grep -F '1 passed; 0 failed' "$out/lease.warp.log"
'@
& 'C:/Program Files/Git/bin/bash.exe' -lc $script
if ($LASTEXITCODE -ne 0) { throw "Windows immutable descriptor lease proof failed: $LASTEXITCODE" }
