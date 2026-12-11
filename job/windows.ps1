$ErrorActionPreference = 'Stop'
$script = @'
set -euo pipefail
out="$(cygpath -u "$CI_ARTIFACT_DIR")"
mkdir -p "$out"
export VICTORY_WARP=1 VICTORY_D3D12_WARP=1
pin=ee5ec2c578868c0b1794fb2a84041fb5105b45fe
dir="$(cygpath -u "$RUNNER_TEMP")/immutable-send-timed"
git init -q "$dir"
git -C "$dir" config core.autocrlf false
git -C "$dir" fetch --no-tags --depth=1 https://github.com/tommiehansen/VIctory-xmem.git "$pin"
git -C "$dir" checkout --detach FETCH_HEAD
test "$(git -C "$dir" rev-parse HEAD | tr -d '\r')" = "$pin"
test "$(git -C "$dir" hash-object crates/victory-gpu/src/host/send.rs | tr -d '\r')" = 4a97271da2db89d3bf0cb2d02c51da279bdd701a
(cd "$dir"; git rev-parse HEAD | tr -d '\r' > "$out/diagnostic.source"; sha256sum crates/victory-gpu/src/host/send.rs > "$out/source.sha256")
status=0
(cd "$dir"; cargo test --locked --release -p victory-gpu --features diagnostics --lib --no-run --message-format=json > "$out/diagnostic.build.json") || status=$?
python -c 'import json,sys; [print(x.get("message",{}).get("rendered") or "") for l in open(sys.argv[1],encoding="utf-8") if (x:=json.loads(l)).get("reason")=="compiler-message"]' "$out/diagnostic.build.json"
test "$status" -eq 0
exe="$(python -c 'import json,sys; xs=[x["executable"] for l in open(sys.argv[1]) if (x:=json.loads(l)).get("reason")=="compiler-artifact" and x.get("executable") and x.get("profile",{}).get("test") and x.get("target",{}).get("name")=="victory_gpu"]; assert len(xs)==1,xs; print(xs[0])' "$out/diagnostic.build.json")"
cp "$exe" "$out/diagnostic.exe"
for mode in off copy compare; do
  VICTORY_IMMUTABLE_SEND_REUSE="$mode" "$out/diagnostic.exe" --exact host::send::immutable_send_tests::immutable_send_reuse_timed --ignored --nocapture --test-threads=1 | tee "$out/timed-$mode.warp.log"
  test "$(grep -c 'SEND_TIMED arm=' "$out/timed-$mode.warp.log")" -eq 192
  grep -Fq "SEND_TIMED_COMPLETE arm=$mode samples=192 bytes=106954752" "$out/timed-$mode.warp.log"
  grep -q 'test result: ok. 1 passed; 0 failed' "$out/timed-$mode.warp.log"
done
rustc -Vv > "$out/toolchain.txt"
'@
& 'C:/Program Files/Git/bin/bash.exe' -lc $script
if ($LASTEXITCODE -ne 0) { throw "Windows export failed: $LASTEXITCODE" }
