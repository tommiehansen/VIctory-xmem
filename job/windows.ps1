$ErrorActionPreference = 'Stop'
$script = @'
set -euo pipefail
out="$(cygpath -u "$CI_ARTIFACT_DIR")"
mkdir -p "$out"
export CARGO_TARGET_DIR="$(cygpath -u "${CARGO_TARGET_DIR:-$RUNNER_TEMP/fingerprint-target}")"
pin=9230254a5a833d10e7a88326f6e3f527301fb281
dir="$(cygpath -u "$RUNNER_TEMP")/fingerprint-preclear"
git init -q "$dir"
git -C "$dir" config core.autocrlf false
git -C "$dir" fetch --no-tags --depth=1 https://github.com/tommiehansen/VIctory-xmem.git "$pin"
git -C "$dir" checkout --detach FETCH_HEAD
test "$(git -C "$dir" rev-parse HEAD)" = "$pin"
(cd "$dir"; git rev-parse HEAD | tr -d '\r' > "$out/diagnostic.source"; sha256sum crates/victory-gpu/src/{host,texture,safecopy}.rs > "$out/source.sha256")
status=0
(cd "$dir"; cargo test --locked --release -p victory-gpu --features diagnostics --lib --no-run --message-format=json > "$out/diagnostic.build.json") || status=$?
python -c 'import json,sys; [print(x.get("message",{}).get("rendered") or "") for l in open(sys.argv[1],encoding="utf-8") if (x:=json.loads(l)).get("reason")=="compiler-message"]' "$out/diagnostic.build.json"
test "$status" -eq 0
exe="$(python -c 'import json,sys; xs=[x["executable"] for l in open(sys.argv[1]) if (x:=json.loads(l)).get("reason")=="compiler-artifact" and x.get("executable") and x.get("profile",{}).get("test") and x.get("target",{}).get("name")=="victory_gpu"]; assert len(xs)==1,xs; print(xs[0])' "$out/diagnostic.build.json")"
cp "$exe" "$out/diagnostic.exe"
"$out/diagnostic.exe" fingerprint_scratch_preclear_diagnostic --ignored --nocapture --test-threads=1 | tee "$out/diagnostic.windows.log"
test "$(grep -c 'FINGERPRINT_TIMING seed=' "$out/diagnostic.windows.log")" -eq 288
grep -q 'FINGERPRINT_EXACT 480 backend=safecopy' "$out/diagnostic.windows.log"
rustc -Vv > "$out/toolchain.txt"
'@
& 'C:/Program Files/Git/bin/bash.exe' -lc $script
if ($LASTEXITCODE -ne 0) { throw "Windows export failed: $LASTEXITCODE" }
