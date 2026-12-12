$ErrorActionPreference = 'Stop'
$PSNativeCommandUseErrorActionPreference = $true
$script = @'
set -euo pipefail
out="$(cygpath -u "$CI_ARTIFACT_DIR")"
mkdir -p "$out"
export CARGO_TARGET_DIR="$(cygpath -u "${CARGO_TARGET_DIR:-$RUNNER_TEMP/sgm-snapshot-target}")"
pin=c47316b5a63097c78dfa2a7841691941f5759600
dir="$(cygpath -u "$RUNNER_TEMP")/sgm-lossless-compression-source"
git init -q "$dir"
git -C "$dir" config core.autocrlf false
git -C "$dir" fetch --no-tags --depth=1 https://github.com/tommiehansen/VIctory-xmem.git "$pin"
git -C "$dir" checkout --detach FETCH_HEAD
test "$(git -C "$dir" rev-parse HEAD)" = "$pin"
test "$(git -C "$dir" hash-object crates/victory-gpu/src/compression.rs)" = 6e1e061f9e9246e0fe42f52061fd645b504e7ed4
test "$(git -C "$dir" hash-object crates/victory-gpu/src/host/send.rs)" = 81084d15d86cdfcd0b667fc15e41859806de78ea
test "$(git -C "$dir" hash-object crates/victory-gpu/src/host.rs)" = a2ae03182374af71c6ab6d03befb6bd0f65037fb
test "$(git -C "$dir" hash-object crates/victory-gpu/src/shadow.rs)" = 81bdfc64cb8645e38f69ea29d416b1366f27b258
test "$(git -C "$dir" hash-object crates/victory-gpu/src/lib.rs)" = ad4e37ea63b39fc88cff89599a096ab4712ca56a
test "$(git -C "$dir" hash-object crates/victory-gpu/src/waits.rs)" = cc79089328cb72a5dde5665fdc4fd67be9a488d7
test "$(git -C "$dir" hash-object crates/victory-gpu/src/indirect/batch.rs)" = 3ff49f38db521a8502dad086f5dfb857469989fb
test "$(git -C "$dir" hash-object crates/victory-gpu/src/hwrt.rs)" = 3ad043afc8edcb41939c703646d52ffdc642605f
(cd "$dir"; git rev-parse HEAD | tr -d '\r' > "$out/source.txt"; sha256sum crates/victory-gpu/src/compression.rs crates/victory-gpu/src/host/send.rs crates/victory-gpu/src/host.rs crates/victory-gpu/src/shadow.rs crates/victory-gpu/src/lib.rs crates/victory-gpu/src/waits.rs crates/victory-gpu/src/indirect/batch.rs crates/victory-gpu/src/hwrt.rs > "$out/source.sha256"; rustc -Vv > "$out/toolchain.txt")

# Diagnose the previously failing production path before the full suite.
(cd "$dir"; cargo test --locked -p victory-gpu --lib compression::tests::production_send_path_for8_for16_mixed_tail_and_pairs_bit_exact -- --exact --nocapture --test-threads=1 2>&1 | tee "$out/production-debug.log")

# 1. Exact upstream debug MSVC unit test suite for victory-gpu
(cd "$dir"; cargo test --locked -p victory-gpu --lib -- --test-threads=1 2>&1 | tee "$out/full-victory-gpu-debug.log")

# 2. Diag profile compile-time pilot, same targeted WARP correctness tests; no release performance claim
status=0
(cd "$dir"; cargo test --locked --profile diag -p victory-gpu --features diagnostics --lib --no-run --message-format=json > "$out/build.json") || status=$?
python -c 'import json,sys; [print(x.get("message",{}).get("rendered") or "") for l in open(sys.argv[1],encoding="utf-8") if (x:=json.loads(l)).get("reason")=="compiler-message"]' "$out/build.json"
test "$status" -eq 0
exe="$(python -c 'import json,sys; xs=[x["executable"] for l in open(sys.argv[1]) if (x:=json.loads(l)).get("reason")=="compiler-artifact" and x.get("executable") and x.get("profile",{}).get("test") and x.get("target",{}).get("name")=="victory_gpu"]; assert len(xs)==1,xs; print(xs[0])' "$out/build.json")"
cp "$exe" "$out/gpu-tests.exe"
"$out/gpu-tests.exe" --list > "$out/tests.txt"
export VICTORY_D3D12_WARP=1
for name in \
  compression::tests::analyze_and_pack_for8_for16_roundtrip_including_u32_edges \
  compression::tests::early_out_rejects_random_small_and_unaligned_lengths \
  compression::tests::dispatch_chunking_handles_more_than_65535_blocks \
  compression::tests::production_send_path_for8_for16_mixed_tail_and_pairs_bit_exact
do
    grep -Fx "$name: test" "$out/tests.txt"
    "$out/gpu-tests.exe" --exact "$name" --nocapture --test-threads=1 2>&1 | tee "$out/${name##*::}.log"
    grep -F '1 passed; 0 failed' "$out/${name##*::}.log"
done
grep -Fx 'compression::tests::semantic_gpu_memory_lossless_compression_physical_ab_exact: test' "$out/tests.txt"
sha256sum "$out/gpu-tests.exe" | awk '{print $1}' > "$out/exe.sha256"
'@
& 'C:/Program Files/Git/bin/bash.exe' -lc $script
if ($LASTEXITCODE -ne 0) { throw "Windows export failed: $LASTEXITCODE" }
