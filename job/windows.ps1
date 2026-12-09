$ErrorActionPreference = 'Stop'
$script = @'
set -euo pipefail
out="$(cygpath -u "$CI_ARTIFACT_DIR")"
mkdir -p "$out"
git init -q "$RUNNER_TEMP/dev2-753-native-oob"
cd "$RUNNER_TEMP/dev2-753-native-oob"
git fetch --depth=2 --no-tags https://github.com/tommiehansen/VIctory-xmem.git 0645c0622f7afc27ad8a291be341887dbe7cb83f
git -c core.autocrlf=false checkout --detach FETCH_HEAD
test "$(git rev-parse HEAD)" = "0645c0622f7afc27ad8a291be341887dbe7cb83f"
git rev-parse HEAD > "$out/candidate.source.txt"
test "$(git hash-object crates/victory-shader/src/emit/lower.rs)" = "7e9d2f30c561fa46da933f3feff6b05ce2299ddb"
test "$(git hash-object validation/dev2-753-native-oob.patch)" = "bdb575ecbf1fadf3c945b3ce28f64c7a4d73d058"
sha256sum validation/dev2-753-native-oob.patch > "$out/abi.patch.sha256"
git apply --check --unidiff-zero validation/dev2-753-native-oob.patch
git apply --unidiff-zero validation/dev2-753-native-oob.patch
git diff --check
test "$(git diff --name-only)" = "crates/victory-shader/src/emit/lower.rs"
sha256sum crates/victory-shader/src/emit/{lower.rs,wave64_tests.rs,host.rs} > "$out/candidate.source.sha256"
rustc -Vv > "$out/toolchain.txt"
cargo test --locked --release -p victory-shader --lib --no-run --message-format=json-render-diagnostics > "$out/build.json"
exe="$(python -c 'import json,sys; xs=[x["executable"] for l in open(sys.argv[1]) if (x:=json.loads(l)).get("reason")=="compiler-artifact" and x.get("executable") and x.get("profile",{}).get("test") and x.get("target",{}).get("name")=="victory_shader"]; assert len(xs)==1,xs; print(xs[0])' "$out/build.json")"
cp "$exe" "$out/candidate.exe"
"$exe" --list | tr -d '\r' > "$out/test-list.txt"
name=emit::lower::tests::dev2_753_native_partial_oob_contract
grep -Fx "$name: test" "$out/test-list.txt"
export VICTORY_WARP=1 VICTORY_D3D12_WARP=1
"$exe" --exact "$name" --nocapture --test-threads=1 2>&1 | tee "$out/lds.warp.log"
grep -F '1 passed; 0 failed' "$out/lds.warp.log"
grep -F 'DEV2_753_NATIVE_COMPLETE cases=216' "$out/lds.warp.log"
'@
& 'C:/Program Files/Git/bin/bash.exe' -lc $script
if ($LASTEXITCODE -ne 0) { throw "Native partial OOB contract failed: $LASTEXITCODE" }
