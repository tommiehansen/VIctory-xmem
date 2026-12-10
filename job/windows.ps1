$ErrorActionPreference = 'Stop'
$script = @'
set -euo pipefail
out="$(cygpath -u "$CI_ARTIFACT_DIR")"
mkdir -p "$out"
export VICTORY_WARP=1 VICTORY_D3D12_WARP=1
pin=b4449eb27f130e2087682d71565d0b65dad89374
dir="$(cygpath -u "$RUNNER_TEMP")/transfer-first-waw"
git init -q "$dir"
git -C "$dir" config core.autocrlf false
git -C "$dir" fetch --no-tags --depth=1 https://github.com/tommiehansen/VIctory-xmem.git "$pin"
git -C "$dir" checkout --detach FETCH_HEAD
test "$(git -C "$dir" rev-parse HEAD)" = "$pin"
test "$(git -C "$dir" hash-object crates/victory-gpu/src/host.rs)" = b2acd7a7eff38763308b810cab6e62e95e8d258e
test "$(git -C "$dir" hash-object patches/vkd3d.patch)" = 55dabd3b27f7d476a128cb4bb44b6b576a60d4c8
test "$(git -C "$dir" hash-object patches/vkd3d.dxil-spirv.patch)" = a7c9753167af577a984585e9850362fb28fbc2db
(cd "$dir"; git rev-parse HEAD | tr -d '\r' > "$out/diagnostic.source"; sha256sum crates/victory-gpu/src/host.rs patches/vkd3d.patch patches/vkd3d.dxil-spirv.patch > "$out/source.sha256")
status=0
(cd "$dir"; cargo test --locked --release -p victory-gpu --features diagnostics --lib --no-run --message-format=json > "$out/diagnostic.build.json") || status=$?
python -c 'import json,sys; [print(x.get("message",{}).get("rendered") or "") for l in open(sys.argv[1],encoding="utf-8") if (x:=json.loads(l)).get("reason")=="compiler-message"]' "$out/diagnostic.build.json"
test "$status" -eq 0
exe="$(python -c 'import json,sys; xs=[x["executable"] for l in open(sys.argv[1]) if (x:=json.loads(l)).get("reason")=="compiler-artifact" and x.get("executable") and x.get("profile",{}).get("test") and x.get("target",{}).get("name")=="victory_gpu"]; assert len(xs)==1,xs; print(xs[0])' "$out/diagnostic.build.json")"
cp "$exe" "$out/diagnostic.exe"
"$out/diagnostic.exe" --exact host::tests::transfer_multibuffer_waw_timed_readback --ignored --nocapture --test-threads=1 | tee "$out/diagnostic.warp.log"
grep -Fq 'WAW_TIMED_EXACT samples=96 exact_bytes=25165824 rounds=32 allocation_bytes=67108864' "$out/diagnostic.warp.log"
[[ $(grep -c 'WAW_TIMED_SAMPLE seed=' "$out/diagnostic.warp.log") -eq 96 ]]
grep -q 'test result: ok. 1 passed; 0 failed' "$out/diagnostic.warp.log"
rustc -Vv > "$out/toolchain.txt"
'@
& 'C:/Program Files/Git/bin/bash.exe' -lc $script
if ($LASTEXITCODE -ne 0) { throw "Windows export failed: $LASTEXITCODE" }
