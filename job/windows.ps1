$ErrorActionPreference = 'Stop'
$PSNativeCommandUseErrorActionPreference = $true
$script = @'
set -euo pipefail
out="$(cygpath -u "$CI_ARTIFACT_DIR")"
mkdir -p "$out"
export CARGO_TARGET_DIR="$(cygpath -u "${CARGO_TARGET_DIR:-$RUNNER_TEMP/ci-shared-target}")"
pin=61e7de9f523d8fe854e3f7d1929e72710eeff7e2
dir="$(cygpath -u "$RUNNER_TEMP")/sgm-lossless-compression-explore-source"
git init -q "$dir"
git -C "$dir" config core.autocrlf false
git -C "$dir" fetch --no-tags --depth=1 https://github.com/tommiehansen/VIctory-xmem.git "$pin"
git -C "$dir" checkout --detach FETCH_HEAD
test "$(git -C "$dir" rev-parse HEAD)" = "$pin"
test "$(git -C "$dir" hash-object crates/victory-gpu/src/compression.rs)" = b7ffe344ccae22d14ab3b0e50cf10695cc2488f7
test "$(git -C "$dir" hash-object crates/victory-gpu/src/host/send.rs)" = 97306769e4a396e36a5cf059555715314d7dc3f9
(cd "$dir"; git rev-parse HEAD | tr -d '\r' > "$out/source.txt"; sha256sum crates/victory-gpu/src/compression.rs crates/victory-gpu/src/host/send.rs > "$out/source.sha256"; rustc -Vv > "$out/toolchain.txt")

# Fast release-only build for exploratory RX 9060 XT AB comparison
status=0
(cd "$dir"; cargo test --locked --release -p victory-gpu --features diagnostics --lib --no-run --message-format=json > "$out/build.json") || status=$?
python -c 'import json,sys; [print(x.get("message",{}).get("rendered") or "") for l in open(sys.argv[1],encoding="utf-8") if (x:=json.loads(l)).get("reason")=="compiler-message"]' "$out/build.json"
test "$status" -eq 0
exe="$(python -c 'import json,sys; xs=[x["executable"] for l in open(sys.argv[1]) if (x:=json.loads(l)).get("reason")=="compiler-artifact" and x.get("executable") and x.get("profile",{}).get("test") and x.get("target",{}).get("name")=="victory_gpu"]; assert len(xs)==1,xs; print(xs[0])' "$out/build.json")"
cp "$exe" "$out/gpu-tests.exe"
"$out/gpu-tests.exe" --list > "$out/tests.txt"
"$out/gpu-tests.exe" --exact compression::tests::avx2_matches_scalar_minmax_and_pack_for8_for16 --nocapture --test-threads=1 2>&1 | tee "$out/avx2.log"
grep -F '1 passed; 0 failed' "$out/avx2.log"
grep -Fx 'compression::tests::sgm5_explore_breakdown_and_variants: test' "$out/tests.txt"
sha256sum "$out/gpu-tests.exe" | awk '{print $1}' > "$out/exe.sha256"
'@
& 'C:/Program Files/Git/bin/bash.exe' -lc $script
if ($LASTEXITCODE -ne 0) { throw "Windows export failed: $LASTEXITCODE" }
