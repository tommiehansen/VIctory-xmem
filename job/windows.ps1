$ErrorActionPreference = 'Stop'
$PSNativeCommandUseErrorActionPreference = $true
$script = @'
set -euo pipefail
out="$(cygpath -u "$CI_ARTIFACT_DIR")"
mkdir -p "$out"
export CARGO_TARGET_DIR="$(cygpath -u "${CARGO_TARGET_DIR:-$RUNNER_TEMP/sgm-snapshot-target}")"
pin=b7f1e6c98ea3e15078cf0acae8a11d16c231fdde
dir="$(cygpath -u "$RUNNER_TEMP")/sgm-memory-reuse-full-source"
git init -q "$dir"
git -C "$dir" config core.autocrlf false
git -C "$dir" fetch --no-tags --depth=1 https://github.com/tommiehansen/VIctory-xmem.git "$pin"
git -C "$dir" checkout --detach FETCH_HEAD
test "$(git -C "$dir" rev-parse HEAD)" = "$pin"
test "$(git -C "$dir" hash-object crates/victory-gpu/src/host.rs)" = b3de01fc793d4c6b6a320f443d45c425adab12ac
test "$(git -C "$dir" hash-object crates/victory-gpu/src/host/upload_pool.rs)" = 10d947c629d03bfc4b8764ac22f49a0f956de7de
test "$(git -C "$dir" hash-object crates/victory-gpu/src/waits.rs)" = cc79089328cb72a5dde5665fdc4fd67be9a488d7
test "$(git -C "$dir" hash-object crates/victory-gpu/src/indirect/batch.rs)" = 3ff49f38db521a8502dad086f5dfb857469989fb
test "$(git -C "$dir" hash-object crates/victory-gpu/src/hwrt.rs)" = 3ad043afc8edcb41939c703646d52ffdc642605f
(cd "$dir"; git rev-parse HEAD | tr -d '\r' > "$out/source.txt"; sha256sum crates/victory-gpu/src/host.rs crates/victory-gpu/src/host/upload_pool.rs crates/victory-gpu/src/waits.rs crates/victory-gpu/src/indirect/batch.rs crates/victory-gpu/src/hwrt.rs > "$out/source.sha256"; rustc -Vv > "$out/toolchain.txt")

# 1. Exact upstream debug MSVC unit test suite for victory-gpu
(cd "$dir"; cargo test --locked -p victory-gpu --lib -- --test-threads=1 2>&1 | tee "$out/full-victory-gpu-debug.log")

# 2. Release diagnostics binary + targeted WARP tests (identical to Bazzite producer format)
status=0
(cd "$dir"; cargo test --locked --release -p victory-gpu --features diagnostics --lib --no-run --message-format=json > "$out/build.json") || status=$?
python -c 'import json,sys; [print(x.get("message",{}).get("rendered") or "") for l in open(sys.argv[1],encoding="utf-8") if (x:=json.loads(l)).get("reason")=="compiler-message"]' "$out/build.json"
test "$status" -eq 0
exe="$(python -c 'import json,sys; xs=[x["executable"] for l in open(sys.argv[1]) if (x:=json.loads(l)).get("reason")=="compiler-artifact" and x.get("executable") and x.get("profile",{}).get("test") and x.get("target",{}).get("name")=="victory_gpu"]; assert len(xs)==1,xs; print(xs[0])' "$out/build.json")"
cp "$exe" "$out/gpu-tests.exe"
"$out/gpu-tests.exe" --list > "$out/tests.txt"
export VICTORY_D3D12_WARP=1
for name in \
  host::upload_pool::tests::rounded_size_respects_floor_power_of_two_and_max_cap \
  host::upload_pool::tests::best_fit_avoids_oversized_fragmentation_and_reuses_within_2x \
  host::upload_pool::tests::budget_evicts_largest_and_low_water_trim_reclaims_idle \
  host::upload_pool::tests::exclusive_refcount_guard_refuses_shared_buffer_reuse \
  host::upload_pool::tests::two_generations_in_flight_do_not_alias_and_reuse_after_reset
do
    grep -Fx "$name: test" "$out/tests.txt"
    "$out/gpu-tests.exe" --exact "$name" --nocapture --test-threads=1 2>&1 | tee "$out/${name##*::}.log"
    grep -F '1 passed; 0 failed' "$out/${name##*::}.log"
done
grep -Fx 'host::upload_pool::tests::semantic_gpu_memory_upload_reuse_physical_ab_exact: test' "$out/tests.txt"
sha256sum "$out/gpu-tests.exe" | awk '{print $1}' > "$out/exe.sha256"
'@
& 'C:/Program Files/Git/bin/bash.exe' -lc $script
if ($LASTEXITCODE -ne 0) { throw "Windows export failed: $LASTEXITCODE" }
