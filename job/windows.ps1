$ErrorActionPreference = 'Stop'
$env:QUEUE_JOB = Join-Path $env:GITHUB_WORKSPACE 'job'
$script = @'
set -euo pipefail
out="$(cygpath -u "$CI_ARTIFACT_DIR")"
job="$(cygpath -u "$QUEUE_JOB")"
mkdir -p "$out"
for arm in base candidate; do
  if [[ "$arm" == base ]]; then pin=f31bd1a5dbca386a3a3bb755f040b56abc4d49ac; else pin=8037c982b7c621c0f8cd2ec35ea9c92a8a7e5ca9; fi
  git init -q "$RUNNER_TEMP/dev2-wrapper-$arm"
  cd "$RUNNER_TEMP/dev2-wrapper-$arm"
  git fetch --depth=1 --no-tags https://github.com/tommiehansen/VIctory-xmem.git "$pin"
  git checkout --detach FETCH_HEAD
  test "$(git rev-parse HEAD)" = "$pin"
  git rev-parse HEAD > "$out/$arm.source.txt"
  sha256sum crates/victory-gpu/src/{texture.rs,resource.rs,host.rs} > "$out/$arm.source.sha256"
  python "$job/inject-wrapper.py" . "$arm" "$job/wrapper.rs"
  if [[ "$arm" == candidate ]]; then python "$job/inject-detile.py" crates/victory-gpu/src/gpudetile.rs; fi
  git diff > "$out/$arm.fixture.patch"
  rustc -Vv > "$out/$arm.toolchain.txt"
  cargo check --locked -p victory-gpu
  cargo check --locked -p victory-gpu --features diagnostics
  cargo test --locked --release -p victory-gpu --lib --no-run --message-format=json > "$out/$arm.build.json"
  exe="$(python -c 'import json,sys; xs=[x["executable"] for l in open(sys.argv[1]) if (x:=json.loads(l)).get("reason")=="compiler-artifact" and x.get("executable") and x.get("profile",{}).get("test") and x.get("target",{}).get("name")=="victory_gpu"]; assert len(xs)==1,xs; print(xs[0])' "$out/$arm.build.json")"
  cp "$exe" "$out/$arm.exe"
  VICTORY_D3D12_WARP=1 VICTORY_GPU_DETILE=1 VICTORY_GPU_DETILE_REUSE=1 "$out/$arm.exe" --exact texture::b10_wrapper_qualification::b10_detile_wrapper_mixed --ignored --nocapture --test-threads=1 > "$out/$arm.warp.log"
  grep -q 'DEV2_WRAPPER mixed .*activated=0 physical=false' "$out/$arm.warp.log"
  grep -q 'DEV2_WRAPPER fallback .*activated=0 physical=false' "$out/$arm.warp.log"
  VICTORY_D3D12_WARP=1 VICTORY_GPU_DETILE=1 VICTORY_GPU_DETILE_REUSE=1 "$out/$arm.exe" --exact texture::b10_wrapper_qualification::b10_detile_wrapper_phase_diagnostic --ignored --nocapture --test-threads=1 > "$out/$arm.phase.warp.log"
  grep -q DEV2_PHASE_PROBE_COMPLETE "$out/$arm.phase.warp.log"
  if [[ "$arm" == candidate ]]; then
    VICTORY_D3D12_WARP=1 VICTORY_GPU_DETILE_REUSE=1 "$out/$arm.exe" --exact gpudetile::tests::gpudetile_idle_pool_concurrent_retirement --ignored --nocapture --test-threads=1 > "$out/$arm.pool.warp.log"
    grep -q GPU_DETILE_MIXED_IDLE_EXPIRY "$out/$arm.pool.warp.log"
    "$out/$arm.exe" --exact gpudetile::gpu_detile_snapshot_stream_exact --nocapture --test-threads=1 > "$out/$arm.stream.log"
    grep -F 'GPU_DETILE_STREAM_COPY_EXACT cases=16' "$out/$arm.stream.log"
    "$out/$arm.exe" --exact gpudetile::gpu_detile_parallel_cold_copy_exact --nocapture --test-threads=1 > "$out/$arm.parallel-copy.log"
    grep -F 'GPU_DETILE_PARALLEL_COPY_EXACT cases=12' "$out/$arm.parallel-copy.log"
  fi
  if [[ "$arm" == candidate ]]; then
    DEV2_DETILE_EXPORT="$(cygpath -w "$out/detile.dxbc")" "$out/$arm.exe" --exact gpudetile::dev2_detile_export --nocapture > "$out/export.log"
    test -s "$out/detile.dxbc"
    grep -q 'DEV2_DETILE_EXPORT exact source' "$out/export.log"
  fi
done
'@
& 'C:/Program Files/Git/bin/bash.exe' -lc $script
if ($LASTEXITCODE -ne 0) { throw "Windows export failed: $LASTEXITCODE" }
