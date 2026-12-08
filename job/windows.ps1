$ErrorActionPreference = 'Stop'
$script = @'
set -euo pipefail
out="$(cygpath -u "$CI_ARTIFACT_DIR")"
mkdir -p "$out"
git init -q "$RUNNER_TEMP/algorithm-census"
cd "$RUNNER_TEMP/algorithm-census"
git fetch --depth=1 --no-tags https://github.com/tommiehansen/VIctory-xmem.git 74a8e1ba2532673e7b8e637b46538ee014a76019
git checkout --detach FETCH_HEAD
test "$(git rev-parse HEAD)" = "74a8e1ba2532673e7b8e637b46538ee014a76019"
git rev-parse HEAD > "$out/candidate.source.txt"
sha256sum crates/victory-shader/src/emit/{mod.rs,lower.rs,counted.rs} > "$out/candidate.source.sha256"
rustc -Vv > "$out/toolchain.txt"
cargo test --locked --release -p victory-shader --lib --no-run --message-format=json > "$out/build.json"
exe="$(python -c 'import json,sys; xs=[x["executable"] for l in open(sys.argv[1]) if (x:=json.loads(l)).get("reason")=="compiler-artifact" and x.get("executable") and x.get("profile",{}).get("test") and x.get("target",{}).get("name")=="victory_shader"]; assert len(xs)==1,xs; print(xs[0])' "$out/build.json")"
cp "$exe" "$out/candidate.exe"
"$out/candidate.exe" --list | tr -d '\r' > "$out/test-list.txt"
name=emit::counted::algorithm_census_real_ir_controls
grep -Fx "$name: test" "$out/test-list.txt"
"$out/candidate.exe" --exact "$name" --nocapture --test-threads=1 2>&1 | tee "$out/detector-controls.log"
grep -F 'B13_DETECTOR_CONTROLS_PASS cases=5' "$out/detector-controls.log"
grep -F '1 passed; 0 failed' "$out/detector-controls.log"
'@
& 'C:/Program Files/Git/bin/bash.exe' -lc $script
if ($LASTEXITCODE -ne 0) { throw "Windows algorithm census test failed: $LASTEXITCODE" }
