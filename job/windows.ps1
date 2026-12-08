$ErrorActionPreference = 'Stop'
$script = @'
set -euo pipefail
out="$(cygpath -u "$CI_ARTIFACT_DIR")"
mkdir -p "$out"
git init -q "$RUNNER_TEMP/mesh-hook-review"
cd "$RUNNER_TEMP/mesh-hook-review"
git fetch --depth=1 --no-tags https://github.com/tommiehansen/VIctory-xmem.git 5dd028b98d37968048bdc6b31c30165f8212e441
git checkout --detach FETCH_HEAD
test "$(git rev-parse HEAD)" = "5dd028b98d37968048bdc6b31c30165f8212e441"
git rev-parse HEAD > "$out/candidate.source.txt"
sha256sum crates/victory-gpu/src/{host.rs,host/mesh_stamps.rs,draw.rs,pipeline/host.rs} > "$out/candidate.source.sha256"
rustc -Vv > "$out/toolchain.txt"
cargo check --locked -p victory-gpu 2>&1 | tee "$out/normal-check.log"
cargo check --locked -p victory-gpu --features diagnostics 2>&1 | tee "$out/diag-check.log"
cargo test --locked --release -p victory-gpu --features diagnostics --lib --no-run --message-format=json > "$out/build.json"
exe="$(python -c 'import json,sys; xs=[x["executable"] for l in open(sys.argv[1]) if (x:=json.loads(l)).get("reason")=="compiler-artifact" and x.get("executable") and x.get("profile",{}).get("test") and x.get("target",{}).get("name")=="victory_gpu"]; assert len(xs)==1,xs; print(xs[0])' "$out/build.json")"
cp "$exe" "$out/candidate.exe"
export VICTORY_D3D12_WARP=1 VICTORY_MESH_TIMESTAMPS=1
for test in b9_mesh_query_pool_actual_fence b9_mesh_query_actual_dispatches b9_mesh_host_occurrence_hooks b9_mesh_production_hook_dispatches; do
  "$out/candidate.exe" --exact "host::mesh_stamps::tests::$test" --ignored --nocapture --test-threads=1 2>&1 | tee "$out/$test.log"
  grep -F '1 passed; 0 failed' "$out/$test.log"
done
grep -F B9_MESH_NATIVE_QUERY_EXACT "$out/b9_mesh_query_pool_actual_fence.log"
grep -F B9_MESH_DISPATCH_EXACT "$out/b9_mesh_query_actual_dispatches.log"
grep -F B9_MESH_HOST_HOOKS_EXACT "$out/b9_mesh_host_occurrence_hooks.log"
grep -F B9_MESH_PRODUCTION_HOOK_DISPATCH_EXACT "$out/b9_mesh_production_hook_dispatches.log"
VICTORY_MESH_TIMESTAMPS=0 "$out/candidate.exe" --exact host::mesh_stamps::tests::b9_mesh_host_disabled_hooks --ignored --nocapture --test-threads=1 2>&1 | tee "$out/disabled.log"
grep -F B9_MESH_DISABLED_EXACT "$out/disabled.log"
'@
& 'C:/Program Files/Git/bin/bash.exe' -lc $script
if ($LASTEXITCODE -ne 0) { throw "Windows diagnostic review failed: $LASTEXITCODE" }
