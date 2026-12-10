$ErrorActionPreference = 'Stop'
foreach ($path in @('scripts/windows-compiler-cache.py', 'scripts/windows-export-manifest.py')) {
	if (!(Test-Path -LiteralPath $path -PathType Leaf)) { throw "missing export helper: $path" }
}
$script = @'
set -euo pipefail
out="$(cygpath -u "$CI_ARTIFACT_DIR")"
mkdir -p "$out"
export VICTORY_WARP=1 VICTORY_D3D12_WARP=1 VICTORY_D3D12_DEBUG=1
pin=176fb3eaeefbb46247b87b098f73e785d553577b
dir="$(cygpath -u "$RUNNER_TEMP")/uniform-m0-dest"
git init -q "$dir"
git -C "$dir" config core.autocrlf false
git -C "$dir" fetch --no-tags --depth=1 https://github.com/tommiehansen/VIctory-xmem.git "$pin"
git -C "$dir" checkout --detach FETCH_HEAD
test "$(git -C "$dir" rev-parse HEAD)" = "$pin"
test "$(git -C "$dir" hash-object crates/victory-shader/src/emit/valu_tests.rs)" = 958ad66c180f463f51de4b09d3ebb78855bc8e56
test "$(git -C "$dir" hash-object crates/victory-shader/src/emit/host.rs)" = 73a91265e8aa97a62a526304dec2b5dc82ca1735
test "$(git -C "$dir" hash-object crates/victory-shader/src/emit/lower.rs)" = 920bf76de7bd8e5726cdabb854cca16770aa8dc7
test "$(git -C "$dir" hash-object patches/vkd3d.patch)" = 55dabd3b27f7d476a128cb4bb44b6b576a60d4c8
test "$(git -C "$dir" hash-object patches/vkd3d.dxil-spirv.patch)" = a7c9753167af577a984585e9850362fb28fbc2db
(cd "$dir"; git rev-parse HEAD | tr -d '\r' > "$out/diagnostic.source"; sha256sum crates/victory-shader/src/emit/host.rs crates/victory-shader/src/emit/valu_tests.rs crates/victory-shader/src/emit/lower.rs patches/vkd3d.patch patches/vkd3d.dxil-spirv.patch > "$out/source.sha256")
status=0
(cd "$dir"; cargo test --locked --release -p victory-shader --features diagnostics --lib --no-run --message-format=json > "$out/diagnostic.build.json") || status=$?
python -c 'import json,sys; [print(x.get("message",{}).get("rendered") or "") for l in open(sys.argv[1],encoding="utf-8") if (x:=json.loads(l)).get("reason")=="compiler-message"]' "$out/diagnostic.build.json"
test "$status" -eq 0
exe="$(python -c 'import json,sys; xs=[x["executable"] for l in open(sys.argv[1]) if (x:=json.loads(l)).get("reason")=="compiler-artifact" and x.get("executable") and x.get("profile",{}).get("test") and x.get("target",{}).get("name")=="victory_shader"]; assert len(xs)==1,xs; print(xs[0])' "$out/diagnostic.build.json")"
cp "$exe" "$out/diagnostic.exe"
"$out/diagnostic.exe" --exact emit::valu_tests::uniform_m0_relative_destination_exact --nocapture --test-threads=1 | tee "$out/diagnostic.warp.log"
[[ $(grep -c 'M0_DEST_EXACT backend=warp' "$out/diagnostic.warp.log") -eq 10 ]]
grep -q 'test result: ok. 1 passed; 0 failed' "$out/diagnostic.warp.log"
"$out/diagnostic.exe" --exact emit::valu_tests::uniform_m0_relative_destination_guarded_paired_exact --nocapture --test-threads=1 | tee "$out/guarded.warp.log"
[[ $(grep -c 'M0_DEST_GUARDED_EXACT backend=warp' "$out/guarded.warp.log") -eq 20 ]]
grep -q 'test result: ok. 1 passed; 0 failed' "$out/guarded.warp.log"
"$out/diagnostic.exe" --exact emit::valu_tests::uniform_m0_relative_destination_paired_timed --ignored --nocapture --test-threads=1 | tee "$out/timed.warp.log"
grep -Fq 'M0_DEST_TIMED_EXACT warp=true samples=320 exact_words=163840 groups=16' "$out/timed.warp.log"
[[ $(grep -c 'M0_DEST_TIMED_SAMPLE warp=true' "$out/timed.warp.log") -eq 320 ]]
[[ $(grep -c 'M0_DEST_ACTIVATION' "$out/timed.warp.log") -eq 40 ]]
grep -q 'test result: ok. 1 passed; 0 failed' "$out/timed.warp.log"
rustc -Vv > "$out/toolchain.txt"
'@
& 'C:/Program Files/Git/bin/bash.exe' -lc $script
if ($LASTEXITCODE -ne 0) { throw "Windows export failed: $LASTEXITCODE" }
