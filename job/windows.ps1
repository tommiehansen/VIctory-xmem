$ErrorActionPreference = 'Stop'
$script = @'
set -euo pipefail
out="$(cygpath -u "$CI_ARTIFACT_DIR")"
mkdir -p "$out"
git init -q "$RUNNER_TEMP/direct-source-shapes"
cd "$RUNNER_TEMP/direct-source-shapes"
git fetch --depth=1 --no-tags https://github.com/tommiehansen/VIctory-xmem.git f638e455856955e93f59a25fac8b66c3588aaf98
git checkout --detach FETCH_HEAD
test "$(git rev-parse HEAD)" = "f638e455856955e93f59a25fac8b66c3588aaf98"
git rev-parse HEAD > "$out/candidate.source.txt"
sha256sum crates/victory-gpu/src/{host/place.rs,list.rs,resource.rs,shadow.rs} > "$out/candidate.source.sha256"
rustc -Vv > "$out/toolchain.txt"
cargo test --locked --release -p victory-gpu --lib --no-run --message-format=json > "$out/build.json"
exe="$(python -c 'import json,sys; xs=[x["executable"] for l in open(sys.argv[1]) if (x:=json.loads(l)).get("reason")=="compiler-artifact" and x.get("executable") and x.get("profile",{}).get("test") and x.get("target",{}).get("name")=="victory_gpu"]; assert len(xs)==1,xs; print(xs[0])' "$out/build.json")"
cp "$exe" "$out/candidate.exe"
"$out/candidate.exe" --list | tr -d '\r' > "$out/test-list.txt"
for name in resource::direct_source_profiled_shapes host::place::tests::direct_texture_source_admission host::place::b10_direct_source_physical_shapes; do
  grep -Fx "$name: test" "$out/test-list.txt" || { echo "missing registered test: $name" >&2; exit 1; }
done
for name in resource::direct_source_profiled_shapes host::place::tests::direct_texture_source_admission; do
  "$out/candidate.exe" --exact "$name" --nocapture --test-threads=1 2>&1 | tee "$out/${name##*::}.log"
  grep -F '1 passed; 0 failed' "$out/${name##*::}.log"
done
VICTORY_D3D12_WARP=1 "$out/candidate.exe" --exact host::place::b10_direct_source_physical_shapes --ignored --nocapture --test-threads=1 2>&1 | tee "$out/direct-source.warp.log"
grep -F 'physical=false' "$out/direct-source.warp.log"
test "$(grep -c 'B10_PROFILED_SHAPE seed=' "$out/direct-source.warp.log")" = 144
test "$(grep -c 'B10_PROFILED_SHAPE seed=.*activated=true exact=1' "$out/direct-source.warp.log")" = 32
grep -F '1 passed; 0 failed' "$out/direct-source.warp.log"
'@
& 'C:/Program Files/Git/bin/bash.exe' -lc $script
if ($LASTEXITCODE -ne 0) { throw "Windows direct source shapes test failed: $LASTEXITCODE" }
