$ErrorActionPreference = 'Stop'
$script = @'
set -euo pipefail
out="$(cygpath -u "$CI_ARTIFACT_DIR")"
mkdir -p "$out"
export VICTORY_WARP=1 VICTORY_D3D12_WARP=1
unset DEV2_PRESSURE_AMD
export CARGO_TARGET_DIR="$(cygpath -u "$RUNNER_TEMP")/dependent-record-target"
pin=9b9ab33cedca51190b3a3d2d5ac325ce545ecb87
dir="$(cygpath -u "$RUNNER_TEMP")/dependent-record-source"
git init -q "$dir"
git -C "$dir" config core.autocrlf false
git -C "$dir" fetch --no-tags --depth=1 https://github.com/tommiehansen/VIctory-xmem.git "$pin"
git -C "$dir" checkout --detach FETCH_HEAD
test "$(git -C "$dir" rev-parse HEAD)" = "$pin"
test "$(git -C "$dir" rev-parse HEAD:crates/victory-shader/src/emit/raw_load_tests.rs)" = e58f7ac7970a0563ac5d373bfe0ed3014fc52ad3
(cd "$dir"; git rev-parse HEAD | tr -d '\r' > "$out/diagnostic.source"; sha256sum crates/victory-shader/src/emit/raw_load_tests.rs > "$out/source.sha256")
status=0
(cd "$dir"; cargo test --locked --release -p victory-shader --features host --lib --no-run --message-format=json > "$out/diagnostic.build.json") || status=$?
python -c 'import json,sys; [print(x.get("message",{}).get("rendered") or "") for l in open(sys.argv[1],encoding="utf-8") if (x:=json.loads(l)).get("reason")=="compiler-message"]' "$out/diagnostic.build.json"
test "$status" -eq 0
exe="$(python -c 'import json,sys; xs=[x["executable"] for l in open(sys.argv[1],encoding="utf-8") if (x:=json.loads(l)).get("reason")=="compiler-artifact" and x.get("executable") and x.get("profile",{}).get("test") and x.get("target",{}).get("name")=="victory_shader"]; assert len(xs)==1,xs; print(xs[0])' "$out/diagnostic.build.json")"
cp "$exe" "$out/diagnostic.exe"
"$out/diagnostic.exe" --exact emit::raw_load_tests::dependent_record_chain_diagnostic --ignored --nocapture --test-threads=1 | tee "$out/diagnostic.warp.log"
grep -q 'DEPENDENT_RECORD_EXACT 3840' "$out/diagnostic.warp.log"
grep -q 'test result: ok. 1 passed; 0 failed' "$out/diagnostic.warp.log"
rustc -Vv > "$out/toolchain.txt"
'@
& 'C:/Program Files/Git/bin/bash.exe' -lc $script
if ($LASTEXITCODE -ne 0) { throw "Windows export failed: $LASTEXITCODE" }
