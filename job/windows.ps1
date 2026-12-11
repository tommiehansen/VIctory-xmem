$ErrorActionPreference = 'Stop'
$PSNativeCommandUseErrorActionPreference = $true
$script = @'
set -euo pipefail
out="$(cygpath -u "$CI_ARTIFACT_DIR")"
mkdir -p "$out"
export CARGO_TARGET_DIR="$(cygpath -u "${CARGO_TARGET_DIR:-$RUNNER_TEMP/sgm-snapshot-target}")"
pin=b0c01089aff48d25c1856be9200449cc4dd20c1d
dir="$(cygpath -u "$RUNNER_TEMP")/sgm-lossless-compression-source"
git init -q "$dir"
git -C "$dir" config core.autocrlf false
git -C "$dir" fetch --no-tags --depth=1 https://github.com/tommiehansen/VIctory-xmem.git "$pin"
git -C "$dir" checkout --detach FETCH_HEAD
test "$(git -C "$dir" rev-parse HEAD)" = "$pin"
test "$(git -C "$dir" hash-object crates/victory-gpu/src/compression.rs)" = 36f4d07bbbb64a9dbbc702301ac7de33a6339c75
test "$(git -C "$dir" hash-object crates/victory-gpu/src/lib.rs)" = ad4e37ea63b39fc88cff89599a096ab4712ca56a
test "$(git -C "$dir" hash-object crates/victory-gpu/src/shadow.rs)" = a14b99953d1f9d5087950217a38db9db8c251ab9
test "$(git -C "$dir" hash-object crates/victory-gpu/src/waits.rs)" = cc79089328cb72a5dde5665fdc4fd67be9a488d7
test "$(git -C "$dir" hash-object crates/victory-gpu/src/indirect/batch.rs)" = 3ff49f38db521a8502dad086f5dfb857469989fb
test "$(git -C "$dir" hash-object crates/victory-gpu/src/hwrt.rs)" = 3ad043afc8edcb41939c703646d52ffdc642605f
(cd "$dir"; git rev-parse HEAD | tr -d '\r' > "$out/source.txt"; sha256sum crates/victory-gpu/src/compression.rs crates/victory-gpu/src/lib.rs crates/victory-gpu/src/shadow.rs crates/victory-gpu/src/waits.rs crates/victory-gpu/src/indirect/batch.rs crates/victory-gpu/src/hwrt.rs > "$out/source.sha256"; rustc -Vv > "$out/toolchain.txt")

# 1. Exact upstream debug MSVC unit test suite for victory-gpu
(cd "$dir"; cargo test --locked -p victory-gpu --lib -- --test-threads=1 2>&1 | tee "$out/full-victory-gpu-debug.log")

# 2. Release diagnostics binary + targeted WARP tests for Bazzite qualification
status=0
(cd "$dir"; cargo test --locked --release -p victory-gpu --features diagnostics --lib --no-run --message-format=json > "$out/build.json") || status=$?
python -c 'import json,sys; [print(x.get("message",{}).get("rendered") or "") for l in open(sys.argv[1],encoding="utf-8") if (x:=json.loads(l)).get("reason")=="compiler-message"]' "$out/build.json"
test "$status" -eq 0
exe="$(python -c 'import json,sys; xs=[x["executable"] for l in open(sys.argv[1]) if (x:=json.loads(l)).get("reason")=="compiler-artifact" and x.get("executable") and x.get("profile",{}).get("test") and x.get("target",{}).get("name")=="victory_gpu"]; assert len(xs)==1,xs; print(xs[0])' "$out/build.json")"
cp "$exe" "$out/gpu-tests.exe"
"$out/gpu-tests.exe" --list > "$out/tests.txt"
export VICTORY_D3D12_WARP=1
for name in \
  compression::tests::for8_and_for16_roundtrip_bit_exact_including_u32_edges \
  compression::tests::early_out_rejects_random_and_bc_packed_without_double_compression \
  compression::tests::dirty_write_invalidates_generation_and_forces_raw_fallback \
  compression::tests::incremental_directory_retains_offsets_and_handles_fragmentation_fallback \
  compression::tests::census_quantifies_spans_bytes_reuse_and_invalidations \
  compression::tests::gpu_for8_and_for16_specialized_shaders_match_raw_bit_for_bit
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
