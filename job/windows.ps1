$ErrorActionPreference = 'Stop'
foreach ($path in @('scripts/windows-compiler-cache.py', 'scripts/windows-export-manifest.py')) {
	if (!(Test-Path -LiteralPath $path -PathType Leaf)) { throw "missing export helper: $path" }
}
$script = @'
set -euo pipefail
out="$(cygpath -u "$CI_ARTIFACT_DIR")"
mkdir -p "$out"
export VICTORY_WARP=1 VICTORY_D3D12_WARP=1
pin=17685de8df53fe429d22e96c6135f18a4b32838a
dir="$(cygpath -u "$RUNNER_TEMP")/uniform-m0-read"
git init -q "$dir"
git -C "$dir" config core.autocrlf false
git -C "$dir" fetch --no-tags --depth=1 https://github.com/tommiehansen/VIctory-xmem.git "$pin"
git -C "$dir" checkout --detach FETCH_HEAD
test "$(git -C "$dir" rev-parse HEAD)" = "$pin"
test "$(git -C "$dir" hash-object crates/victory-shader/src/emit/valu_tests.rs)" = 0579c82b8ecddca09e910c5a0046599a078433a0
test "$(git -C "$dir" hash-object crates/victory-shader/src/emit/lower.rs)" = 7e9d2f30c561fa46da933f3feff6b05ce2299ddb
test "$(git -C "$dir" hash-object patches/vkd3d.patch)" = 55dabd3b27f7d476a128cb4bb44b6b576a60d4c8
test "$(git -C "$dir" hash-object patches/vkd3d.dxil-spirv.patch)" = a7c9753167af577a984585e9850362fb28fbc2db
(cd "$dir"; git rev-parse HEAD | tr -d '\r' > "$out/diagnostic.source"; sha256sum crates/victory-shader/src/emit/valu_tests.rs crates/victory-shader/src/emit/lower.rs patches/vkd3d.patch patches/vkd3d.dxil-spirv.patch > "$out/source.sha256")
status=0
(cd "$dir"; cargo test --locked --release -p victory-shader --features diagnostics --lib --no-run --message-format=json > "$out/diagnostic.build.json") || status=$?
python -c 'import json,sys; [print(x.get("message",{}).get("rendered") or "") for l in open(sys.argv[1],encoding="utf-8") if (x:=json.loads(l)).get("reason")=="compiler-message"]' "$out/diagnostic.build.json"
test "$status" -eq 0
exe="$(python -c 'import json,sys; xs=[x["executable"] for l in open(sys.argv[1]) if (x:=json.loads(l)).get("reason")=="compiler-artifact" and x.get("executable") and x.get("profile",{}).get("test") and x.get("target",{}).get("name")=="victory_shader"]; assert len(xs)==1,xs; print(xs[0])' "$out/diagnostic.build.json")"
cp "$exe" "$out/diagnostic.exe"
"$out/diagnostic.exe" --exact emit::valu_tests::uniform_m0_relative_destination_exact --nocapture --test-threads=1 | tee "$out/diagnostic.warp.log"
for count in 1 7 8 9 32 33 64 128 129 252; do
  words=$((16*(count+1)))
  grep -Fq "M0_DEST_EXACT backend=warp count=$count cases=16 words=$words" "$out/diagnostic.warp.log"
done
[[ $(grep -c 'M0_DEST_EXACT backend=warp' "$out/diagnostic.warp.log") -eq 10 ]]
grep -q 'test result: ok. 1 passed; 0 failed' "$out/diagnostic.warp.log"
rustc -Vv > "$out/toolchain.txt"
'@
& 'C:/Program Files/Git/bin/bash.exe' -lc $script
if ($LASTEXITCODE -ne 0) { throw "Windows export failed: $LASTEXITCODE" }
