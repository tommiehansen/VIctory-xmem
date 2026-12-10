$ErrorActionPreference = 'Stop'
$script = @'
set -euo pipefail
out="$(cygpath -u "$CI_ARTIFACT_DIR")"
pin=037bdce4bd2016af65f0a06afaa19e4573fe13ce
dir="$(cygpath -u "$RUNNER_TEMP")/wsa-source"
git init -q "$dir"
git -C "$dir" config core.autocrlf false
git -C "$dir" fetch --no-tags --depth=1 https://github.com/tommiehansen/VIctory-xmem.git "$pin"
git -C "$dir" checkout --detach FETCH_HEAD
test "$(git -C "$dir" rev-parse HEAD)" = "$pin"
test "$(git -C "$dir" rev-parse HEAD:crates/victory-hle/src/modules/net.rs)" = "f66463ab8ec1518be62dda7afadd45429e87595b"
cd "$dir"
export CARGO_TARGET_DIR="$(cygpath -u "${CARGO_TARGET_DIR:-$RUNNER_TEMP/wsa-target}")"
rustc -Vv | tee "$out/toolchain.txt"
git rev-parse HEAD > "$out/source.txt"
cargo test --locked -p victory-hle --lib modules::net::tests:: -- --nocapture 2>&1 | tee "$out/test.log"
grep -F 'unavailable_connect_by_list_returns_winsock_error ... ok' "$out/test.log"
grep -F 'only_loopback_is_reachable ... ok' "$out/test.log"
cargo check --locked -p victory --bin victory 2>&1 | tee "$out/check.log"
'@
& 'C:/Program Files/Git/bin/bash.exe' -lc $script
if ($LASTEXITCODE -ne 0) { throw "Windows validation failed: $LASTEXITCODE" }
