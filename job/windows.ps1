$ErrorActionPreference = 'Stop'
$script = @'
set -euo pipefail
out="$(cygpath -u "$CI_ARTIFACT_DIR")"
mkdir -p "$out"
export CARGO_TARGET_DIR="$(cygpath -u "$RUNNER_TEMP")/mesh-disabled-target"
for arm in baseline candidate; do
 case "$arm" in
 baseline) pin=dd69fb6a187d39b09285b1cee4f9192ea75dabf8;;
 candidate) pin=7eb708f2eb3c7651e630deaf219fdcb95a033cf3;;
 esac
 git init -q "$RUNNER_TEMP/mesh-disabled-$arm"
 cd "$RUNNER_TEMP/mesh-disabled-$arm"
 git fetch --depth=1 --no-tags https://github.com/tommiehansen/VIctory-xmem.git "$pin"
 git checkout --detach FETCH_HEAD
 test "$(git rev-parse HEAD)" = "$pin"
 git rev-parse HEAD > "$out/$arm.source.txt"
 sha256sum crates/victory-gpu/src/{host.rs,draw.rs,pipeline/host.rs} > "$out/$arm.source.sha256"
 cargo test --locked --release -p victory-gpu --features diagnostics --lib --no-run --message-format=json-render-diagnostics > "$out/$arm.build.json"
 exe="$(python -c 'import json,sys; xs=[x["executable"] for l in open(sys.argv[1]) if (x:=json.loads(l)).get("reason")=="compiler-artifact" and x.get("executable") and x.get("profile",{}).get("test") and x.get("target",{}).get("name")=="victory_gpu"]; assert len(xs)==1,xs; print(xs[0])' "$out/$arm.build.json")"
 cp "$exe" "$out/$arm.exe"
 "$out/$arm.exe" --list | tr -d '\r' > "$out/$arm.test-list.txt"
 grep -Fx 'pipeline::host::tests::b9_mesh_disabled_independent: test' "$out/$arm.test-list.txt"
done
rustc -Vv > "$out/toolchain.txt"
# Compile the precise test source on the SDK host; export only shader bytes.
python - "$out" <<'PY'
import re,sys,pathlib
p=pathlib.Path('crates/victory-gpu/src/pipeline/host.rs').read_text()
s=p.split('pub(crate) fn b9_mesh_query_fixture()',1)[1].split('let (root,blob)',1)[0]
ms=re.search(r'r#"([\s\S]*?)"#,"ms_6_5"',s)[1]
ps=re.search(r'const PS: &str = "([^"]+)"',p)[1]
for name,src in [('mesh',ms),('pixel',ps)]:
 pathlib.Path(sys.argv[1],name+'.hlsl').write_text(src)
PY
dxc="$(find '/c/Program Files (x86)/Windows Kits/10/bin' -ipath '*/x64/dxc.exe' | sort -V | tail -1)"
test -f "$dxc"
"$dxc" -nologo -T ms_6_5 -E main -Fo "$out/mesh.dxil" "$out/mesh.hlsl"
"$dxc" -nologo -T ps_6_5 -E main -Fo "$out/pixel.dxil" "$out/pixel.hlsl"
sha256sum "$out"/{mesh,pixel}.{hlsl,dxil} > "$out/mesh-fixture.sha256"
export DEV2_MESH_MS_DXIL="$(cygpath -w "$out/mesh.dxil")"
export DEV2_MESH_PS_DXIL="$(cygpath -w "$out/pixel.dxil")"

export VICTORY_D3D12_WARP=1 VICTORY_MESH_TIMESTAMPS=0
for arm in baseline candidate; do
 "$out/$arm.exe" --exact pipeline::host::tests::b9_mesh_disabled_independent --ignored --nocapture --test-threads=1 2>&1 | tee "$out/$arm.log"
 grep -F '1 passed; 0 failed' "$out/$arm.log"
 test "$(grep -c 'B9_DISABLED_AB_EXACT' "$out/$arm.log")" = 16
done
'@
& 'C:/Program Files/Git/bin/bash.exe' -lc $script
if ($LASTEXITCODE -ne 0) { throw "Windows disabled mesh review failed: $LASTEXITCODE" }
