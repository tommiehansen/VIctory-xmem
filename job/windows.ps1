$ErrorActionPreference = 'Stop'
$PSNativeCommandUseErrorActionPreference = $true
$script = @'
set -euo pipefail
out="$(cygpath -u "$CI_ARTIFACT_DIR")"
mkdir -p "$out"
export CARGO_TARGET_DIR="$(cygpath -u "${CARGO_TARGET_DIR:-$RUNNER_TEMP/sgm-snapshot-target}")"
pin=b24c98ea15283f17b603e9546e2f01d13fbdb585
dir="$(cygpath -u "$RUNNER_TEMP")/sgm-access-tracking-source"
git init -q "$dir"
git -C "$dir" config core.autocrlf false
git -C "$dir" fetch --no-tags --depth=1 https://github.com/tommiehansen/VIctory-xmem.git "$pin"
git -C "$dir" checkout --detach FETCH_HEAD
test "$(git -C "$dir" rev-parse HEAD)" = "$pin"
test "$(git -C "$dir" hash-object crates/victory-gpu/src/um.rs)" = 06c8176c2f61785c5060e4e3ab60630b750dde1d
test "$(git -C "$dir" hash-object crates/victory-gpu/src/um/residency.rs)" = 1b2abd983b51ae0bd80a693c961863df847edc4e
(cd "$dir"; git rev-parse HEAD | tr -d '\r' > "$out/source.txt"; sha256sum crates/victory-gpu/src/um.rs crates/victory-gpu/src/um/residency.rs > "$out/source.sha256"; rustc -Vv > "$out/toolchain.txt")
status=0
(cd "$dir"; cargo test --locked --release -p victory-gpu --features diagnostics --lib --no-run --message-format=json > "$out/build.json") || status=$?
python -c 'import json,sys; [print(x.get("message",{}).get("rendered") or "") for l in open(sys.argv[1],encoding="utf-8") if (x:=json.loads(l)).get("reason")=="compiler-message"]' "$out/build.json"
test "$status" -eq 0
exe="$(python -c 'import json,sys; xs=[x["executable"] for l in open(sys.argv[1]) if (x:=json.loads(l)).get("reason")=="compiler-artifact" and x.get("executable") and x.get("profile",{}).get("test") and x.get("target",{}).get("name")=="victory_gpu"]; assert len(xs)==1,xs; print(xs[0])' "$out/build.json")"
cp "$exe" "$out/gpu-tests.exe"
"$out/gpu-tests.exe" --list > "$out/tests.txt"
export VICTORY_D3D12_WARP=1
for name in \
  um::residency::tests::four_strikes_settle_a_page_in_ram \
  um::residency::tests::same_tick_multi_chunk_window_writes_do_not_strike_static_asset \
  um::residency::tests::cross_tick_repeated_window_writes_strike_in_ram_before_first_bounce \
  um::residency::tests::read_through_covers_all_pages_and_preserves_replicated_pages \
  um::residency::tests::read_through_still_touches_whole_moved_vram_pages_and_defers_card_written_ram
do
    grep -Fx "$name: test" "$out/tests.txt"
    "$out/gpu-tests.exe" --exact "$name" --nocapture --test-threads=1 2>&1 | tee "$out/${name##*::}.log"
    grep -F '1 passed; 0 failed' "$out/${name##*::}.log"
done
grep -Fx 'um::tests::semantic_gpu_memory_access_tracking_physical_ab_exact: test' "$out/tests.txt"
sha256sum "$out/gpu-tests.exe" | awk '{print $1}' > "$out/exe.sha256"
'@
& 'C:/Program Files/Git/bin/bash.exe' -lc $script
if ($LASTEXITCODE -ne 0) { throw "Windows export failed: $LASTEXITCODE" }
