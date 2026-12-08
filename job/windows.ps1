$ErrorActionPreference = 'Stop'
$script = @'
set -euo pipefail
out="$(cygpath -u "$CI_ARTIFACT_DIR")"
mkdir -p "$out"
git init -q "$RUNNER_TEMP/translated-pressure"
cd "$RUNNER_TEMP/translated-pressure"
git fetch --depth=1 --no-tags https://github.com/tommiehansen/VIctory-xmem.git 276c18dc702b4e286f9a3a6dfb0b681da6da0a04
git checkout --detach FETCH_HEAD
test "$(git rev-parse HEAD)" = "276c18dc702b4e286f9a3a6dfb0b681da6da0a04"
git rev-parse HEAD > "$out/candidate.source.txt"
sha256sum crates/victory-shader/src/emit/{mod.rs,host.rs,scalar_pressure_tests.rs} > "$out/candidate.source.sha256"
rustc -Vv > "$out/toolchain.txt"
cargo test --locked --release -p victory-shader --lib --no-run --message-format=json > "$out/build.json"
exe="$(python -c 'import json,sys; xs=[x["executable"] for l in open(sys.argv[1]) if (x:=json.loads(l)).get("reason")=="compiler-artifact" and x.get("executable") and x.get("profile",{}).get("test") and x.get("target",{}).get("name")=="victory_shader"]; assert len(xs)==1,xs; print(xs[0])' "$out/build.json")"
cp "$exe" "$out/candidate.exe"
VICTORY_TEST_DISPATCH_TIMESTAMPS=1 "$out/candidate.exe" --exact emit::scalar_pressure_tests::b11_translated_scalar_pressure --ignored --nocapture --test-threads=1 2>&1 | tee "$out/pressure.warp.log"
grep -F 'B11_PRESSURE_ADAPTER physical=false' "$out/pressure.warp.log"
grep -F B11_PRESSURE_COMPLETE "$out/pressure.warp.log"
test "$(grep -c '^B11_PRESSURE_SAMPLE_EXACT ' "$out/pressure.warp.log")" = 192
test "$(grep -c '^B11_SHADER_GPU ' "$out/pressure.warp.log")" = 192
grep -F '1 passed; 0 failed' "$out/pressure.warp.log"
'@
& 'C:/Program Files/Git/bin/bash.exe' -lc $script
if ($LASTEXITCODE -ne 0) { throw "Windows translated pressure test failed: $LASTEXITCODE" }
