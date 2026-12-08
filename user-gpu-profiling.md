# User GPU profiling — GTA VI compatibility projects
Collected 2026-12-08. Research reference only; not a new benchmark or a release qualification.

## Scope and evidence rules

Discovery: [PortWatch tracker](https://github.com/4lwayz/portwatch-vi/blob/main/data/tracker.json) (blob `5d935d02115fd33a3dc460fadf809b44214d8ce1`, updated 10:22 UTC) and [community/Lab data](https://github.com/4lwayz/portwatch-vi/blob/main/data/community.json) (blob `4693386f424a9905faeeadad64441d95da8cc49e`, updated 12:53 UTC). The union of 45 effort entries, 30 candidates and 53 Lab builds contains 113 unique GitHub repositories. README access was attempted for all 113; 77 returned content and 36 were unavailable or failed. The 1,017 ignored records were screened by tracker exclusion metadata, not individually opened. Targeted GitHub issue searches hit secondary rate limiting; direct issue/document retrieval and public search supplied the additional sources below. This is a curated verified-source collection, not an exhaustive audit of every issue/comment in every fork. Repositories discovered through linked reports are also included. No unavailable repository was reconstructed or circumvented.

Retain only quantitative reports with hardware and test context plus useful bottleneck evidence, controlled comparisons, or profiler counters. Exclude anonymous FPS tables, unmeasured optimization claims, leaderboard estimates, generic crash reports and unsupported extrapolation. Deduplicate related reports. Evidence is self-reported by external testers: original captures were not independently rerun. README blob identifiers identify the exact retrieved content; they are not necessarily commit SHAs.

**Metric discipline:** GPU hardware timestamp intervals, busy-engine accounting, CPU waiting for GPU, CPU preparation, present-to-present time and displayed FPS are different metrics. Concurrent timestamp intervals cannot be added to obtain critical-path time. Static compiler counters are not elapsed GPU time. Generated frames do not count as rendered frames. Comparisons across builds, scenes, vendors, settings or quality profiles are not controlled A/B unless explicitly stated.

## A. Direct GPU execution and shader profiling

### A01 — RDNA4 RGP: resolution-independent dispatch latency
**Origin:** lobomfz/VIctory-xmem; [issue #14](https://github.com/lobomfz/VIctory-xmem/issues/14), grykom and follow-ups. RX 9070 16 GB (gfx1201), Ryzen 7 7800X3D, 32 GB, PCIe 5.0 x16, CachyOS, Wine 11.23, Mesa 26.3.1, diagnostic build ca97da2, Series X profile, scripted cell scene.

| Output resolution (2/3 internal scale) | Render FPS | Frame time |
|---|---:|---:|
| 3840×2160 | 23.9 | 41.7 ms |
| 2560×1440 | 30.7 | 32.4 ms |
| 1920×1080 | 34.0 | 29.3 ms |

1080p RGP capture: 4.35% GPU idle; graphics queue only. 12,873 events: 4,147 dispatches, 2,963 indirect mesh draws, 1,819 barriers, 1,269 indirect dispatches, 1,060 mesh draws, 547 image copies, 488 draws. Barrier intervals occupy 0.12% of the GPU frame. Wave occupancy typically 25–40%; examples: four-wave mesh 42.5 µs, two mesh waves plus one pixel wave 33.3 µs, 59-wave compute 23.9 µs, 66 mesh waves 27.8 µs. A concurrent block of ~170 small dispatches has individual intervals 0.9–2.1 ms but spans only ~2.1 ms in total. GRBM graphics/fetch 98–99%, memory controller 4–10%; 167→131 W at ~3.05 GHz as resolution decreases. Memory allocation 9,628 MB RAM / 2,279 MB VRAM.

**Implication:** investigate dependent loads, small dispatch latency, wave residency and resource placement; do not assume aggregate memory bandwidth is saturated. All-VRAM allocation was unsuccessful. Resolution fit is descriptive, not proof of cause. This is one detailed capture, not a population-wide conclusion.

### A02 — RDNA4 ray-tracing walker and builder intervals
**Origin:** lobomfz/VIctory-xmem; [issue #591](https://github.com/lobomfz/VIctory-xmem/issues/591), luisaugustz. RX 9070 XT 16 GB, Ryzen 7 5800X, Linux/RADV 26.3.1; b581f7e plus multiple PRs. 4K output, FSR 4 Performance, ~1080p internal. Roughly 50 runs; city measurements 200 s, spawn 60 s.

City baseline 16.4 FPS (10 runs, range 15.5–16.7); HW node test 18.1 FPS, HUD GPU time ~50→38 ms. RT off 23.0 FPS (different rendering workload, not equivalent optimization). RT timestamp instrumentation: traversal/walker shaders 10–11 ms across 16 dispatches; builder ~6 ms across 280 dispatches (~21 µs each); bursts of 500–8,000 builder dispatches roughly every 20th frame. Report notes instrumentation overhead, so ratios are more reliable than absolute timings. Aggregate title CPU core-time/frame ~222→224 ms for RT on/off; GPU busy ~85% both. VRAM-first experiment: 15.5 FPS across five runs, GPU time 67–75 ms; BVH allocation class also produced a GPU fault.

**Implication:** characterize many-small-builder-dispatch and traversal workloads separately. Route HWRT findings to the HWRT owner; no parallel duplicate ownership. Several other PRs showed no change beyond ~0.5 FPS noise.

### A03 — RDNA3.5 scalar-register spills
**Origin:** [VIctory-xmem issue #537](https://github.com/lobomfz/VIctory-xmem/issues/537), ChainedTears; original analysis script in [ChainedTears/VIctory-xmem, strix-halo](https://github.com/ChainedTears/VIctory-xmem/blob/strix-halo/tools/strix/shaderstats.py). Radeon 8060S, patched RADV main, cache-off 60 s profiling with RADV shader statistics.

| Stage | Shaders | Shaders with SGPR spill |
|---|---:|---:|
| Compute | 2,512 | 921 |
| Pixel | 2,113 | 874 |
| Mesh | 1,722 | 221 |

~350 compute shaders exceed 50k instructions. One ~61.9k-instruction case reports 308 scalar registers before allocation and ~4,400 scalar spills into VGPR lanes. An ~80k-instruction compute case contains 12,771 lane read/write instructions (~16%). Disabling reuse or LICM did not yield improvement in the reported tests.

**Implication:** native resource ABI and scalar live-range reduction are credible profiling targets. Track SGPR spills, lane moves, occupancy and actual GPU time on gfx1200/gfx1201. These are compiler counters, not a measured frame-time saving.

### A04 — NVIDIA GPU Trace: compute, mesh and dependent memory reads
**Origin:** [dfmbrollins/victory-linux-nvidia, README](https://github.com/dfmbrollins/victory-linux-nvidia/blob/main/README.md), blob `734cf6bc0b689d728ad6a3b42b00a3f676f0d4eb`. RTX 5070 12 GB, Ryzen 5 7600X, Arch, city, RT off.

Reported ~40 ms of timed GPU work: compute 19.5 ms, mesh 17 ms. Mesh accounts for 82% of shader RAM reads; average 3.4 of 48 warp slots occupied, ~250 MB/frame PCIe reads. In a within-run placement experiment, ~200 MB of static read-only data moved to VRAM reduced GPU time by 2.6 ms (reported SE 0.13 ms); writable-data experiment produced Xid 109. Wide-load lowering reportedly saved 2–4 ms in two sessions. A decal defragmentation replacement reduced its measured GPU interval from ~10 ms to near zero, with reported frame time 54–55→45–48 ms and GPU reference checking. Storing mesh outputs at definition reportedly lowered those passes' GPU cost ~10%. Another bus-related change reduced 3.2 ms with mechanism not established.

**Implication:** examine bandwidth-independent memory latency and defragmentation/mesh work separately, enforce coherency. NVIDIA-specific observations are hypotheses for AMD, not evidence that the same gains transfer.

### A05 — NVIDIA Linux: small compute dispatch distribution
**Origin:** [kc01-8/LINUX-NVIDIA-VI issue #1](https://github.com/kc01-8/LINUX-NVIDIA-VI/issues/1) and [README](https://github.com/kc01-8/LINUX-NVIDIA-VI/blob/main/README.md), blob `ecdb66b770265d864574d4c8f1cfce144cf27124`. RTX 3080 Ti 12 GB, Linux, VKD3D.

Dec 1, 4K output/1440p rendered DLSS Quality, FG off: SMs 90–100% busy, memory bandwidth 6–17%, PCIe <2 GB/s, no throttling. Per-pipeline meter 89.5 ms in 1,156 bindings / 1,070 pipelines; largest pipeline 4.9 ms. Removing sampled-mark atomic: 7–9→9–11 FPS, one run each.

Dec 2, 1440p DLSS Performance, 300 s tests: queue busy 93–97%, kernel activity 85–89%, memory bus 7–8%; ~9,000 compute dispatches/frame. 90% under 20 µs, accounting for 55% of compute time. ~2,900 dispatches of ~0.6 µs, attributed tentatively to clamps, alongside ~4,500 indirect calls. Indirect batching 17.8→19.6 FPS in one run each, picture not checked. Prior replay 56–61 ms spread across 1,082 pipelines, layer passes <2 ms.

**Implication:** prioritize representative small-dispatch workloads and batching correctness. No single dominant pipeline; no validated optimization from one unmatched comparison.

### A06 — RDNA3 D3D12: per-pass meter and placement
**Origin:** [luannzin/port-gellhorn, RESEARCH.md](https://github.com/luannzin/port-gellhorn/blob/main/RESEARCH.md), blob `e6761e9e83d80a38c90579327fb15592eceead46`. RX 7600 8 GB, Xeon E5-2680 v4, 16 GB RAM, Windows 10, PCIe 3 x8, Series S.

In-game run 10, title GPU commands 62.9 ms/frame: 3,185 dispatches 31.7 ms; 4,569 indirect draws/dispatches 23.3 ms; mesh 3.4 ms; draws 2.3 ms; alias copies 1.6 ms. Across 1,317 work types, largest individual pipeline 3.3 ms, second 3.1 ms, temporal resolve 2.2 ms; top 35 ~30 ms. Run 4: GPU 87–91% busy, ~70 ms/frame, VRAM at 96% of 6.9 GB budget; CPU submit 72.6 ms.

Replay used 8.6–9.5 GB against ~7 GB budget; three compute passes took 57–71 ms each when buffers exceeded VRAM budget versus ~1.5 ms with system-memory buffers. Replay is explicitly unrepresentative when over budget. Another placement test reports GPU interval 33.7→30.9 ms but CPU submit 19→27–30 ms; end-to-end did not improve.

**Implication:** pressure/placement can dominate individual passes even when shader code is identical. Require resident working-set verification and complete frame accounting before crediting a GPU optimization.

### A07 — RTX 4070 Super: matched profile measurements
**Origin:** [lennix1337/butucas-build, README](https://github.com/lennix1337/butucas-build/blob/main/README.md), blob `b597f41d1501b6fb7286c3eb646876616a90c787`. RTX 4070 Super 12 GB, Ryzen 7 9800X3D, 32 GB, Windows 11; static street, DLSS Performance, FG off, PresentMon/SM counters.

| Profile | Frames / duration | p50 | p95 | p99 | GPU measurement |
|---|---|---:|---:|---:|---|
| Series S | 1,491 / 25 s | 16.67 ms | 18.66 ms | 23.17 ms | 14.33 ms mean GPU busy; 90.7% SM |
| Series X, 4K | 712 / 20 s | 27.55 ms | 32.01 ms | 33.53 ms | 95.5% SM; 25.3 ms timed commands + 3.2 ms DLSS |

CPU busy p50/p95 16.35/18.13 and 27.24/31.75 ms respectively. 60 s camera-spin run, 2,877 frames: p50 22.5→20.3 ms, p95 39.2→34.0 ms after a bundled build change. Profile comparison changes quality/workload; do not use as an equivalent-work optimization.

**Implication:** test both fixed overhead and workload scaling, report CPU/GPU busy separately from frame latency.

### A08 — RTX 2060: renderer placement tradeoff and shader lowering
**Origin:** [AirKyzzZ/VIctory-Turing, TURING.md](https://github.com/AirKyzzZ/VIctory-Turing/blob/main/TURING.md), blob `540b953fd4650532368176a08a38ed4949b714fb`. RTX 2060 6 GB, driver 566.14, Ryzen 5 2600X, 16 GB, Windows 10, Series S, DLSS Performance. ~71 ms title GPU passes; 95–100% busy, ~97 W at full clocks; CPU prepare 52–61 ms.

Renderer-port constants mode saved ~1 GB RAM but GPU time was 133 ms versus 77 ms off. Sequential shader changes reported GPU time 78.4→74.8→71.0 ms (legacy multiplication handling, then wide loads).

**Implication:** avoiding CPU copies or reducing RAM can increase GPU latency substantially; isolate wide-load effects and validate low-VRAM pressure. No direct extrapolation from Turing to RDNA4.

### A09 — Hydra: replay vs live frame timing
**Origin:** [ToLIManl/VIctory-Hydra, BENCHMARK_LOG.md](https://github.com/ToLIManl/VIctory-Hydra/blob/main/BENCHMARK_LOG.md). RTX 3060 12 GB, Ryzen 5 5600X, 32 GB. Dec 4 stage-20 test: two sets of 24 five-second windows.

Baseline 3,396 frames, 11,761 draws, median 73.4 ms, GPU card meter 63 ms, idle 6.4 ms, prep 43.2 ms. Accepted bundle 3,587 frames, 10,918 draws, median 69.7 ms, GPU meter 64.8 ms, idle 2.5 ms, prep 29.3 ms; ≥100 ms stutters 93→58.5/run. Same replay with exact digest: GPU 63.49→59.61 ms. Live draw counts differ and bundle has multiple changes.

**Implication:** replay improvement does not establish a live GPU improvement. Measure both actual GPU commands and CPU submission.

### A10 — El1xr: title passes versus compatibility-layer work
**Origin:** [bonemeld/El1xr, README](https://github.com/bonemeld/El1xr/blob/main/README.md), blob `218f3e8f3062a89a5f4a8bdb5f4c83f0f0bfbd3d`. RTX 5090, Ryzen 9 9950X3D. Early settled ~40 ms frame profile: title passes 22.8 ms, layer GPU work 7.0 ms, untimed 3.8 ms, idle 6.2 ms. Nov 28 diner 60 s: 15.5–17 FPS, p99-window metric 174–190 ms, CPU prep 15.7–21.2 ms. Noise ~2 FPS. A later ~24 FPS 30-minute session is separate and not the earlier profile.

**Implication:** profile layer-generated work separately from title shaders; do not attribute every frame-time millisecond to translation overhead.

## B. Physical GPU bottleneck and residency reports

### B01 — RDNA3: zero GPU-wait does not mean zero GPU time
**Origin:** [VIctory-xmem issue #85](https://github.com/lobomfz/VIctory-xmem/issues/85), related [#71](https://github.com/lobomfz/VIctory-xmem/issues/71), same reporter/data family. RX 7800 XT, Ryzen 7 5700X3D, 37bb30f; 94,215 pipelines warmed, RT off.

#85 1440p output: 31.6 FPS at 2/3 internal scale vs 20.7 native. 936 reports median 35 ms. Dispatch groups: graphics 250 over 71 pipelines, mesh 242–1,465 over 79–152, compute 1,726–1,767 over 423–447. Adjacent PSOs match 65–78%; full state matches 0–1%. IOMMU PMU over 60 s at 28.1 FPS/6,461 draws: 904,416,813 transactions, 16.6% PTE misses, 2,208 page-table reads/s; inferred 1.9–3.9 GB/s from assumed transaction size. In-flight limit 256→1,024 eliminated 6 ms wait and gpu_wait 7.14→0 without FPS gain.

#71 reports 1080p settings, 89% GPU busy, VRAM 15,469/16,368 MB, median 5,233 draws, 11% ≥50 ms; prep 7.6, copy 4.4, GPU wait 8.9 ms, 6 MB textures/frame. 42,090 descriptor records reported/frame, 1,299 changed. 24,315 waiting, 22,212 zero-read events; duplicate-write/upload counters 36.22/36.14. Historical counters may be fixed in newer main.

**Implication:** state identity, latency, residency and queue waits must be instrumented independently. Do not equate reported waiting time to GPU execution.

### B02 — RDNA4 texture-streaming bursts
**Origin:** [VIctory-xmem issue #159](https://github.com/lobomfz/VIctory-xmem/issues/159); RX 9070 XT, Ryzen 7 5700X3D, CachyOS, Mesa 26.2.6, 6dbc3e7, FSR 4 Performance 4K, RT off. Five-second fast versus slow groups, 16 and 13 samples:

| Metric | Fast | Slow |
|---|---:|---:|
| Frame | 29.0 ms | 51.4 ms |
| CPU prepare | 3.9 ms | 10.1 ms |
| CPU copy | 1.6 ms | 4.8 ms |
| Texture uploads | 3.1 MB/frame | 13.8 MB/frame |
| GPU wait | 7.7 ms | 8.1 ms |
| Draws/frame | 5,114 | 7,019 |

Worst 15–25 MB/frame. Different scene loads; not a controlled optimization A/B.

Related reporter TheRifai, VKtory fork, in same issue thread: d59b4f8, RX 9070 XT, RADV 26.3.1, GE-Proton11-16, 4K scripted 135 s warm-cache ABBA. Partial-fill on/off arms A1 27.62, B1 26.79, B2 25.73, A2 26.53 FPS; prepare 1.20–1.29→0 ms did not improve total performance. Slot reads 6.9–7.34 ms and remap wait 3.47–5.90 ms on slow frames. Original linked fork issue [vktory6/VKtory #138](https://github.com/vktory6/VKtory/issues/138) unavailable; evidence retained from accessible xmem discussion, not claimed independently verified there.

**Implication:** use streaming workloads spanning 1–2, 3–14 and 15–25 MB/frame, not only steady state. Lower prep alone need not help frame timing.

### B03 — RDNA3: actual busy-engine accounting during streaming
**Origin:** [Raptorbk45/victory-linux, sync-upstream](https://github.com/Raptorbk45/victory-linux/tree/sync-upstream); report [VIctory-xmem #636](https://github.com/lobomfz/VIctory-xmem/issues/636); supporting docs `docs/drops-2026-12-04.md`, `docs/drops-2026-12-05.md`, `docs/drops-2026-12-05-night.md`. RX 7700 XT 12 GB, Ryzen 5 5600X, 32 GB, CachyOS/RADV, Series S 1080p RT off.

Intro fluid/slow frames 26→65 ms; lane send 15.3→24.8, map 3.3→21.1, texture wait 1.5→15.2 ms. amdgpu fdinfo gfx-engine work 32–39 ms/frame in drops, remainder idle. DirectStorage 400–700 MB/s vs 65; upload 15–40 MB/frame vs 1–2; texture pass 38.6 vs 3.7 ms. 8–17k 64 KiB mappings/s at ~40 µs. Halving mapping traffic (combined pages/lazy changes) reduced fraction of seconds with >100 ms events 14.6→8.0%, burst frames 56→46 ms, median FPS 39.6→39.7.

Raw changed data 34 MB versus 48 MB processed. Tiling: ~47% SW64K_D BC, ~48% SW4K_S BC. 20% sampled within ten frames, 37% uploaded again before being sampled, 19% not sampled within 1,000 frames. GPU permutation of mode 5 failed (device loss, then slower); mode 10 in-place no benefit.

**Implication:** target submission/remap bursts and redundant transfers; preserve exact sampling/visibility. Idle periods identify CPU starvation, not slow GPU kernels.

### B04 — RDNA4: residency churn and tail stalls
**Origin:** [VIctory-xmem #387](https://github.com/lobomfz/VIctory-xmem/issues/387). RX 9070 XT 16 GB, Core Ultra 7 270K Plus, 31 GiB, Arch, patched Mesa 26.3.1, Wine 11.23, xmem1152b9c, RT on, native 1440p, FG off.

809 long-frame samples over ~10 min: mean/max frame 225/4,914 ms, prep 166.3/4,536.9 ms, copy 154.5/4,530.5 ms with only ~0.5 MB average, GPU wait 9.3/76.8 ms. 65,598 promoted pages and 55,323 demoted; 14,700 demoted within two seconds. After settling, GPU wait 35–56 ms and copy ~2 ms. Later no-page-moving comparison (different settings, RT off) 92→45 long frames/min, copy 64→18.9 ms, GPU wait 2.7→10.2 ms, four >500 ms frames and visual issues.

**Implication:** small payloads can incur enormous synchronization costs; test churn, tail latency and correctness, not copy bandwidth alone.

### B05 — RDNA4: memory budget and page eviction
**Origin:** [VIctory-xmem #21](https://github.com/lobomfz/VIctory-xmem/issues/21), linked [grykom/VIctory-xmem give-back-main](https://github.com/grykom/VIctory-xmem/tree/give-back-main). RX 9070 16 GB, 37bb30f follow-up. Earlier report ~3.4 GB freed texture pool and 1.1 GB staging, 17,217 waiting entries, GPU 99–100% busy. Follow-up driving PAGES0/PAGES1/give-back with 7 GB room: 28.7/29.2/28.8 FPS; 1% lows 11.1/9.5/8.7 FPS; >80 ms frames 84/121/194; ~44.8k promotions and 21.2k demotions (47%).

**Implication:** memory capacity reclamation is not automatically a pacing win; test long-tail stalls and migration churn. User comparisons are not exact equivalent frame traces.

### B06 — RDNA3: bundled runtime switches can worsen tail latency
**Origin:** [VIctory-xmem #379](https://github.com/lobomfz/VIctory-xmem/issues/379). RX 7900 XT 20 GB, i7-12700K, 24 GB, CachyOS, patched 9a4c8c6 + several PRs, RT on, 1440p output at 0.75 scale, 300 s prologue, alternating runs.

Baseline 29.1/29.2 FPS. Shader-switch group 30.4/30.1 FPS, p95 55.6–55.7 ms versus 58–59. Runtime group 29.8/29.4 FPS but p99 97–98 vs 85 ms; GPU wait 9.2–9.7→12.5–13.4 ms, GTT +0.7–1.1 GB. Combined 31.4 FPS in one run.

**Implication:** isolate switches and retain p95/p99 and memory pressure checks; aggregate FPS can conceal regressions. GPU wait is not GPU elapsed.

### B07 — RDNA3: warmed pipeline cache recreation starves GPU
**Origin:** [iceboerg00/larp-amd #51](https://github.com/iceboerg00/larp-amd/issues/51). RX 7700 XT 12 GB, Ryzen 5 5600X, patched RADV/Proton; 257438a AMD 4.2 + subset of #183, Series S RT on, 180 s scripted warm-cache test.

Four baseline runs: 1,447–1,562 pipeline blob recreations, 2,652–3,002 ms total; worst frame 494–881 ms. Wait-8ms treatment: 5–6 blob recreations (8–18 ms), worst frame 230–290 ms, no ≥500 ms frames. During freeze GPU busy 40–48%, graphics ~5.8 ms/frame; heavy scene frame ~23 ms, GPU ~16.5 ms, ExecuteCommandLists 7.4 ms.

**Implication:** benchmark cache recreation and pipeline readiness independently of shader GPU timing; prevent CPU work from starving GPU.

### B08 — NVIDIA long-session degradation, flat VRAM
**Origin:** [larpcity/larp #633](https://github.com/larpcity/larp/issues/633) (PortWatch originally gamingwithhomie/larp). RTX 4060 Ti 8 GB driver 621.40, i5-14600KF, 32 GB, Windows 11, CNF v2026.12.05/v1.1.6, 1440p DLSS Performance, FG 2x. PresentMon per frame, nvidia-smi 0.5 s, Windows CPU/memory 1 s. Six sessions, 2,860 five-second windows; 94 dips.

Normal→dip: rendered 25.8→13.6 FPS, GPU utilization 98.5→84%, prep 8→16.5 ms, draws 5,590→6,680, present p99 68→136 ms. Late ~29-minute segment: rendered 27→21.5 FPS, >100 ms frames/min 0.8→28.2, p99 52→132 ms, prep 4.8→12.2, GPU 99.5→88.5%. Dedicated VRAM maxima 6,937→6,974 MB, shared 1,349→1,359 MB; scene became heavier. Follow-up by another tester found less dramatic degradation, so causality remains unproved.

**Implication:** include soak tests, not only short benchmarks. Distinguish workload drift, CPU prep, pipeline waits and memory growth.

### B09 — NVIDIA texture-pool budget, compaction and negative controls
**Origin:** [crbns/victory-tapin, README](https://github.com/crbns/victory-tapin/blob/main/README.md), blob `f1f4f76a0522342aca3938d8af4e372f2ae92ff9`. RTX 3070 8 GB, Series S 1080p. r35 54 s: median per-second FPS 19.9, mean 18.2, 5,177 draws, CPU prep 38.3 ms, GPU wait 0.4 ms, 7,022 MB median usage vs 7,389 MB budget. Over-budget seconds 1,260/1,304 baseline; 191/1,916 drain; 0/262 compaction (unequal durations). Long r35 session not tested. Matched-draw CPU/sync bundle r18→r19 wait 11.3→1.1 ms, +13–20% FPS; not isolated GPU improvement. Decal barriers 148→36, GPU time within noise.

**Implication:** verify budget, fragmentation and soak duration; barrier count reduction by itself does not establish faster GPU execution.

### B10 — RDNA4: standardized stress suite with GPU active time
**Origin:** [monte-alt/vesper, README](https://github.com/monte-alt/vesper/blob/main/README.md), blob `e34db1fe7cc46044e195284934f79fab24c9662b`. RX 9070 XT 16 GB, Ryzen 7 5800X3D, 32 GB, Windows 11, D3D12 Agility 1.614.1, native 1440p Series X, HWRT, no FG or upscaler, four-scene suite.

v0.9.2→v0.9.3: mean 19.11→20.53 FPS, p99 133.2→110.2 ms, ≥100 ms events 149→78, reported active GPU ~2 ms lower. CPU prep 31.28→26.37 ms, present wait 17.1→0 ms. Multiple simultaneous changes prevent attribution to any one optimization.

**Implication:** useful comparator for complete stress suites and tail metrics, not individual patch evidence.

### B11 — RDNA4: queue waits and VRAM residency
**Origin:** [Xayia/VIctory-xmem-cadyx, README](https://github.com/Xayia/VIctory-xmem-cadyx/blob/main/README.md), blob `f25fedad6e69d8ed52524fe6b4e6510ad634d802`. RX 9070 XT 16 GB, Ryzen 7 9800X3D, 32 GB, CachyOS patched RADV, 45 s, 4K FSR4 Quality, HWRT, ML FG. Rendered median 22.65 FPS, mean 22.50; 44.48 ms. GPU wait 15.86→3.21 ms, stood 14.88→0.95, in-flight stalls 12.3→0, reported pool residency 880→1,625 MB. Bundle; no separate GPU elapsed interval.

**Implication:** compare scheduling and residency counters in addition to true GPU time. Do not claim a GPU speedup from CPU wait savings.

### B12 — RDNA4: xmem and RT resource placement comparisons
**Origin:** [Skrills68/Valhalla-xmem, README](https://github.com/Skrills68/Valhalla-xmem/blob/main/README.md), blob `15bbf3741ea4f466252d6514252cf7d8bcead47a`. RX 9070 XT 16 GB with ReBAR, Ryzen 5 7500F, 32 GB, Arch Linux, Wine 11.23, Series X 1440p. Three runs of 5–7 min per main row; median five-second frame windows. Copy-based Valhalla 67.3 ms vs xmem ~28 ms (copy baseline walking, xmem standing; not clean A/B). RT prior structures not in place ~112 ms; RT ~35 ms; HWRT ~33 ms, VRAM ~13–14 GB vs up to 15 GB HWRT. Release/diagnostic 27.8/27.9 ms. ~190 ≥50 ms frames in five minutes; title side attributed in logs. Upscaler/FG single runs.

**Implication:** compare placement, RT memory and visual correctness; scene mismatch precludes claiming a controlled 58% gain.

### B13 — RTX 2060: copy/residency threshold and correctness
**Origin:** [Wallsy19/scorpion-emu](https://github.com/Wallsy19/scorpion-emu), author report [PortWatch #338](https://github.com/4lwayz/portwatch-vi/issues/338), 2026-11-29. RTX 2060 6 GB, 1800 MHz at 900 mV, Ryzen 5 5600X, 32 GB, Windows 10, Series S, DLSS Performance, 1440p output, FSR3 FG2x. The report states `VICTORY_CARD_BUFFERS_MIN_KB=64` changes same-draw-count frame time 120→95 ms in all 36 samples. Changed-page send reduced stale values 74% in up-copy check and removed green vehicles. Reported version before later upstream merge; later build unmeasured.

**Implication:** residency thresholds and shader-written-data preservation are useful test variables. Original author issue is primary evidence; no hardware GPU elapsed separation or independent reproduction.

## C. Presentation telemetry (not GPU throughput)

### C01 — RDNA3: generated frames replaced before display
**Origin:** [VIctory-xmem #632](https://github.com/lobomfz/VIctory-xmem/issues/632). RX 7600 XT 16 GB, Ryzen 5 5600G, CachyOS/Mesa 27 dev, b581f7e, 1080p FSR4 Quality, FSR3.1.6 FG on. 60 s interval: 1,996 presents, 1,192 displayed; six windows rendered 12.2–19.5 FPS, presents 24–39/s, displayed 16–23/s, 33–42% replaced. p50 real interval 34.5 ms vs generated 16.4 ms. Direct/proxy comparisons have different draw loads.

**Implication:** rendered FPS, presented FPS and displayed FPS must be separately recorded; FG telemetry is not a GPU execution benchmark.

## Development priorities derived from the evidence

1. **Small dispatch/mesh latency and native ABI:** A01/A03/A04/A05/A06. Measure representative distributions of short compute dispatches, mesh wave count, SGPR spill traffic, dependent loads, descriptor lookups and actual GPU timestamp critical path. Do not optimize the compiler counter alone.
2. **Resource placement and copy/fill:** A04/A06/A08/B04/B05/B09/B13. Test resident vs host-visible data, PCIe transfer size, write hazards and coherency; include 64 KiB–16 MiB and 1/256/1,024/32,768 groups for native fill/copy characterization. Keep unchanged output checks and negative controls.
3. **Streaming and queue starvation:** B01/B02/B03/B04/B07/B08. Use synthetic bursts of 1–2, 3–14 and 15–40 MB/frame, 64 KiB mappings, repeated/unchanged and freshly written textures, sampled/not-sampled lifetimes. Separate CPU preparation, queue wait and actual GPU activity; measure p95/p99 and long-session effects.
4. **RT-specific workloads:** A02/B12. Pass to HWRT owner; separate builder bursts from traversal, memory and visual correctness. No duplicate implementations.
5. **Qualification:** physical RX 9060 XT (gfx1200), controlled synthetic-only tests under existing project policy. Paired A/A then A/B, same settings, exact validation, no regression, existing Lead gate. External user gameplay measurements are input to test design, not new gameplay tests, PR qualification or promised FPS improvement.

## Maintenance

Add future reports by stable ID, originating fork, issue/comment URL or commit/blob identity, hardware/driver/build/scene, sample count and methodology, exact units, observed before/after metrics, confounders and actionable inference. Prefer raw timestamp captures and trace files where accessible and lawful; never include game files, assets or personal identifying data. Keep evidence separate from hypothesis. No low-information duplicate reports.
