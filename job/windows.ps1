$ErrorActionPreference = 'Stop'
$PSNativeCommandUseErrorActionPreference = $true
$script = @'
set -euo pipefail
out="$(cygpath -u "$CI_ARTIFACT_DIR")"
mkdir -p "$out"
export CARGO_TARGET_DIR="$(cygpath -u "${CARGO_TARGET_DIR:-$RUNNER_TEMP/sgm-snapshot-target}")"
pin=0f60444667b9f2dc63fec6c576a71066023acb27
dir="$(cygpath -u "$RUNNER_TEMP")/sgm-module6-resident-source"
git init -q "$dir"
git -C "$dir" config core.autocrlf false
git -C "$dir" fetch --no-tags --depth=1 https://github.com/tommiehansen/VIctory-xmem.git "$pin"
git -C "$dir" checkout --detach FETCH_HEAD
test "$(git -C "$dir" rev-parse HEAD)" = "$pin"
test "$(git -C "$dir" hash-object crates/victory-gpu/src/compression.rs)" = 45d3786e08630a05d7445999f4d8f99d1411c052
test "$(git -C "$dir" hash-object crates/victory-gpu/src/compression/resident.rs)" = 91f149139779686821f9a0984353e7e96fda44d9
test "$(git -C "$dir" hash-object crates/victory-gpu/src/compression/resident_policy.rs)" = eac624fab65229e66b40c64c2963e068745f3326
test "$(git -C "$dir" hash-object crates/victory-gpu/src/compression/resident_proof.rs)" = d37e83e446a6536e8f68f5513981f3a3baa6425c
test "$(git -C "$dir" hash-object crates/victory-gpu/src/hwrt.rs)" = 9404fca2d3f2d8e628d67c6e5ac813d1c7781a9f
test "$(git -C "$dir" hash-object crates/victory-gpu/src/shadow.rs)" = 3ed42258ecdf482fc84bdf93e1624980668bc576
(cd "$dir"; git rev-parse HEAD | tr -d '\r' > "$out/source.txt"; sha256sum crates/victory-gpu/src/compression.rs crates/victory-gpu/src/compression/resident.rs crates/victory-gpu/src/compression/resident_policy.rs crates/victory-gpu/src/compression/resident_proof.rs crates/victory-gpu/src/hwrt.rs crates/victory-gpu/src/shadow.rs > "$out/source.sha256"; rustc -Vv > "$out/toolchain.txt")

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
export VICTORY_SGM_RESIDENT=1
for name in \
  shadow::resident_card_budget_lives_until_last_lease \
  hwrt::tests::resident_private_index_range_and_remap_exact \
  compression::resident_proof::resident_layout_rejects_bad_sizes_and_counts_metadata
do
    grep -Fx "$name: test" "$out/tests.txt"
    "$out/gpu-tests.exe" --exact "$name" --nocapture --test-threads=1 2>&1 | tee "$out/${name##*::}.log"
    grep -F '1 passed; 0 failed' "$out/${name##*::}.log"
done
"$out/gpu-tests.exe" compression::resident_policy::tests:: --nocapture --test-threads=1 2>&1 | tee "$out/resident_policy.log"
grep -F '8 passed; 0 failed' "$out/resident_policy.log"
grep -Fx 'compression::resident::tests::production_resident_encode_materialize_exact_and_reject: test' "$out/tests.txt"
"$out/gpu-tests.exe" --exact compression::resident::tests::production_resident_encode_materialize_exact_and_reject --ignored --nocapture --test-threads=1 2>&1 | tee "$out/production_resident_encode_materialize_exact_and_reject.log"
grep -F '1 passed; 0 failed' "$out/production_resident_encode_materialize_exact_and_reject.log"
grep -Fx 'compression::resident_proof::resident_local_allocation_and_generation_reads_exact: test' "$out/tests.txt"
grep -Fx 'compression::resident_proof::sgm6_physical_production_and_resident_ab_exact: test' "$out/tests.txt"
sha256sum "$out/gpu-tests.exe" | awk '{print $1}' > "$out/exe.sha256"
'@
& 'C:/Program Files/Git/bin/bash.exe' -lc $script
if ($LASTEXITCODE -ne 0) { throw "Windows export failed: $LASTEXITCODE" }
