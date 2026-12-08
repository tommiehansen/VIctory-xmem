$ErrorActionPreference = 'Stop'
$script = @'
set -euo pipefail
out="$(cygpath -u "$CI_ARTIFACT_DIR")"
mkdir -p "$out"
git init -q "$RUNNER_TEMP/current-sample-coverage"
cd "$RUNNER_TEMP/current-sample-coverage"
git fetch --depth=1 --no-tags https://github.com/tommiehansen/VIctory-xmem.git 6a87d8a14c9943526ef98c63b55e260015b86c9a
git checkout --detach FETCH_HEAD
test "$(git rev-parse HEAD)" = "6a87d8a14c9943526ef98c63b55e260015b86c9a"
test "$(git hash-object crates/victory-shader/src/emit/rayquery_tests.rs)" = "cad04e6fd11b81731398052d41b01464f6b3f19a"
export VICTORY_D3D12_WARP=1 VICTORY_WARP=1
cargo test --locked --release -p victory-shader --lib --message-format=human emit::rayquery_tests::sample_coverage_refuses_compute_rayquery_without_altering_plain_lowering -- --exact --nocapture --test-threads=1 2>&1 | tee "$out/rayquery-stage.log"
grep -F '1 passed; 0 failed' "$out/rayquery-stage.log"
test "$(grep -c 'PR898_RAYQUERY_STAGE_REFUSED wide=' "$out/rayquery-stage.log")" -eq 2
git rev-parse HEAD > "$out/source.txt"
'@
& 'C:/Program Files/Git/bin/bash.exe' -lc $script
if ($LASTEXITCODE -ne 0) { throw "PR898 stage refusal validation failed: $LASTEXITCODE" }
