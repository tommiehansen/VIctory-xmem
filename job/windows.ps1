$ErrorActionPreference = 'Stop'
$script = @'
set -euo pipefail
out="$(cygpath -u "$CI_ARTIFACT_DIR")"
pin=ec2d85c491fc75a570f2188d74eebb10f5e656f7
dir="$(cygpath -u "$RUNNER_TEMP")/monitor-source"
git init -q "$dir"
git -C "$dir" config core.autocrlf false
git -C "$dir" fetch --no-tags --depth=1 https://github.com/tommiehansen/VIctory-xmem.git "$pin"
git -C "$dir" checkout --detach FETCH_HEAD
test "$(git -C "$dir" rev-parse HEAD)" = "$pin"
test "$(git -C "$dir" rev-parse HEAD:crates/victory-hle/src/modules/lifecycle.rs)" = "9e167e858a61cd302d76606ae5ec28e263552c33"
cd "$dir"
export CARGO_TARGET_DIR="$(cygpath -u "${CARGO_TARGET_DIR:-$RUNNER_TEMP/monitor-target}")"
rustc -Vv | tee "$out/toolchain.txt"
git rev-parse HEAD > "$out/source.txt"
cargo test --locked -p victory-hle --lib modules::lifecycle::tests::fullscreen_monitor_selection_and_geometry -- --nocapture 2>&1 | tee "$out/test.log"
grep -F 'fullscreen_monitor_selection_and_geometry ... ok' "$out/test.log"
cargo check --locked -p victory --bin victory 2>&1 | tee "$out/check.log"
'@
& 'C:/Program Files/Git/bin/bash.exe' -lc $script
if ($LASTEXITCODE -ne 0) { throw "Windows validation failed: $LASTEXITCODE" }
