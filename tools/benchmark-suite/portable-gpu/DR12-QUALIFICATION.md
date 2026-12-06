# Independent DR XII qualification

This is an evidence validator, not a production implementation or performance result. Register each handover by exact PR head/base, production entry and reviewed fixture revision. Use the existing native and portable-GPU benchmark runners; add a targeted execution route once each actual production entry exists. Never substitute generic CPU/shader coverage for architecture qualification.

Export a bundle.json with independent byte oracles, raw outputs, production counters, lifecycle timings and final AMD ISA files. Run:

    python tools/benchmark-suite/portable-gpu/dr12_qualification.py /path/to/bundle.json --out /path/to/report.json

The Python contract defines the required fields. The regression fixtures are deliberately synthetic, not performance evidence. Pin the oracle independently; authenticate PR identity before/after execution, review actual instrumentation and retain all source manifests, logs and binaries. A complete bundle is evidence completeness, never an automatic profitability or promotion decision.

| Family | Required coverage |
|---|---|
| resource_abi | Static/dynamic, overlapping/copied descriptor rewrites, alias lifetime, dirty updates, refused fallback. Check generation and fence retirement, descriptors and allocation. |
| gpu_memory_architecture | Streaming, alias lifetime, dirty updates, eviction, RT pressure, fallback. Measure VRAM/GTT, traffic, lifetime and fragmentation. |
| render_graph | Compute, mesh, depth, RT, intervening hazards, fallback. Measure actual work, barriers, invocation counts and exact results. |
| combined | Streaming+RT, descriptor churn, memory pressure, fallback. Eight factorial arms (bits 0/1/2 = resource ABI/memory architecture/render graph) on one matched base. |

Each case has cold/warm runs, 4/8 mirrored blocks, two samples per arm per block, stable non-feature input/config, independent output and activation mask. Retain complete lifecycle preparation, recording, submit/wait and retire time; absolute medians, paired differences, dispersion and wins; actual traffic, synchronization, budget and residency counters. Final AMD ISA for Navi31/GFX1200/GFX1201 and host wave32/64 is a separate compiler matrix, not physical work or occupancy. If a target/stage is inapplicable, register the open gate explicitly instead of fabricating ISA. Hardware results must identify physical AMD device, driver and runtime; WARP/llvmpipe cannot qualify GPU timing.

## Integration gates

- #551: previous 16.4→16.4 FPS had 0 active binds/288894 fallbacks. Corrected RX7600M XT reports 57 active binds, 0 dirty fallbacks, 27.80→27.85 FPS; separate combined 135s test 6790→6688 MiB peak VRAM. Require actual alias binds, byte parity, view-first/dirty/private-shared transitions, format compatibility, cross-queue barriers and fence-retired descriptor lifetimes.
- #611: RX9060 XT RT-off rendered FPS 32.6→33.9, 35.6 with RECORD switches (#517, an issue not PR), with FSR/FG settings, not the native RT goal. RX9070 XT capped long-play report with 17000 MB budget, 15.9–16.3 GB card use and RAM rising ~20→29 GB before kernel OOM; no matched long RT-on baseline. No causal inference. Require 8/12/16 GiB budgets, dynamic budget changes, high RT BLAS/TLAS scratch + geometry + texture/record residency, fragmented allocation, copy refusal, eviction/reload, dirty generations, no stale descriptor, queue retirement, peak/steady-state memory and OOM/fault counters; matched same-save repeated long soak. Reject quality loss or simple cost displacement to GTT/RAM.
- #517: Strix Halo issue reports 26.2→28.7 FPS cutscene and 28.9→30.1 boat gameplay with three switches and nonnative render resolution. Preserve separate feature arms and partial-record correctness.

Linux RADV/vkd3d, native Vulkan and native Windows patched AMD UM are distinct runtimes. #601 binder requires patched UM. #606 generic ACO integration suspended after identical five-arm final stats/1861 static SGPR spills; only new spill-positive translated evidence can reopen it. No architecture owner or contributor branch changes.
