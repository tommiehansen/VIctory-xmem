$ErrorActionPreference = 'Stop'
$PSNativeCommandUseErrorActionPreference = $true
$script = @'
set -euo pipefail
out="$(cygpath -u "$CI_ARTIFACT_DIR")"
mkdir -p "$out"
export CARGO_TARGET_DIR="$(cygpath -u "${CARGO_TARGET_DIR:-$RUNNER_TEMP/sgm-index-raster-target}")"
pin=20ec1dd5824a653572d76e67a3f4a3dc360061a7
dir="$(cygpath -u "$RUNNER_TEMP")/sgm-index-raster-source"
git init -q "$dir"
git -C "$dir" config core.autocrlf false
git -C "$dir" fetch --no-tags --depth=1 https://github.com/tommiehansen/VIctory-xmem.git "$pin"
git -C "$dir" checkout --detach FETCH_HEAD
test "$(git -C "$dir" rev-parse HEAD)" = "$pin"
test "$(git -C "$dir" hash-object crates/victory-gpu/src/draw.rs)" = 44a89e517feb89ee9bc5843b843853c84ffbca9b
test "$(git -C "$dir" hash-object crates/victory-gpu/src/pipeline.rs)" = 12f1a2534fae7ef063a6385e7a6725689f588e5c
test "$(git -C "$dir" hash-object crates/victory-gpu/src/pipeline/make.rs)" = 82a6d3c993ff960213be1146852aeef612891216
test "$(git -C "$dir" hash-object crates/victory-gpu/src/um.rs)" = fd1ef5bd481813d2ee41efc99c444ba4396baed5
test "$(git -C "$dir" hash-object crates/victory-gpu/src/um/lazy.rs)" = 4a78c8580c852d16f553d1c574c3f070af937987
(cd "$dir"; git rev-parse HEAD | tr -d '\r' > "$out/source.txt"; sha256sum crates/victory-gpu/src/draw.rs crates/victory-gpu/src/pipeline.rs crates/victory-gpu/src/pipeline/make.rs crates/victory-gpu/src/um.rs crates/victory-gpu/src/um/lazy.rs > "$out/source.sha256"; rustc -Vv > "$out/toolchain.txt")
status=0
(cd "$dir"; cargo test --locked --release -p victory-gpu --features diagnostics --lib --no-run --message-format=json > "$out/build.json") || status=$?
python -c 'import json,sys; [print(x.get("message",{}).get("rendered") or "") for l in open(sys.argv[1],encoding="utf-8") if (x:=json.loads(l)).get("reason")=="compiler-message"]' "$out/build.json"
test "$status" -eq 0
exe="$(python -c 'import json,sys; xs=[x["executable"] for l in open(sys.argv[1]) if (x:=json.loads(l)).get("reason")=="compiler-artifact" and x.get("executable") and x.get("profile",{}).get("test") and x.get("target",{}).get("name")=="victory_gpu"]; assert len(xs)==1,xs; print(xs[0])' "$out/build.json")"
cp "$exe" "$out/gpu-tests.exe"
"$out/gpu-tests.exe" --list > "$out/tests.txt"
grep -Fx 'um::tests::sgm_index_demand_helper_exact: test' "$out/tests.txt"
grep -Fx 'um::tests::sgm_index_demand_raster_exact: test' "$out/tests.txt"
grep -Fx 'um::tests::sgm_index_demand_indirect_raster_exact: test' "$out/tests.txt"
grep -Fx 'draw::bounded_index_demand_range_is_exact_or_full: test' "$out/tests.txt"
"$out/gpu-tests.exe" --exact draw::bounded_index_demand_range_is_exact_or_full --nocapture --test-threads=1 2>&1 | tee "$out/index-range.log"
grep -F '1 passed; 0 failed' "$out/index-range.log"
sha256sum "$out/gpu-tests.exe" | awk '{print $1}' > "$out/exe.sha256"
'@
& 'C:/Program Files/Git/bin/bash.exe' -lc $script
if ($LASTEXITCODE -ne 0) { throw "Windows export failed: $LASTEXITCODE" }
