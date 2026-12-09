$ErrorActionPreference = 'Stop'
$script = @'
set -euo pipefail
out="$(cygpath -u "$CI_ARTIFACT_DIR")"
pin=eb01064237d8f7a41bf5049d6619f27ebf54f9d9
dir="$(cygpath -u "$RUNNER_TEMP")/sweep-source"
git init -q "$dir"
git -C "$dir" config core.autocrlf false
git -C "$dir" fetch --no-tags --depth=1 https://github.com/tommiehansen/VIctory-xmem.git "$pin"
git -C "$dir" checkout --detach FETCH_HEAD
test "$(git -C "$dir" rev-parse HEAD)" = "$pin"
test "$(git -C "$dir" rev-parse HEAD:crates/victory-gpu/src/resource.rs)" = '8e5e38e48210962a6eabeb182fb2735bf0a76153'
cd "$dir"
export CARGO_TARGET_DIR="$(cygpath -u "${CARGO_TARGET_DIR:-$RUNNER_TEMP/sweep-target}")"
rustc -Vv | tee "$out/toolchain.txt"
git rev-parse HEAD > "$out/source.txt"
cargo test --locked --release -p victory-gpu --lib resource::tests::idle_order_needed_matches_eviction_phases -- --exact --nocapture 2>&1 | tee "$out/test.log"
grep -F '1 passed; 0 failed' "$out/test.log"
'@
& 'C:/Program Files/Git/bin/bash.exe' -lc $script
if ($LASTEXITCODE -ne 0) { throw "Windows validation failed: $LASTEXITCODE" }
