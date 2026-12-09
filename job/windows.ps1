$ErrorActionPreference = 'Stop'
$script = @'
set -euo pipefail
out="$(cygpath -u "$CI_ARTIFACT_DIR")"
draft="$PWD/job/same-binary.json"
adapter="$PWD/job/inject-same-binary.py"
timestamp_patch="$PWD/job/gpu-timestamps.py"
mkdir -p "$out"
export VICTORY_D3D12_WARP=1
export CARGO_TARGET_DIR="$(cygpath -u "${CARGO_TARGET_DIR:-$RUNNER_TEMP/clear-target}")"
pin=141fdf56c3092953dd1537f573b1960f7fe6b77a
dir="$(cygpath -u "$RUNNER_TEMP")/clear-same-binary"
git init -q "$dir"
git -C "$dir" config core.autocrlf false
git -C "$dir" fetch --no-tags --depth=1 https://github.com/tommiehansen/VIctory-xmem.git "$pin"
git -C "$dir" checkout --detach FETCH_HEAD
test "$(git -C "$dir" rev-parse HEAD)" = "$pin"
(cd "$dir"; git rev-parse HEAD | tr -d '\r' > "$out/diagnostic.source"; sha256sum crates/victory-gpu/src/{host,resource,list}.rs > "$out/original.sha256")
python "$adapter" "$dir" "$draft" "$timestamp_patch"
(cd "$dir"; sha256sum crates/victory-gpu/src/{host,resource}.rs crates/victory-gpu/src/host/stamps.rs > "$out/injected.sha256")
status=0
(cd "$dir"; cargo test --locked --release -p victory-gpu --features diagnostics --lib --no-run --message-format=json > "$out/diagnostic.build.json") || status=$?
python -c 'import json,sys; [print(x.get("message",{}).get("rendered") or "") for l in open(sys.argv[1],encoding="utf-8") if (x:=json.loads(l)).get("reason")=="compiler-message"]' "$out/diagnostic.build.json"
test "$status" -eq 0
exe="$(python -c 'import json,sys; xs=[x["executable"] for l in open(sys.argv[1]) if (x:=json.loads(l)).get("reason")=="compiler-artifact" and x.get("executable") and x.get("profile",{}).get("test") and x.get("target",{}).get("name")=="victory_gpu"]; assert len(xs)==1,xs; print(xs[0])' "$out/diagnostic.build.json")"
cp "$exe" "$out/diagnostic.exe"
"$out/diagnostic.exe" dev838_same_binary_array_clear --nocapture --test-threads=1 | tee "$out/diagnostic.warp.log"
test "$(grep -c 'ARRAY_SAME_EXACT pair=' "$out/diagnostic.warp.log")" -eq 256
test "$(grep -c 'ARRAY_SAME_PRIOR pair=' "$out/diagnostic.warp.log")" -eq 64
grep -q 'ARRAY_ADAPTER .*physical=false' "$out/diagnostic.warp.log"
python "$PWD/job/verify-raw.py" "$out/diagnostic.warp.log" | tee "$out/diagnostic.identity.log"
rustc -Vv > "$out/toolchain.txt"
sha256sum "$draft" "$adapter" "$timestamp_patch" "$PWD/job/verify-raw.py" > "$out/fixture.sha256"
'@
& 'C:/Program Files/Git/bin/bash.exe' -lc $script
if ($LASTEXITCODE -ne 0) { throw "Windows export failed: $LASTEXITCODE" }
