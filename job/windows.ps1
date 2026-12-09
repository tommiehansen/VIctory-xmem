$ErrorActionPreference = 'Stop'
$script = @'
set -euo pipefail
out="$(cygpath -u "$CI_ARTIFACT_DIR")"
pin=ddbe0de727ae68e8fb6a64f18733a67fb6cfa890
dir="$(cygpath -u "$RUNNER_TEMP")/ml-fg-source"
git init -q "$dir"
git -C "$dir" config core.autocrlf false
git -C "$dir" fetch --no-tags --depth=1 https://github.com/tommiehansen/VIctory-xmem.git "$pin"
git -C "$dir" checkout --detach FETCH_HEAD
test "$(git -C "$dir" rev-parse HEAD)" = "$pin"
test "$(git -C "$dir" rev-parse HEAD:crates/victory-gpu/src/framegen.rs)" = '6c3dd7b3e3126ef6d61958373ac225d294b9086a'
test "$(git -C "$dir" rev-parse HEAD:crates/victory-gpu/src/framegen/camera.rs)" = 'b8c2c4c189a08536dbf049eb03fe880b1323b1f1'
test "$(git -C "$dir" rev-parse HEAD:crates/victory-gpu/src/draw.rs)" = '146fda547a11cf577d260fa6cb824c0fe1a980f0'
test "$(git -C "$dir" rev-parse HEAD:crates/victory-gpu/src/external.rs)" = '1a74b6eefe978e315663eccc0bafd88c22068f55'
test "$(git -C "$dir" rev-parse HEAD:apps/victory/src/run.rs)" = '6fe5714d0089d656f938d9c0a7c27239283a7ca7'
cd "$dir"
export CARGO_TARGET_DIR="$(cygpath -u "${CARGO_TARGET_DIR:-$RUNNER_TEMP/ml-fg-target}")"
rustc -Vv | tee "$out/toolchain.txt"
git rev-parse HEAD > "$out/source.txt"
cargo test --locked --release -p victory-gpu --lib framegen:: -- --nocapture 2>&1 | tee "$out/test.log"
grep -F 'ml_camera_reads_zero_metres_as_one_and_stands_in_by_depth_order ... ok' "$out/test.log"
grep -F 'partners_a_pose_only_with_a_matching_unambiguous_upscale ... ok' "$out/test.log"
grep -F 'selects_the_builtin_three_provider_for_each_effect ... ok' "$out/test.log"
cargo check --locked -p victory --bin victory 2>&1 | tee "$out/check.log"
'@
& 'C:/Program Files/Git/bin/bash.exe' -lc $script
if ($LASTEXITCODE -ne 0) { throw "Windows validation failed: $LASTEXITCODE" }
