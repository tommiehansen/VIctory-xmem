$ErrorActionPreference = 'Stop'
$script = @'
set -euo pipefail
out="$(cygpath -u "$CI_ARTIFACT_DIR")"
mkdir -p "$out"
git init -q "$RUNNER_TEMP/translated-pressure"
cd "$RUNNER_TEMP/translated-pressure"
git fetch --depth=1 --no-tags https://github.com/tommiehansen/VIctory-xmem.git ac940a656ca1c517e75b24cf733f05bb58fc570d
git checkout --detach FETCH_HEAD
test "$(git rev-parse HEAD)" = "ac940a656ca1c517e75b24cf733f05bb58fc570d"
git rev-parse HEAD > "$out/candidate.source.txt"
sha256sum crates/victory-shader/src/emit/{mod.rs,host.rs,scalar_pressure_tests.rs} > "$out/candidate.source.sha256"
rustc -Vv > "$out/toolchain.txt"
cargo test --locked --release -p victory-shader --lib --no-run --message-format=json > "$out/build.json"
exe="$(python -c 'import json,sys; xs=[x["executable"] for l in open(sys.argv[1]) if (x:=json.loads(l)).get("reason")=="compiler-artifact" and x.get("executable") and x.get("profile",{}).get("test") and x.get("target",{}).get("name")=="victory_shader"]; assert len(xs)==1,xs; print(xs[0])' "$out/build.json")"
cp "$exe" "$out/candidate.exe"
VICTORY_TEST_DISPATCH_TIMESTAMPS=1 "$out/candidate.exe" --exact emit::scalar_pressure_tests::b11_translated_record_pressure --ignored --nocapture --test-threads=1 2>&1 | tee "$out/pressure.warp.log"
grep -F 'B11_RECORD_ADAPTER physical=false' "$out/pressure.warp.log"
grep -F B11_RECORD_COMPLETE "$out/pressure.warp.log"
test "$(grep -c '^B11_RECORD_SAMPLE_EXACT ' "$out/pressure.warp.log")" = 192
test "$(grep -c '^B11_SHADER_GPU ' "$out/pressure.warp.log")" = 192
grep -F '1 passed; 0 failed' "$out/pressure.warp.log"
'@
& 'C:/Program Files/Git/bin/bash.exe' -lc $script
if ($LASTEXITCODE -ne 0) { throw "Windows translated pressure test failed: $LASTEXITCODE" }
