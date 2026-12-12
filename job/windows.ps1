$ErrorActionPreference = 'Stop'
$PSNativeCommandUseErrorActionPreference = $true
$script = @'
set -euo pipefail
out="$(cygpath -u "$CI_ARTIFACT_DIR")"
mkdir -p "$out"
export CARGO_TARGET_DIR="$(cygpath -u "${CARGO_TARGET_DIR:-$RUNNER_TEMP/ci-shared-target}")"
pin=0eb84f516a47d732dcb919086327c01adae3c4cc
dir="$(cygpath -u "$RUNNER_TEMP")/sgm-lossless-compression-source"
git init -q "$dir"
git -C "$dir" config core.autocrlf false
git -C "$dir" fetch --no-tags --depth=1 https://github.com/tommiehansen/VIctory-xmem.git "$pin"
git -C "$dir" checkout --detach FETCH_HEAD
test "$(git -C "$dir" rev-parse HEAD)" = "$pin"
test "$(git -C "$dir" hash-object crates/victory-gpu/src/compression.rs)" = 16db23e2d5730f866fba964e89adb88ccb722c18
test "$(git -C "$dir" hash-object crates/victory-gpu/src/host/send.rs)" = 4064d9128cd74444e958c1c86f531f95d14b6a00
(cd "$dir"; git rev-parse HEAD | tr -d '\r' > "$out/source.txt"; sha256sum crates/victory-gpu/src/compression.rs crates/victory-gpu/src/host/send.rs > "$out/source.sha256"; rustc -Vv > "$out/toolchain.txt")

# Fast release-only compile (reusing shared target cache) + all compression WARP/unit tests + send::tests
status=0
(cd "$dir"; cargo test --locked --release -p victory-gpu --features diagnostics --lib --no-run --message-format=json > "$out/build.json") || status=$?
python -c 'import json,sys; [print(x.get("message",{}).get("rendered") or "") for l in open(sys.argv[1],encoding="utf-8") if (x:=json.loads(l)).get("reason")=="compiler-message"]' "$out/build.json"
test "$status" -eq 0
exe="$(python -c 'import json,sys; xs=[x["executable"] for l in open(sys.argv[1]) if (x:=json.loads(l)).get("reason")=="compiler-artifact" and x.get("executable") and x.get("profile",{}).get("test") and x.get("target",{}).get("name")=="victory_gpu"]; assert len(xs)==1,xs; print(xs[0])' "$out/build.json")"
cp "$exe" "$out/gpu-tests.exe"
"$out/gpu-tests.exe" --list > "$out/tests.txt"
export VICTORY_D3D12_WARP=1
"$out/gpu-tests.exe" compression::tests:: --nocapture --test-threads=1 2>&1 | tee "$out/compression-tests.log"
grep -F '0 failed' "$out/compression-tests.log"
grep -Fx 'compression::tests::semantic_gpu_memory_lossless_compression_physical_ab_exact: test' "$out/tests.txt"
sha256sum "$out/gpu-tests.exe" | awk '{print $1}' > "$out/exe.sha256"
'@
& 'C:/Program Files/Git/bin/bash.exe' -lc $script
if ($LASTEXITCODE -ne 0) { throw "Windows export failed: $LASTEXITCODE" }
