$ErrorActionPreference = 'Stop'
$script = @'
set -euo pipefail
out="$(cygpath -u "$CI_ARTIFACT_DIR")"
mkdir -p "$out"
git init -q "$RUNNER_TEMP/direct-record-runtime"
cd "$RUNNER_TEMP/direct-record-runtime"
git fetch --depth=1 --no-tags https://github.com/tommiehansen/VIctory-xmem.git fa72514d874d3a2dcdab67dcbfbec83b0e3fa59a
git checkout --detach FETCH_HEAD
test "$(git rev-parse HEAD)" = "fa72514d874d3a2dcdab67dcbfbec83b0e3fa59a"
git rev-parse HEAD > "$out/candidate.source.txt"
sha256sum crates/victory-shader/src/emit/{mod.rs,host.rs,lower.rs,shader.rs,waterfall_tests.rs} crates/victory-shader/src/resource.rs > "$out/candidate.source.sha256"
rustc -Vv > "$out/toolchain.txt"
cargo test --locked --release -p victory-shader --lib --no-run --message-format=json > "$out/build.json"
exe="$(python -c 'import json,sys; xs=[x["executable"] for l in open(sys.argv[1]) if (x:=json.loads(l)).get("reason")=="compiler-artifact" and x.get("executable") and x.get("profile",{}).get("test") and x.get("target",{}).get("name")=="victory_shader"]; assert len(xs)==1,xs; print(xs[0])' "$out/build.json")"
cp "$exe" "$out/candidate.exe"
"$out/candidate.exe" --exact emit::waterfall_tests::direct_record_runtime_warp_control --ignored --nocapture --test-threads=1 2>&1 | tee "$out/runtime.warp.log"
grep -F 'DIRECT_RECORD_RUNTIME_COMPLETE direct=false warp=true cells=10 lanes=320' "$out/runtime.warp.log"
test "$(grep -c 'DIRECT_RECORD_RUNTIME_CELL .*direct=false warp=true lanes=32 exact=true' "$out/runtime.warp.log")" = 10
grep -F '1 passed; 0 failed' "$out/runtime.warp.log"
'@
& 'C:/Program Files/Git/bin/bash.exe' -lc $script
if ($LASTEXITCODE -ne 0) { throw "Windows direct record control failed: $LASTEXITCODE" }
