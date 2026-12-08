$ErrorActionPreference = 'Stop'
$script = @'
set -euo pipefail
out="$(cygpath -u "$CI_ARTIFACT_DIR")"
mkdir -p "$out"
git init -q "$RUNNER_TEMP/mesh-hook-review"
cd "$RUNNER_TEMP/mesh-hook-review"
git fetch --depth=1 --no-tags https://github.com/tommiehansen/VIctory-xmem.git e97eaf79280b2118d76d0ba29127398ed67db0d3
git checkout --detach FETCH_HEAD
test "$(git rev-parse HEAD)" = "e97eaf79280b2118d76d0ba29127398ed67db0d3"
git rev-parse HEAD > "$out/candidate.source.txt"
sha256sum crates/victory-gpu/src/{host.rs,host/mesh_stamps.rs,draw.rs,pipeline/host.rs} > "$out/candidate.source.sha256"
rustc -Vv > "$out/toolchain.txt"
cargo check --locked -p victory-gpu 2>&1 | tee "$out/normal-check.log"
cargo check --locked -p victory-gpu --features diagnostics 2>&1 | tee "$out/diag-check.log"
cargo test --locked --release -p victory-gpu --features diagnostics --lib --no-run --message-format=json > "$out/build.json"
exe="$(python -c 'import json,sys; xs=[x["executable"] for l in open(sys.argv[1]) if (x:=json.loads(l)).get("reason")=="compiler-artifact" and x.get("executable") and x.get("profile",{}).get("test") and x.get("target",{}).get("name")=="victory_gpu"]; assert len(xs)==1,xs; print(xs[0])' "$out/build.json")"
cp "$exe" "$out/candidate.exe"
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
export VICTORY_D3D12_WARP=1 VICTORY_MESH_TIMESTAMPS=1
"$out/candidate.exe" --list | tr -d '\r' > "$out/test-list.txt"
for test in b9_mesh_query_pool_actual_fence b9_mesh_query_actual_dispatches b9_mesh_host_occurrence_hooks b9_mesh_production_hook_dispatches b9_mesh_recovered_fence_hooks b9_mesh_host_disabled_hooks; do
  grep -Fx "host::mesh_stamps::tests::$test: test" "$out/test-list.txt"
done
for name in host::dr20_fence_oracle::failed_event_registration_must_not_reach_retirement host::dr20_fence_oracle::completion_interval_excludes_removed_sentinel; do
  grep -Fx "$name: test" "$out/test-list.txt"
  "$out/candidate.exe" --exact "$name" --nocapture --test-threads=1 2>&1 | tee "$out/${name##*::}.log"
  grep -F '1 passed; 0 failed' "$out/${name##*::}.log"
done
for test in b9_mesh_query_pool_actual_fence b9_mesh_query_actual_dispatches b9_mesh_host_occurrence_hooks b9_mesh_production_hook_dispatches b9_mesh_recovered_fence_hooks; do
  "$out/candidate.exe" --exact "host::mesh_stamps::tests::$test" --ignored --nocapture --test-threads=1 2>&1 | tee "$out/$test.log"
  grep -F '1 passed; 0 failed' "$out/$test.log"
done
grep -F B9_MESH_NATIVE_QUERY_EXACT "$out/b9_mesh_query_pool_actual_fence.log"
grep -F B9_MESH_DISPATCH_EXACT "$out/b9_mesh_query_actual_dispatches.log"
grep -F B9_MESH_HOST_HOOKS_EXACT "$out/b9_mesh_host_occurrence_hooks.log"
grep -F B9_MESH_PRODUCTION_HOOK_DISPATCH_EXACT "$out/b9_mesh_production_hook_dispatches.log"
VICTORY_MESH_TIMESTAMPS=0 "$out/candidate.exe" --exact host::mesh_stamps::tests::b9_mesh_host_disabled_hooks --ignored --nocapture --test-threads=1 2>&1 | tee "$out/disabled.log"
grep -F B9_MESH_DISABLED_EXACT "$out/disabled.log"
grep -F "B9_MESH_RECOVERED_FENCE_EXACT groups=24 samples=1 released=1" "$out/b9_mesh_recovered_fence_hooks.log"
grep -F "DR20_FENCE_FALLBACK actual pending fence" "$out/b9_mesh_recovered_fence_hooks.log"
grep -F "1 passed; 0 failed" "$out/disabled.log"
'@
& 'C:/Program Files/Git/bin/bash.exe' -lc $script
if ($LASTEXITCODE -ne 0) { throw "Windows diagnostic review failed: $LASTEXITCODE" }
