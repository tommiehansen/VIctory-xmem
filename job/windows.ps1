$ErrorActionPreference = 'Stop'
$script = @'
set -euo pipefail
out="$(cygpath -u "$CI_ARTIFACT_DIR")"
mkdir -p "$out"
git init -q "$RUNNER_TEMP/translated-pressure"
cd "$RUNNER_TEMP/translated-pressure"
git fetch --depth=1 --no-tags https://github.com/tommiehansen/VIctory-xmem.git f6b5f77d177096bea11efeeb22c9bdc4893c354f
git checkout --detach FETCH_HEAD
test "$(git rev-parse HEAD)" = "f6b5f77d177096bea11efeeb22c9bdc4893c354f"
git rev-parse HEAD > "$out/candidate.source.txt"
sha256sum crates/victory-shader/src/emit/{mod.rs,host.rs,wave64_tests.rs} > "$out/candidate.source.sha256"
rustc -Vv > "$out/toolchain.txt"
cargo test --locked --release -p victory-shader --lib --no-run --message-format=json > "$out/build.json"
exe="$(python -c 'import json,sys; xs=[x["executable"] for l in open(sys.argv[1]) if (x:=json.loads(l)).get("reason")=="compiler-artifact" and x.get("executable") and x.get("profile",{}).get("test") and x.get("target",{}).get("name")=="victory_shader"]; assert len(xs)==1,xs; print(xs[0])' "$out/build.json")"
cp "$exe" "$out/candidate.exe"
VICTORY_TEST_DISPATCH_TIMESTAMPS=1 "$out/candidate.exe" --exact emit::wave64_tests::b12_wave64_divergent_or --ignored --nocapture --test-threads=1 2>&1 | tee "$out/wave.lowering.log"
test "$(grep -Ec 'B12_WAVE_LOWERED (s_cbranch_execz|s_cbranch_scc0) native64=[0-9]+ split32=[0-9]+' "$out/wave.lowering.log")" = 2
grep -F 'B12_WAVE_COMPLETE physical=false exact_words=0' "$out/wave.lowering.log"
grep -F '1 passed; 0 failed' "$out/wave.lowering.log"
'@
& 'C:/Program Files/Git/bin/bash.exe' -lc $script
if ($LASTEXITCODE -ne 0) { throw "Windows wave64 census test failed: $LASTEXITCODE" }
