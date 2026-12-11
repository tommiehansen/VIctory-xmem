$ErrorActionPreference = 'Stop'
$PSNativeCommandUseErrorActionPreference = $true
$script = @'
set -euo pipefail
out="$(cygpath -u "$CI_ARTIFACT_DIR")"
mkdir -p "$out"
export CARGO_TARGET_DIR="$(cygpath -u "${CARGO_TARGET_DIR:-$RUNNER_TEMP/sgm-snapshot-target}")"
pin=3b1689ab126c671854678ca64f4de35c78657568
dir="$(cygpath -u "$RUNNER_TEMP")/sgm-adaptive-placement-source"
git init -q "$dir"
git -C "$dir" config core.autocrlf false
git -C "$dir" fetch --no-tags --depth=1 https://github.com/tommiehansen/VIctory-xmem.git "$pin"
git -C "$dir" checkout --detach FETCH_HEAD
test "$(git -C "$dir" rev-parse HEAD)" = "$pin"
test "$(git -C "$dir" hash-object crates/victory-gpu/src/um.rs)" = 5d923712a5d53e0f13fe9a2a214abbbd117e31c5
test "$(git -C "$dir" hash-object crates/victory-gpu/src/um/demand.rs)" = 4605f83e95c4919ffde6a577df54fe5ab74edbea
test "$(git -C "$dir" hash-object crates/victory-gpu/src/um/lazy.rs)" = 7a5b7bbcfe6cf426f4e638b1aaac16f8925c38cc
(cd "$dir"; git rev-parse HEAD | tr -d '\r' > "$out/source.txt"; sha256sum crates/victory-gpu/src/um.rs crates/victory-gpu/src/um/demand.rs crates/victory-gpu/src/um/lazy.rs > "$out/source.sha256"; rustc -Vv > "$out/toolchain.txt")
status=0
(cd "$dir"; cargo test --locked --release -p victory-gpu --features diagnostics --lib --no-run --message-format=json > "$out/build.json") || status=$?
python -c 'import json,sys; [print(x.get("message",{}).get("rendered") or "") for l in open(sys.argv[1],encoding="utf-8") if (x:=json.loads(l)).get("reason")=="compiler-message"]' "$out/build.json"
test "$status" -eq 0
exe="$(python -c 'import json,sys; xs=[x["executable"] for l in open(sys.argv[1]) if (x:=json.loads(l)).get("reason")=="compiler-artifact" and x.get("executable") and x.get("profile",{}).get("test") and x.get("target",{}).get("name")=="victory_gpu"]; assert len(xs)==1,xs; print(xs[0])' "$out/build.json")"
cp "$exe" "$out/gpu-tests.exe"
"$out/gpu-tests.exe" --list > "$out/tests.txt"
export VICTORY_D3D12_WARP=1
for name in \
  um::demand::tests::demand_headroom_keeps_large_cards_unchanged_and_enables_8gb \
  um::demand::tests::one_shot_static_wc_upload_promotes_cleanly \
  um::demand::tests::cross_gpu_use_window_write_cancels_wanted_and_settles_in_ram \
  um::demand::tests::repeated_post_promotion_writes_queue_demotion_to_ram \
  um::demand::tests::same_generation_multi_write_does_not_demote_static_patch \
  um::demand::tests::streaming_chunk_keeps_asked_fast_exit_without_requeue \
  um::demand::chunk_views_tests::chunk_views_promotes_dedups_and_removes_cleanly
do
    grep -Fx "$name: test" "$out/tests.txt"
    "$out/gpu-tests.exe" --exact "$name" --nocapture --test-threads=1 2>&1 | tee "$out/${name##*::}.log"
    grep -F '1 passed; 0 failed' "$out/${name##*::}.log"
done
grep -Fx 'um::tests::semantic_gpu_memory_adaptive_wc_placement_physical_ab_exact: test' "$out/tests.txt"
sha256sum "$out/gpu-tests.exe" | awk '{print $1}' > "$out/exe.sha256"
'@
& 'C:/Program Files/Git/bin/bash.exe' -lc $script
if ($LASTEXITCODE -ne 0) { throw "Windows export failed: $LASTEXITCODE" }
