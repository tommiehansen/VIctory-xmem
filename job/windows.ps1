$ErrorActionPreference = 'Stop'
$script = @'
set -euo pipefail
out="$(cygpath -u "$CI_ARTIFACT_DIR")"
pin=3e103e4d31285b1847ad9b677e0ec1b53b64d9fd
dir="$(cygpath -u "$RUNNER_TEMP")/route-source"
git init -q "$dir"
git -C "$dir" config core.autocrlf false
git -C "$dir" fetch --no-tags --depth=1 https://github.com/tommiehansen/VIctory-xmem.git "$pin"
git -C "$dir" checkout --detach FETCH_HEAD
test "$(git -C "$dir" rev-parse HEAD)" = "$pin"
test "$(git -C "$dir" rev-parse HEAD:crates/victory-core/src/bench.rs)" = '798d0958e0ec7883904469c32c5b2ae5667d67f4'
test "$(git -C "$dir" rev-parse HEAD:crates/victory-loader/src/bench_route.rs)" = 'f2510ea4eb88e3f4bee02f832b93bf94dde4a5e4'
test "$(git -C "$dir" rev-parse HEAD:crates/victory-gpu/src/bench.rs)" = '7fd7a2355c70d9cc8b6c2721c112d0137c8cf70b'
cd "$dir"
export CARGO_TARGET_DIR="$(cygpath -u "${CARGO_TARGET_DIR:-$RUNNER_TEMP/route-target}")"
rustc -Vv | tee "$out/toolchain.txt"
git rev-parse HEAD > "$out/source.txt"
cargo test --locked --release -p victory-core --lib bench::tests:: -- --nocapture 2>&1 | tee "$out/test.log"
grep -F 'manual_route_waits_for_a_fresh_file_and_latches_it ... ok' "$out/test.log"
grep -F 'automatic_route_does_not_wait_for_a_marker ... ok' "$out/test.log"
cargo check --locked -p victory --bin victory 2>&1 | tee "$out/check.log"
'@
& 'C:/Program Files/Git/bin/bash.exe' -lc $script
if ($LASTEXITCODE -ne 0) { throw "Windows validation failed: $LASTEXITCODE" }
