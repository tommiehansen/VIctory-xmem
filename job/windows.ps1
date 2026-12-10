$ErrorActionPreference = 'Stop'
$script = @'
set -euo pipefail
out="$(cygpath -u "$CI_ARTIFACT_DIR")"
pin=d26643d2f71dc3b8ca3c39c5571208dba6bc4aaf
dir="$(cygpath -u "$RUNNER_TEMP")/pace-source"
git init -q "$dir"
git -C "$dir" config core.autocrlf false
git -C "$dir" fetch --no-tags --depth=1 https://github.com/tommiehansen/VIctory-xmem.git "$pin"
git -C "$dir" checkout --detach FETCH_HEAD
test "$(git -C "$dir" rev-parse HEAD)" = "$pin"
test "$(git -C "$dir" rev-parse HEAD:crates/victory-gpu/src/host.rs)" = "f62e9fbdf2afa69023267b9d82b518cec38b5808"
test "$(git -C "$dir" rev-parse HEAD:crates/victory-gpu/src/framegen.rs)" = "9f922dae669659df3a06c0a2a64682546cc3ddb0"
test "$(git -C "$dir" rev-parse HEAD:crates/victory-gpu/src/framegen/slot.rs)" = "27f035a73b72587c34a9c593bed611ebc290f691"
cd "$dir"
export CARGO_TARGET_DIR="$(cygpath -u "${CARGO_TARGET_DIR:-$RUNNER_TEMP/pace-target}")"
rustc -Vv | tee "$out/toolchain.txt"
git rev-parse HEAD > "$out/source.txt"
cargo test --locked -p victory-gpu --lib framegen::slot::tests:: -- --nocapture 2>&1 | tee "$out/test.log"
grep -F 'direct_pacing_waits_only_for_previous_present ... ok' "$out/test.log"
cargo check --locked -p victory --bin victory 2>&1 | tee "$out/check.log"
'@
& 'C:/Program Files/Git/bin/bash.exe' -lc $script
if ($LASTEXITCODE -ne 0) { throw "Windows validation failed: $LASTEXITCODE" }
