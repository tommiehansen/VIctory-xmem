$ErrorActionPreference = 'Stop'
$PSNativeCommandUseErrorActionPreference = $true
$script = @'
set -euo pipefail
out="$(cygpath -u "$CI_ARTIFACT_DIR")"
mkdir -p "$out"
export CARGO_TARGET_DIR="$(cygpath -u "${CARGO_TARGET_DIR:-$RUNNER_TEMP/sgm-snapshot-target}")"
pin=c84a290dfc4360cba48daa98dc06cfde2fbed30d
dir="$(cygpath -u "$RUNNER_TEMP")/sgm-lossless-compression-source"
git init -q "$dir"
git -C "$dir" config core.autocrlf false
git -C "$dir" fetch --no-tags --depth=1 https://github.com/tommiehansen/VIctory-xmem.git "$pin"
git -C "$dir" checkout --detach FETCH_HEAD
test "$(git -C "$dir" rev-parse HEAD)" = "$pin"
test "$(git -C "$dir" hash-object crates/victory-gpu/src/compression.rs)" = c2d74eb92b6140cc212eb8a0e0c7fc9851a03c1e
test "$(git -C "$dir" hash-object crates/victory-gpu/src/host/send.rs)" = 81084d15d86cdfcd0b667fc15e41859806de78ea
test "$(git -C "$dir" hash-object crates/victory-gpu/src/host.rs)" = a2ae03182374af71c6ab6d03befb6bd0f65037fb
test "$(git -C "$dir" hash-object crates/victory-gpu/src/shadow.rs)" = 1e79a72ab65c7bf41e2f936ac336b2c3e62ad779
test "$(git -C "$dir" hash-object crates/victory-gpu/src/lib.rs)" = ad4e37ea63b39fc88cff89599a096ab4712ca56a
test "$(git -C "$dir" hash-object crates/victory-gpu/src/waits.rs)" = cc79089328cb72a5dde5665fdc4fd67be9a488d7
test "$(git -C "$dir" hash-object crates/victory-gpu/src/indirect/batch.rs)" = 3ff49f38db521a8502dad086f5dfb857469989fb
test "$(git -C "$dir" hash-object crates/victory-gpu/src/hwrt.rs)" = 3ad043afc8edcb41939c703646d52ffdc642605f
test "$(git -C "$dir" hash-object crates/victory-gpu/src/compression/resident_proof.rs)" = e8667d0a0c97113377d7793ac81686ef3dbb5d7b
(cd "$dir"; git rev-parse HEAD | tr -d '\r' > "$out/source.txt"; sha256sum crates/victory-gpu/src/compression/resident_proof.rs crates/victory-gpu/src/compression.rs crates/victory-gpu/src/host/send.rs crates/victory-gpu/src/host.rs crates/victory-gpu/src/shadow.rs crates/victory-gpu/src/lib.rs crates/victory-gpu/src/waits.rs crates/victory-gpu/src/indirect/batch.rs crates/victory-gpu/src/hwrt.rs > "$out/source.sha256"; rustc -Vv > "$out/toolchain.txt")

# Single optimized diagnostic build: no LTO, 16 codegen units.
printf 'profile=diag\nlto=false\ncodegen_units=16\n' > "$out/build-profile.txt"
start=$SECONDS
status=0
(cd "$dir"; cargo test --locked --profile diag -p victory-gpu --features diagnostics --lib --no-run --message-format=json > "$out/build.json") || status=$?
python -c 'import json,sys; [print(x.get("message",{}).get("rendered") or "") for l in open(sys.argv[1],encoding="utf-8") if (x:=json.loads(l)).get("reason")=="compiler-message"]' "$out/build.json"
echo "SGM6_DIAG_BUILD_SECONDS=$((SECONDS-start))"
test "$status" -eq 0
exe="$(python -c 'import json,sys; xs=[x["executable"] for l in open(sys.argv[1]) if (x:=json.loads(l)).get("reason")=="compiler-artifact" and x.get("executable") and x.get("profile",{}).get("test") and x.get("target",{}).get("name")=="victory_gpu"]; assert len(xs)==1,xs; print(xs[0])' "$out/build.json")"
cp "$exe" "$out/gpu-tests.exe"
"$out/gpu-tests.exe" --list > "$out/tests.txt"
export VICTORY_D3D12_WARP=1
name=compression::resident_proof::resident_layout_rejects_bad_sizes_and_counts_metadata
grep -Fx "$name: test" "$out/tests.txt"
"$out/gpu-tests.exe" --exact "$name" --nocapture --test-threads=1 2>&1 | tee "$out/layout.log"
grep -F '1 passed; 0 failed' "$out/layout.log"
name=shadow::resident_card_budget_lives_until_last_lease
grep -Fx "$name: test" "$out/tests.txt"
"$out/gpu-tests.exe" --exact "$name" --nocapture --test-threads=1 2>&1 | tee "$out/budget.log"
grep -F '1 passed; 0 failed' "$out/budget.log"
name=compression::resident_proof::resident_local_allocation_and_generation_reads_exact
grep -Fx "$name: test" "$out/tests.txt"
"$out/gpu-tests.exe" --exact "$name" --ignored --nocapture --test-threads=1 2>&1 | tee "$out/resident.log"
grep -F '1 passed; 0 failed' "$out/resident.log"
grep -F 'SGM6_RESIDENT_PROOF exact=1 generation_lease=1 raw_fallback=1' "$out/resident.log"
grep -F 'SGM6_RECORDING_LEASE exact=1 owner_dropped=1 reset_released=1 wrong_codec_rejected=1' "$out/resident.log"
grep -F 'SGM6_LOCAL_USAGE' "$out/resident.log"
sha256sum "$out/gpu-tests.exe" | awk '{print $1}' > "$out/exe.sha256"
'@
& 'C:/Program Files/Git/bin/bash.exe' -lc $script
if ($LASTEXITCODE -ne 0) { throw "Windows export failed: $LASTEXITCODE" }
