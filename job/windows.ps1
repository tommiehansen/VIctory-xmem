$ErrorActionPreference = 'Stop'
foreach ($path in @('scripts/windows-compiler-cache.py', 'scripts/windows-export-manifest.py')) {
	if (!(Test-Path -LiteralPath $path -PathType Leaf)) { throw "missing export helper: $path" }
}
$script = @'
set -euo pipefail
out="$(cygpath -u "$CI_ARTIFACT_DIR")"
mkdir -p "$out"
export VICTORY_WARP=1 VICTORY_D3D12_WARP=1 VICTORY_D3D12_DEBUG=1
pin=e21272782646e3b46702b26b1b21b692478e107a
dir="$(cygpath -u "$RUNNER_TEMP")/bounded-xor"
git init -q "$dir"
git -C "$dir" config core.autocrlf false
git -C "$dir" fetch --no-tags --depth=1 https://github.com/tommiehansen/VIctory-xmem.git "$pin"
git -C "$dir" checkout --detach FETCH_HEAD
test "$(git -C "$dir" rev-parse HEAD)" = "$pin"
test "$(git -C "$dir" hash-object crates/victory-shader/src/emit/valu_tests.rs)" = 0989c929a8f2dd02af0a1810ad2772e3173994cc
test "$(git -C "$dir" hash-object crates/victory-shader/src/emit/bitcode/opt.rs)" = 5113995fdf85948880a3061d98d03283a3aefac4
test "$(git -C "$dir" hash-object crates/victory-shader/src/emit/bitcode.rs)" = 36bf3a495b42ad803e1888f745fd3d7e5a4e7389
test "$(git -C "$dir" hash-object crates/victory-shader/src/emit/host.rs)" = 73a91265e8aa97a62a526304dec2b5dc82ca1735
test "$(git -C "$dir" hash-object patches/vkd3d.patch)" = 55dabd3b27f7d476a128cb4bb44b6b576a60d4c8
test "$(git -C "$dir" hash-object patches/vkd3d.dxil-spirv.patch)" = a7c9753167af577a984585e9850362fb28fbc2db
(cd "$dir"; git rev-parse HEAD | tr -d '\r' > "$out/diagnostic.source"; sha256sum crates/victory-shader/src/emit/valu_tests.rs crates/victory-shader/src/emit/bitcode/opt.rs crates/victory-shader/src/emit/bitcode.rs crates/victory-shader/src/emit/host.rs patches/vkd3d.patch patches/vkd3d.dxil-spirv.patch > "$out/source.sha256")
status=0
(cd "$dir"; cargo test --locked --release -p victory-shader --features diagnostics --lib --no-run --message-format=json > "$out/diagnostic.build.json") || status=$?
python -c 'import json,sys; [print(x.get("message",{}).get("rendered") or "") for l in open(sys.argv[1],encoding="utf-8") if (x:=json.loads(l)).get("reason")=="compiler-message"]' "$out/diagnostic.build.json"
test "$status" -eq 0
exe="$(python -c 'import json,sys; xs=[x["executable"] for l in open(sys.argv[1]) if (x:=json.loads(l)).get("reason")=="compiler-artifact" and x.get("executable") and x.get("profile",{}).get("test") and x.get("target",{}).get("name")=="victory_shader"]; assert len(xs)==1,xs; print(xs[0])' "$out/diagnostic.build.json")"
cp "$exe" "$out/diagnostic.exe"
"$out/diagnostic.exe" u32_range_xor --nocapture --test-threads=1 | tee "$out/source.warp.log"
grep -q 'test result: ok. 2 passed; 0 failed' "$out/source.warp.log"
"$out/diagnostic.exe" --exact emit::valu_tests::bounded_xor_decoded_paired --ignored --nocapture --test-threads=1 | tee "$out/timed.warp.log"
if grep -Fq 'XOR_WARP_CAPABILITY shape=cross-lane required=32 maximum=4 native_required=true' "$out/timed.warp.log"; then
    [[ $(grep -c 'XOR_WARP_CAPABILITY' "$out/timed.warp.log") -eq 1 ]]
    grep -Fq 'XOR_TIMED_EXACT warp=true samples=64 exact_words=32768 groups=16' "$out/timed.warp.log"
    [[ $(grep -c 'XOR_TIMED_SAMPLE warp=true' "$out/timed.warp.log") -eq 64 ]]
else
    grep -Fq 'XOR_TIMED_EXACT warp=true samples=72 exact_words=36864 groups=16' "$out/timed.warp.log"
    [[ $(grep -c 'XOR_TIMED_SAMPLE warp=true' "$out/timed.warp.log") -eq 72 ]]
fi
grep -Fq 'XOR_ACTIVATION shape=mask changed=true' "$out/timed.warp.log"
grep -Fq 'XOR_ACTIVATION shape=min changed=true' "$out/timed.warp.log"
[[ $(grep -c 'XOR_ACTIVATION' "$out/timed.warp.log") -eq 9 ]]
grep -q 'test result: ok. 1 passed; 0 failed' "$out/timed.warp.log"
rustc -Vv > "$out/toolchain.txt"
'@
& 'C:/Program Files/Git/bin/bash.exe' -lc $script
if ($LASTEXITCODE -ne 0) { throw "Windows export failed: $LASTEXITCODE" }
