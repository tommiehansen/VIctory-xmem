$ErrorActionPreference = 'Stop'
$PSNativeCommandUseErrorActionPreference = $true
$script = @'
set -euo pipefail
out="$(cygpath -u "$CI_ARTIFACT_DIR")"
mkdir -p "$out"
export CARGO_TARGET_DIR="$(cygpath -u "${CARGO_TARGET_DIR:-$RUNNER_TEMP/sgm-snapshot-target}")"
pin=9dfda7b31db48c318f5153c1d2229cacfe4edda5
dir="$(cygpath -u "$RUNNER_TEMP")/sgm-lossless-compression-source"
git init -q "$dir"
git -C "$dir" config core.autocrlf false
git -C "$dir" fetch --no-tags --depth=1 https://github.com/tommiehansen/VIctory-xmem.git "$pin"
git -C "$dir" checkout --detach FETCH_HEAD
test "$(git -C "$dir" rev-parse HEAD)" = "$pin"
test "$(git -C "$dir" hash-object crates/victory-gpu/src/compression.rs)" = 45d3786e08630a05d7445999f4d8f99d1411c052
test "$(git -C "$dir" hash-object crates/victory-gpu/src/host/send.rs)" = 81084d15d86cdfcd0b667fc15e41859806de78ea
test "$(git -C "$dir" hash-object crates/victory-gpu/src/host.rs)" = a2ae03182374af71c6ab6d03befb6bd0f65037fb
test "$(git -C "$dir" hash-object crates/victory-gpu/src/shadow.rs)" = 66dae6056a1a27de8d61bfa1be706e0e523061c6
test "$(git -C "$dir" hash-object crates/victory-gpu/src/lib.rs)" = ad4e37ea63b39fc88cff89599a096ab4712ca56a
test "$(git -C "$dir" hash-object crates/victory-gpu/src/waits.rs)" = cc79089328cb72a5dde5665fdc4fd67be9a488d7
test "$(git -C "$dir" hash-object crates/victory-gpu/src/indirect/batch.rs)" = 3ff49f38db521a8502dad086f5dfb857469989fb
test "$(git -C "$dir" hash-object crates/victory-gpu/src/hwrt.rs)" = ecd1561537c3b880ba71a2a41459ee334e6caf9d
test "$(git -C "$dir" hash-object crates/victory-gpu/src/compression/resident_proof.rs)" = 008deeca7dda600477c3d3e9f7d1d14c1db96e44
test "$(git -C "$dir" hash-object crates/victory-gpu/src/compression/resident.rs)" = 11f1bf6f312df4379fe35da1d822818fa362f334
test "$(git -C "$dir" hash-object crates/victory-gpu/src/compression/resident_policy.rs)" = eac624fab65229e66b40c64c2963e068745f3326
(cd "$dir"; git rev-parse HEAD | tr -d '\r' > "$out/source.txt"; sha256sum crates/victory-gpu/src/compression/resident.rs crates/victory-gpu/src/compression/resident_proof.rs crates/victory-gpu/src/compression.rs crates/victory-gpu/src/host/send.rs crates/victory-gpu/src/host.rs crates/victory-gpu/src/shadow.rs crates/victory-gpu/src/lib.rs crates/victory-gpu/src/waits.rs crates/victory-gpu/src/indirect/batch.rs crates/victory-gpu/src/hwrt.rs > "$out/source.sha256"; rustc -Vv > "$out/toolchain.txt")

# Single dev-profile build for production correctness.
printf 'profile=dev\nlto=false\n' > "$out/build-profile.txt"
start=$SECONDS
status=0
(cd "$dir"; timeout 220s cargo test --locked --profile dev -p victory-gpu --features diagnostics --lib --no-run --message-format=json > "$out/build.json") || status=$?
python -c 'import json,sys; [print(x.get("message",{}).get("rendered") or "") for l in open(sys.argv[1],encoding="utf-8") if (x:=json.loads(l)).get("reason")=="compiler-message"]' "$out/build.json"
echo "SGM6_DEV_BUILD_SECONDS=$((SECONDS-start))"
test "$status" -eq 0
exe="$(python -c 'import json,sys; xs=[x["executable"] for l in open(sys.argv[1]) if (x:=json.loads(l)).get("reason")=="compiler-artifact" and x.get("executable") and x.get("profile",{}).get("test") and x.get("target",{}).get("name")=="victory_gpu"]; assert len(xs)==1,xs; print(xs[0])' "$out/build.json")"
cp "$exe" "$out/gpu-tests.exe"
"$out/gpu-tests.exe" --list > "$out/tests.txt"
export VICTORY_D3D12_WARP=1
name=hwrt::tests::resident_private_index_range_and_remap_exact
grep -Fx "$name: test" "$out/tests.txt"
timeout 15s "$out/gpu-tests.exe" --exact "$name" --nocapture --test-threads=1 2>&1 | tee "$out/remap.log"
grep -F '1 passed; 0 failed' "$out/remap.log"
name=compression::resident::tests::production_resident_encode_materialize_exact_and_reject
grep -Fx "$name: test" "$out/tests.txt"
timeout 30s "$out/gpu-tests.exe" --exact "$name" --ignored --nocapture --test-threads=1 2>&1 | tee "$out/resident.log"
grep -F '1 passed; 0 failed' "$out/resident.log"
grep -F 'SGM6_PRODUCTION_ENCODE exact=1 rejected_raw_exact=1 materialized=1' "$out/resident.log"
sha256sum "$out/gpu-tests.exe" | awk '{print $1}' > "$out/exe.sha256"
'@
& 'C:/Program Files/Git/bin/bash.exe' -lc $script
if ($LASTEXITCODE -ne 0) { throw "Windows export failed: $LASTEXITCODE" }
