# PR #634: physical AMD production planner validation

Pinned **test-only** combined HWRT revision `d7bd1ba4f650b0000509c563627d63f551a2603b`, built on rt-7-reuse, #429/#452/#602/#633 and published #634 `4b35018`. The test uses the real production HWRT manager, shadow and scratch resources, grouping/flush calls and production counters. The test checks exact bytes, untouched guards, counters, activation and saved dispatches on each arm. It refuses software/non-AMD adapters and requires DXR 1.1.

Use physical AMD RDNA2/3/4 with hardware DXR, Windows native or the project's supported patched RADV/vkd3d-proton environment and Windows Rust toolchain. Do not set `VICTORY_D3D12_WARP=1`. Record adapter/device IDs, driver, runtime, operating system, CPU and GPU. Use a fresh checkout; do not merge these fixture-only changes into title production. Run in PowerShell (native Windows), or equivalent environment in Wine:

```powershell
git fetch https://github.com/tommiehansen/VIctory-xmem.git prc/hwrt-stack-634-production-20261205
git switch --detach d7bd1ba4f650b0000509c563627d63f551a2603b
Remove-Item Env:VICTORY_D3D12_WARP -ErrorAction SilentlyContinue
$env:VICTORY_GRAPH_PRODUCTION='1'
$env:VICTORY_HW_RT_SANITIZE_GRAPH='1'
$env:VICTORY_GRAPH_BLOCKS='8'
cargo test --locked -p victory-gpu --release --features diagnostics --lib sanitize_graph_native_exact_paired -- --ignored --nocapture --test-threads=1 2>&1 | Tee-Object -FilePath sanitize-amd.txt
if ($LASTEXITCODE -ne 0) { throw 'physical planner test failed' }
```

Expected 576 paired blocks (72 shapes x 8), 2,304 timed exact arms plus warmups. Retain the entire log. Verify vendor 0x1002, production=true, successful test and nonzero timestamp frequency; no skipped execution. Compare per-block medians of both arms separately for admitted and rejected cases, wall time, GPU timestamp and recording time, without adding these overlapping metrics. Report fallback overhead, absolute microseconds, and variance/wins; a synthetic gain is not a title FPS measurement. For actual gameplay, compare opt-in off/on at identical code, save, settings, driver, shader-cache warm-up, route, RT enabled, no framegen; at least four paired blocks; capture frame-time distribution and HWRT sanitize graph dispatch coverage. Do not claim a gameplay win from fixture results alone.

Hosted CI only compiles this optional fixture and tests refusal of WARP as physical AMD. Physical execution remains required and is not reported as complete.
