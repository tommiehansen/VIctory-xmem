$ErrorActionPreference = 'Stop'
$script = @'
set -euo pipefail
out="$(cygpath -u "$CI_ARTIFACT_DIR")"
pin=827d6a37876d4ab3136f0d1a4ea8a7d5255beabf
dir="$(cygpath -u "$RUNNER_TEMP")/weather-source"
git init -q "$dir"
git -C "$dir" config core.autocrlf false
git -C "$dir" fetch --no-tags --depth=1 https://github.com/tommiehansen/VIctory-xmem.git "$pin"
git -C "$dir" checkout --detach FETCH_HEAD
test "$(git -C "$dir" rev-parse HEAD)" = "$pin"
test "$(git -C "$dir" rev-parse HEAD:crates/victory-loader/src/weather.rs)" = 'd9336d9aa9f8e4b5791a02789293818cc5b75770'
test "$(git -C "$dir" rev-parse HEAD:apps/victory/src/run.rs)" = 'c2a9c466515fea46085a8bd2b096713a5cb4f9d3'
cd "$dir"
export CARGO_TARGET_DIR="$(cygpath -u "${CARGO_TARGET_DIR:-$RUNNER_TEMP/weather-target}")"
rustc -Vv | tee "$out/toolchain.txt"
git rev-parse HEAD > "$out/source.txt"
cargo test --locked --release -p victory-loader --lib weather::tests:: -- --nocapture 2>&1 | tee "$out/test.log"
grep -F '8 passed; 0 failed' "$out/test.log"
cargo check --locked -p victory --bin victory 2>&1 | tee "$out/check.log"
'@
& 'C:/Program Files/Git/bin/bash.exe' -lc $script
if ($LASTEXITCODE -ne 0) { throw "Windows validation failed: $LASTEXITCODE" }
