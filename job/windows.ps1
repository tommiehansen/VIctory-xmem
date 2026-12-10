$ErrorActionPreference = 'Stop'
$script = @'
set -euo pipefail
out="$(cygpath -u "$CI_ARTIFACT_DIR")"
mkdir -p "$out"
export VICTORY_WARP=1 VICTORY_D3D12_WARP=1
export CARGO_TARGET_DIR="$(cygpath -u "${CARGO_TARGET_DIR:-$RUNNER_TEMP/transfer-waw-target}")"
pin=f0fd2ad2c6835497d83c93f281385978aa67b319
dir="$(cygpath -u "$RUNNER_TEMP")/transfer-waw"
git init -q "$dir"
git -C "$dir" config core.autocrlf false
git -C "$dir" fetch --no-tags --depth=1 https://github.com/tommiehansen/VIctory-xmem.git "$pin"
git -C "$dir" checkout --detach FETCH_HEAD
test "$(git -C "$dir" rev-parse HEAD)" = "$pin"
test "$(git -C "$dir" hash-object crates/victory-gpu/src/host/place.rs)" = 008098e89f6a11c703670ce8956bc26a7a58036a
test "$(git -C "$dir" hash-object patches/vkd3d.patch)" = 55dabd3b27f7d476a128cb4bb44b6b576a60d4c8
(cd "$dir"; git rev-parse HEAD | tr -d '\r' > "$out/diagnostic.source"; sha256sum crates/victory-gpu/src/host/place.rs patches/vkd3d.patch > "$out/source.sha256")
status=0
(cd "$dir"; cargo test --locked --release -p victory-gpu --features diagnostics --lib --no-run --message-format=json > "$out/diagnostic.build.json") || status=$?
python -c 'import json,sys; [print(x.get("message",{}).get("rendered") or "") for l in open(sys.argv[1],encoding="utf-8") if (x:=json.loads(l)).get("reason")=="compiler-message"]' "$out/diagnostic.build.json"
test "$status" -eq 0
exe="$(python -c 'import json,sys; xs=[x["executable"] for l in open(sys.argv[1]) if (x:=json.loads(l)).get("reason")=="compiler-artifact" and x.get("executable") and x.get("profile",{}).get("test") and x.get("target",{}).get("name")=="victory_gpu"]; assert len(xs)==1,xs; print(xs[0])' "$out/diagnostic.build.json")"
cp "$exe" "$out/diagnostic.exe"
"$out/diagnostic.exe" --exact host::place::tests::large_copy_scratch_census --ignored --nocapture --test-threads=1 | tee "$out/diagnostic.warp.log"
grep -q 'GPU_S_SCRATCH_EXACT 805306496' "$out/diagnostic.warp.log"
grep -q 'test result: ok. 1 passed; 0 failed' "$out/diagnostic.warp.log"
test "$(grep -c 'GPU_S_SCRATCH seed=' "$out/diagnostic.warp.log")" = 640
test "$(grep -c 'GPU_S_SCRATCH_BLOCK seed=' "$out/diagnostic.warp.log")" = 80
rustc -Vv > "$out/toolchain.txt"
'@
& 'C:/Program Files/Git/bin/bash.exe' -lc $script
if ($LASTEXITCODE -ne 0) { throw "Windows export failed: $LASTEXITCODE" }
