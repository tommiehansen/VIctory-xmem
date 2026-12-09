$ErrorActionPreference = 'Stop'
$script = @'
set -euo pipefail
out="$(cygpath -u "$CI_ARTIFACT_DIR")"
pin=0af5032d036fc43aabedef56ccf90dde91a3a9bd
dir="$(cygpath -u "$RUNNER_TEMP")/camera-source"
git init -q "$dir"
git -C "$dir" config core.autocrlf false
git -C "$dir" fetch --no-tags --depth=1 https://github.com/tommiehansen/VIctory-xmem.git "$pin"
git -C "$dir" checkout --detach FETCH_HEAD
test "$(git -C "$dir" rev-parse HEAD)" = "$pin"
test "$(git -C "$dir" rev-parse HEAD:crates/victory-hle/src/mousehook.rs)" = '524b3973b08520382611eb6caaf9869abe310b2c'
cd "$dir"
export CARGO_TARGET_DIR="$(cygpath -u "${CARGO_TARGET_DIR:-$RUNNER_TEMP/camera-target}")"
rustc -Vv | tee "$out/toolchain.txt"
git rev-parse HEAD > "$out/source.txt"
cargo test --locked --release -p victory-hle --lib mousehook::tests:: -- --nocapture 2>&1 | tee "$out/test.log"
grep -F '5 passed; 0 failed' "$out/test.log"
'@
& 'C:/Program Files/Git/bin/bash.exe' -lc $script
if ($LASTEXITCODE -ne 0) { throw "Windows validation failed: $LASTEXITCODE" }
