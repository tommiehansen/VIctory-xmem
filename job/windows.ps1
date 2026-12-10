$ErrorActionPreference = 'Stop'
$script = @'
set -euo pipefail
out="$(cygpath -u "$CI_ARTIFACT_DIR")"
mkdir -p "$out"
export VICTORY_WARP=1 VICTORY_D3D12_WARP=1
export CARGO_TARGET_DIR="$(cygpath -u "${CARGO_TARGET_DIR:-$RUNNER_TEMP/transfer-waw-target}")"
pin=319a70cb72565383f9e9e7381095c0cb01665280
dir="$(cygpath -u "$RUNNER_TEMP")/transfer-waw"
git init -q "$dir"
git -C "$dir" config core.autocrlf false
git -C "$dir" fetch --no-tags --depth=1 https://github.com/tommiehansen/VIctory-xmem.git "$pin"
git -C "$dir" checkout --detach FETCH_HEAD
test "$(git -C "$dir" rev-parse HEAD)" = "$pin"
test "$(git -C "$dir" hash-object crates/victory-gpu/src/host.rs)" = 8260b1be3ceff413fefd3712d212484335dd5a59
test "$(git -C "$dir" hash-object patches/vkd3d.patch)" = 4a3b04472cc9f11ea328421cfa2252450870d05d
(cd "$dir"; git rev-parse HEAD | tr -d '\r' > "$out/diagnostic.source"; sha256sum crates/victory-gpu/src/host.rs patches/vkd3d.patch > "$out/source.sha256")
status=0
(cd "$dir"; cargo test --locked --release -p victory-gpu --features diagnostics --lib --no-run --message-format=json > "$out/diagnostic.build.json") || status=$?
python -c 'import json,sys; [print(x.get("message",{}).get("rendered") or "") for l in open(sys.argv[1],encoding="utf-8") if (x:=json.loads(l)).get("reason")=="compiler-message"]' "$out/diagnostic.build.json"
test "$status" -eq 0
exe="$(python -c 'import json,sys; xs=[x["executable"] for l in open(sys.argv[1]) if (x:=json.loads(l)).get("reason")=="compiler-artifact" and x.get("executable") and x.get("profile",{}).get("test") and x.get("target",{}).get("name")=="victory_gpu"]; assert len(xs)==1,xs; print(xs[0])' "$out/diagnostic.build.json")"
cp "$exe" "$out/diagnostic.exe"
"$out/diagnostic.exe" transfer_waw_distinct_buffer_timing --ignored --nocapture --test-threads=1 | tee "$out/diagnostic.warp.log"
grep -q 'TRANSFER_WAW_EXACT 66060288' "$out/diagnostic.warp.log"
grep -q 'test result: ok. 1 passed; 0 failed' "$out/diagnostic.warp.log"
"$out/diagnostic.exe" --exact host::tests::transfer_mixed_renderable_raw_war_timing --ignored --nocapture --test-threads=1 | tee "$out/mixed.warp.log"
grep -q 'MIXED_WAW_EXACT 1142784' "$out/mixed.warp.log"
grep -q 'test result: ok. 1 passed; 0 failed' "$out/mixed.warp.log"
"$out/diagnostic.exe" --exact host::tests::transfer_texture_overlap_deferred_war_timing --ignored --nocapture --test-threads=1 | tee "$out/texture-war.warp.log"
grep -q 'TEXTURE_WAR_EXACT 1142784' "$out/texture-war.warp.log"
grep -q 'test result: ok. 1 passed; 0 failed' "$out/texture-war.warp.log"
test "$(grep -c '^GPU_S_TIMING shape=distinct ' "$out/diagnostic.warp.log")" = 108
test "$(grep -c '^GPU_S_TIMING shape=mixed ' "$out/mixed.warp.log")" = 54
test "$(grep -c '^GPU_S_TIMING shape=texture-war ' "$out/texture-war.warp.log")" = 54
rustc -Vv > "$out/toolchain.txt"
'@
& 'C:/Program Files/Git/bin/bash.exe' -lc $script
if ($LASTEXITCODE -ne 0) { throw "Windows export failed: $LASTEXITCODE" }
