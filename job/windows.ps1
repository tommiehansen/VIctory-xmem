$ErrorActionPreference = 'Stop'
$script = @'
set -euo pipefail
out="$(cygpath -u "$CI_ARTIFACT_DIR")"
mkdir -p "$out"
git init -q "$RUNNER_TEMP/lds-s4-production"
cd "$RUNNER_TEMP/lds-s4-production"
git fetch --depth=2 --no-tags https://github.com/tommiehansen/VIctory-xmem.git 949b13b5b6ca79ff0530d6c5742566b451d1ce02
git checkout --detach FETCH_HEAD
test "$(git rev-parse HEAD)" = "949b13b5b6ca79ff0530d6c5742566b451d1ce02"
git rev-parse HEAD > "$out/candidate.source.txt"
sha256sum crates/victory-shader/src/emit/{lower.rs,wave64_tests.rs,host.rs} > "$out/candidate.source.sha256"
rustc -Vv > "$out/toolchain.txt"
cargo test --locked --release -p victory-shader --lib --no-run --message-format=json-render-diagnostics > "$out/build.json"
exe="$(python -c 'import json,sys; xs=[x["executable"] for l in open(sys.argv[1]) if (x:=json.loads(l)).get("reason")=="compiler-artifact" and x.get("executable") and x.get("profile",{}).get("test") and x.get("target",{}).get("name")=="victory_shader"]; assert len(xs)==1,xs; print(xs[0])' "$out/build.json")"
cp "$exe" "$out/candidate.exe"
"$exe" --list | tr -d '\r' > "$out/test-list.txt"
name=emit::wave64_tests::dev2_s4_closed_lds_xor_exact
grep -Fx "$name: test" "$out/test-list.txt"
grep -Fx "emit::wave64_tests::dev2_s4_closed_lds_xor_timing: test" "$out/test-list.txt"
export VICTORY_WARP=1 VICTORY_D3D12_WARP=1
"$exe" --exact "$name" --nocapture --test-threads=1 2>&1 | tee "$out/lds.warp.log"
grep -F '1 passed; 0 failed' "$out/lds.warp.log"
grep -E 'DEV2_S4_VALIDATION_ONLY variants=3 dispatches=0|DEV2_S4_CLOSED_LDS_EXACT variants=[1-9][0-9]* dispatches=[1-9][0-9]* words=[1-9][0-9]* max_wave=' "$out/lds.warp.log"
'@
& 'C:/Program Files/Git/bin/bash.exe' -lc $script
if ($LASTEXITCODE -ne 0) { throw "Closed LDS exact execution failed: $LASTEXITCODE" }
