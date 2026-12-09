$ErrorActionPreference = 'Stop'
$script = @'
set -euo pipefail
out="$(cygpath -u "$CI_ARTIFACT_DIR")"
mkdir -p "$out"
git init -q "$RUNNER_TEMP/current-abi-screen-002"
cd "$RUNNER_TEMP/current-abi-screen-002"
git fetch --depth=2 --no-tags https://github.com/tommiehansen/VIctory-xmem.git 69984f3351d07c4b334f9be950391b71e5ade8cb
git -c core.autocrlf=false checkout --detach FETCH_HEAD
test "$(git rev-parse HEAD)" = "69984f3351d07c4b334f9be950391b71e5ade8cb"
git rev-parse HEAD > "$out/candidate.source.txt"
test "$(git hash-object crates/victory-shader/src/emit/lower.rs)" = "7e9d2f30c561fa46da933f3feff6b05ce2299ddb"
test "$(git hash-object validation/dev2-current-abi-screen.patch)" = "292a51cc09296fd1d94a8e07be0b0d0341d09e87"
sha256sum validation/dev2-current-abi-screen.patch > "$out/abi.patch.sha256"
git apply --check --unidiff-zero validation/dev2-current-abi-screen.patch
git apply --unidiff-zero validation/dev2-current-abi-screen.patch
git diff --check
test "$(git diff --name-only)" = "crates/victory-shader/src/emit/lower.rs"
sha256sum crates/victory-shader/src/emit/{lower.rs,wave64_tests.rs,host.rs} > "$out/candidate.source.sha256"
rustc -Vv > "$out/toolchain.txt"
cargo test --locked --release -p victory-shader --lib --no-run --message-format=json-render-diagnostics > "$out/build.json"
exe="$(python -c 'import json,sys; xs=[x["executable"] for l in open(sys.argv[1]) if (x:=json.loads(l)).get("reason")=="compiler-artifact" and x.get("executable") and x.get("profile",{}).get("test") and x.get("target",{}).get("name")=="victory_shader"]; assert len(xs)==1,xs; print(xs[0])' "$out/build.json")"
cp "$exe" "$out/candidate.exe"
"$exe" --list | tr -d '\r' > "$out/test-list.txt"
name=emit::lower::tests::dev2_current_abi_pair_and_dynamic_screen
grep -Fx "$name: test" "$out/test-list.txt"
export VICTORY_WARP=1 VICTORY_D3D12_WARP=1
"$exe" --exact "$name" --nocapture --test-threads=1 2>&1 | tee "$out/lds.warp.log"
grep -F '1 passed; 0 failed' "$out/lds.warp.log"
grep -F 'DEV2_ABI_SCREEN_COMPLETE cases=4' "$out/lds.warp.log"
'@
& 'C:/Program Files/Git/bin/bash.exe' -lc $script
if ($LASTEXITCODE -ne 0) { throw "Current ABI screen failed: $LASTEXITCODE" }
