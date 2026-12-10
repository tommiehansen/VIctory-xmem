$ErrorActionPreference = 'Stop'
$script = @'
set -euo pipefail
out="$(cygpath -u "$CI_ARTIFACT_DIR")"
mkdir -p "$out"
git init -q "$RUNNER_TEMP/mesh-packed-cull"
cd "$RUNNER_TEMP/mesh-packed-cull"
git fetch --depth=1 --no-tags https://github.com/tommiehansen/VIctory-xmem.git a1463dea2494d8d69e77bc7c7a3df66bc301ead6
git checkout --detach FETCH_HEAD
test "$(git rev-parse HEAD)" = "a1463dea2494d8d69e77bc7c7a3df66bc301ead6"
git rev-parse HEAD > "$out/candidate.source.txt"
sha256sum crates/victory-shader/src/emit/{mod.rs,host.rs,lower.rs} > "$out/candidate.source.sha256"
rustc -Vv > "$out/toolchain.txt"
cargo test --locked --release -p victory-shader --lib --no-run --message-format=json > "$out/build.json"
exe="$(python -c 'import json,sys; xs=[x["executable"] for l in open(sys.argv[1]) if (x:=json.loads(l)).get("reason")=="compiler-artifact" and x.get("executable") and x.get("profile",{}).get("test") and x.get("target",{}).get("name")=="victory_shader"]; assert len(xs)==1,xs; print(xs[0])' "$out/build.json")"
cp "$exe" "$out/candidate.exe"
"$out/candidate.exe" --exact emit::tests::mesh_packed_cull_warp --ignored --nocapture --test-threads=1 2>&1 | tee "$out/mesh.warp.log"
grep -F '1 passed; 0 failed' "$out/mesh.warp.log"
if grep -F 'MESH_CULL_WARP_UNSUPPORTED' "$out/mesh.warp.log"; then
    echo WARP_MESH_TIER_UNSUPPORTED | tee "$out/warp-status.txt"
else
    grep -F 'MESH_CULL_EXACT_COMPLETE warp=true cells=24 pixels=6144' "$out/mesh.warp.log"
    test "$(grep -c 'MESH_CULL_EXACT vertices=.*warp=true pixels=256' "$out/mesh.warp.log")" = 24
    echo WARP_MESH_EXACT_PASS | tee "$out/warp-status.txt"
fi
'@
& 'C:/Program Files/Git/bin/bash.exe' -lc $script
if ($LASTEXITCODE -ne 0) { throw "Windows mesh packed cull validation failed: $LASTEXITCODE" }
