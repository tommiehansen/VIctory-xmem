# Phases 8–12 optimization ledger

Updated 2026-12-05. Goal: sustained 60+ actual native gameplay FPS, RX 9070 XT 1440p / RX 9060 XT 16 GB 1080p, RT on primary, RT off separately. No FG/upscaling/quality loss.

Status vocabulary: NOT STARTED → RESEARCH → PROTOTYPE → PRODUCTION → VALIDATED → PUBLISHED → READY FOR REVIEW; BLOCKED/REJECTED only with concrete evidence. PUBLISHED means a draft may exist, not completion of the full track. PRODUCTION means code integrated, not verified activation. No track is complete solely from synthetic timing. All 33 tracks retained; shared branches are explicit. No physical AMD gameplay evidence is currently established for these new candidates.

#429 `b07015e`, #452 `4bd7270` unchanged, mergeable; dependency order HWRT foundation → #429 → #452. [Final CI](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47526488261). Do not alter absent concrete new evidence.

| Track | Status | Upstream |
|---|---|---|
| 8.P0.1 Parallel list translation | READY FOR REVIEW | [#599](https://github.com/lobomfz/VIctory-xmem/pull/599) |
| 8.P0.2 GPU texture detiling | PUBLISHED | #604 draft |
| 8.P0.3 Quant24 GPU decoding | PUBLISHED | [#595](https://github.com/lobomfz/VIctory-xmem/pull/595) |
| 8.P1.1 Structural shader optimization | PUBLISHED | [#598](https://github.com/lobomfz/VIctory-xmem/pull/598) |
| 8.P1.2 GPU-resident buffer fills | PROTOTYPE | — |
| 8.P1.3 HWRT preparation | READY FOR REVIEW | [#602](https://github.com/lobomfz/VIctory-xmem/pull/602) |
| 9.P0.1 GPU shader specialization | RESEARCH | — |
| 9.P0.2 Compute dispatch fusion | PUBLISHED (production HWRT sanitation; validation pending) | [#634](https://github.com/lobomfz/VIctory-xmem/pull/634) |
| 9.P0.3 Synchronous memory stalls | RESEARCH | — |
| 9.P0.4 Hybrid GPU-local cache | PROTOTYPE | — |
| 9.P1.1 Mesh dispatch fusion | RESEARCH | — |
| 9.P1.2 Direct GPU addressing | PROTOTYPE (page reuse merged) | [#467](https://github.com/lobomfz/VIctory-xmem/pull/467) |
| 9.P1.3 Asynchronous GPU execution | RESEARCH | — |
| 10.P0.1 Submission-resolved descriptors | PUBLISHED | [#601](https://github.com/lobomfz/VIctory-xmem/pull/601) |
| 10.P0.2 Direct descriptor indexing | PROTOTYPE | — |
| 10.P0.3 Top-50 shader superoptimization | RESEARCH | — |
| 10.P0.4 General mesh output counts | PRODUCTION | [#469](https://github.com/lobomfz/VIctory-xmem/pull/469) |
| 10.P1.1 Cross-stage output elimination | RESEARCH | — |
| 10.P1.2 General early-Z restoration | RESEARCH | — |
| 10.P1.3 GPU-local descriptor/constant data | RESEARCH | — |

| 11.P0.1 Event-driven GPU buffer uploads | RESEARCH | — |
| 11.P0.2 Streaming-pager architecture | RESEARCH | — |
| 11.P0.3 Prepared descriptor tables | RESEARCH | — |
| 11.P0.4 Native RT allocation architecture | PUBLISHED (wave scratch/query scope only) | [#633](https://github.com/lobomfz/VIctory-xmem/pull/633) |
| 11.P0.5 CNF shader optimization analysis | PROTOTYPE | Exact synthetic Vulkan relocation scan; title integration pending |
| 11.P0.6 Graphics, compute and copy scheduling | RESEARCH | — |
| 11.P1.1 Sparse VRAM allocation | NOT STARTED | — |
| 11.P1.2 GPU-resident mip streaming | NOT STARTED | — |
| 11.P1.3 Individual pipeline cache blobs | PRODUCTION | CI passed; no benefit yet |

| 12.P0.1 Descriptor-induced register spilling and canonical hints | PUBLISHED | #606 draft |
| 12.P0.2 Pathological shader execution and redundant iterations | RESEARCH | — |
| 12.P0.3 Native RDNA execution | PROTOTYPE | Dynamic prepared descriptor pairs; GFX11 RADV build passed; physical execution pending |
| 12.P0.4 Event-driven GPU ownership / migration elimination | READY FOR REVIEW (dirty queue only; ownership incomplete) | #608 |

## 8.P0.1 — Parallel list translation

- Status: READY FOR REVIEW
- Branch / revision: [perf/phase8-thin-split-20261205](https://github.com/tommiehansen/VIctory-xmem/tree/perf/phase8-thin-split-20261205) / [`4e6dfd69202d659e798884fcda4ca3009992316e`](https://github.com/tommiehansen/VIctory-xmem/commit/4e6dfd69202d659e798884fcda4ca3009992316e)
- Scope / production activation: Opt-in eligible closed graphics lists; real synthetic draw activation, exact pixels on earlier head; independent opt-in production census of closed/compatible/large/queued/split lists added; actual title frequency not measured
- Correctness / benchmark: Paired 4096 draws 2.287→1.838 ms CPU translation, tail 1.945→0.767 ms; WARP submit 75.412→72.193 ms; [CI 47525827524](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47525827524). Current 4e6dfd6 [CI 47536772033](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47536772033) passed checkpoint 2/2, all-targets and exact pixels at 256/1500/4096; 10 splits at 4096, 1.840 ms total, 0.756 ms tail (enabled-only); zero splits at 256. Draft removed.
- Upstream: [#599](https://github.com/lobomfz/VIctory-xmem/pull/599)
- Remaining work / blockers: Real title frequency, descriptor reads, concurrency and list ordering under complex states
- Next concrete action: Extend texture/SRV fixture; Standard title capture and actual eligibility; no hardware gate for review.

## 8.P0.2 — GPU texture detiling

- Status: PUBLISHED (draft)
- Branch / revision: [perf/phase8-gpu-detile-20261205](https://github.com/tommiehansen/VIctory-xmem/tree/perf/phase8-gpu-detile-20261205) / [`b5f44534cc3e04f0e1de9f7b9fb9c96b7f907d11`](https://github.com/tommiehansen/VIctory-xmem/commit/b5f44534cc3e04f0e1de9f7b9fb9c96b7f907d11)
- Scope / production activation: Opt-in VICTORY_GPU_DETILE=1; bounded single-level/single-layer 2D non-XOR layouts, immutable upload snapshot and linear UAV, prelude copy and flight retention; default CPU path, no default mutex lock. Actual production activation not yet verified.
- Correctness / benchmark: Earlier isolated WARP exact matrix [CI 47526144417](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47526144417); c8733a4 all-targets diagnostics passed; current [CI 47538748813](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47538748813) adds production Prepared calls with real HostList texture-copy, input mutation and drop-before-submit lifetime oracle plus 4 paired prep/end-to-end timing blocks; passed exact WARP output. Median paired preparation -48.6% (0.503→0.256 ms), total WARP +1586.5% (0.981→16.322 ms), 0/4 end-to-end wins. Default CPU retained; adaptive physical placement/net-cost investigation needed.
- Upstream: [#604](https://github.com/lobomfz/VIctory-xmem/pull/604) (draft; head e0f44c1; mergeability pending/verify)
- Remaining work / blockers: Staging lifecycle, placement, BC mips/tails/array/3D, GPU upload synchronization
- Next concrete action: Validated ignored-fixture adjustment on [CI 47541154945](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47541154945), audit head 86640ce: exact WARP tests passed; preparation 0.508→0.362 ms (−28.1% paired), total 1.117→20.438 ms (+1729.4% paired, 0/4 wins). Verify actual Staging/PreludeUpload activation, admission and physical net costs; keep CPU fallback. Default off; keep draft until benefit demonstrated.


**External AMD validation:** audit branch `audit/phase8-gpu-detile-amd-validation-20261205` head `f596bd40a8f61516922712bce76c7214ccd6b903`, derived from production detile audit `86640ce`. Existing exact prepared-copy fixture now permits explicit physical AMD mode, rejects non-AMD vendor and logs adapter/driver. Existing WARP selection and exact oracle preserved. Compile-only [CI 47544270072](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47544270072) running; no repeated WARP timing. On Windows AMD PowerShell set `$env:VICTORY_GPU_DETILE='1'`, `$env:VICTORY_GPU_DETILE_TEST_AMD='1'`, `Remove-Item Env:VICTORY_D3D12_WARP -ErrorAction SilentlyContinue`, run `cargo test --locked --release -p victory-gpu --features diagnostics --lib gpudetile_production_prepared_copy_exact_and_paired -- --ignored --nocapture --test-threads=1`. Record all four paired blocks, exact oracle, adapter and driver; then representative texture workload coverage and net cost before adaptive admission. This fixture is not gameplay nor verified Linux execution. Keep #604 default CPU fallback and draft; no blanket AMD speed assumption.

## 8.P0.3 — Quant24 GPU decoding

- Status: PUBLISHED
- Branch / revision: [perf/hwrt-quant24-snapshot](https://github.com/tommiehansen/VIctory-xmem/tree/perf/hwrt-quant24-snapshot) / [`c726fd6760d13aef84febfecdf4060288964e76c`](https://github.com/tommiehansen/VIctory-xmem/commit/c726fd6760d13aef84febfecdf4060288964e76c)
- Scope / production activation: Opt-in production decode with immutable CPU snapshot; now reads header and packed vertices directly into private mapped list scratch without temporary Vec allocations; actual BLAS activation not demonstrated.
- Correctness / benchmark: Earlier exact WARP + CPU tests, all-targets check; [CI 47529024322](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47529024322). New [CI 47538902255](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47538902255) adds 257-vertex threshold parity and 24 paired native mapped-read blocks at 2 KiB/64 KiB/1 MiB; passed exact parity, all 24 blocks faster: median paired -63.0/-61.6/-59.0%; 6.4→2.4 us, 193.925→74.5 us, 3.733→1.582 ms. Isolated mapped read only, not net GPU decode + BLAS cost.
- Upstream: [#595](https://github.com/lobomfz/VIctory-xmem/pull/595)
- Remaining work / blockers: #429/#452/HWRT stack, FMA/subnormal on AMD, staging costs
- Next concrete action: Read current CI; preserve failed-read fallback, benchmark decode + BLAS cost and activation, check #452 compatibility.


**2026-12-05 follow-up:** Exact Quant24 production patch replayed onto verified #429/#452/#602 stack: `audit/phase8-quant24-full-hwrt-stack-20261205`, `8e3a40a13e21b9d8086fe63a774ccdec69dd40aa`, [CI 47543601838](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47543601838) running. #595 draft; dependencies unchanged. Next: verify nonzero combined test coverage, then paired RT-on BLAS prep/build totals and activation on identical route, separate diagnostic and uninstrumented runs.

## 8.P1.1 — Structural shader optimization

- Status: PUBLISHED
- Branch / revision: [perf/phase8-exact-loop-hoist-20261205](https://github.com/tommiehansen/VIctory-xmem/tree/perf/phase8-exact-loop-hoist-20261205) / [`4dc433fef9c260c93753f23bf0221790851b9f26`](https://github.com/tommiehansen/VIctory-xmem/commit/4dc433fef9c260c93753f23bf0221790851b9f26)
- Scope / production activation: Opt-in exact integer LICM for reducible natural multi-block loops with unique dedicated preheader, dominance and inner-first order; IR activation
- Correctness / benchmark: 17 optimizer tests, lib/tests/examples checks; all-targets guard_runs E0603 reproduced on base and head. Current [CI 47537322843](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47537322843) passed production LICM-generated DXIL, 32 WARP dispatch arms, independent 4096-word exact oracle; median 2.59655→2.56485 ms (-1.22%, paired -1.23%), cold outlier; too small for readiness.
- Upstream: [#598](https://github.com/lobomfz/VIctory-xmem/pull/598)
- Remaining work / blockers: Descriptor-load hoisting, guard coalescing, SimplifyCFG and actual shader execution not yet implemented/validated
- Next concrete action: Implement separate descriptor hoisting, guard coalescing and SimplifyCFG; warm paired dispatch benchmark; retain draft pending meaningful benefit.

## 8.P1.2 — GPU-resident buffer fills

- Status: PROTOTYPE
- Branch / revision: [perf/phase8-card-fill-plan-20261205](https://github.com/tommiehansen/VIctory-xmem/tree/perf/phase8-card-fill-plan-20261205) / [`27627e3630e852b9fb1a65c936593ea34cc413f6`](https://github.com/tommiehansen/VIctory-xmem/commit/27627e3630e852b9fb1a65c936593ea34cc413f6)
- Scope / production activation: Conservative fill planner tests; production off
- Correctness / benchmark: Planner passed; readback elimination and timing unmeasured; [CI 47526093670](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47526093670)
- Upstream: not published
- Remaining work / blockers: Aliasing, host/GPU dirty state, visibility, fence ordering
- Next concrete action: Integrate into actual placed-buffer fill path; exact sequence oracle

## 8.P1.3 — HWRT preparation

- Status: READY FOR REVIEW
- Branch / revision: [perf/phase8-rt-geometry-current-20261205](https://github.com/tommiehansen/VIctory-xmem/tree/perf/phase8-rt-geometry-current-20261205) / [`2a002f1ca21efbb436fe2af292553b48aa294093`](https://github.com/tommiehansen/VIctory-xmem/commit/2a002f1ca21efbb436fe2af292553b48aa294093)
- Scope / production activation: Candidate on final #429 b07015e, now retains original Vec full-build layout without additional Arc allocation; allocation-free direct comparisons and no clone for in-place refit, one layout copy for out-of-place; #429/#452 unchanged.
- Correctness / benchmark: Current [CI 47536751725](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47536751725) passed correctness, all-targets and 160 paired blocks. Compact full-build n8/64/256 +1.9/+2.1/-5.6%; refits -69.1/-55.0/-58.8%; mixed 25% refits -24.5/-21.8/-28.8%, 75% -58.7/-47.0/-54.1%, 100% -68.8/-54.6/-59.4% (all 8 blocks win in each refit case). 0% mixed +8.9/+14.7/+5.6% remains a regression.
- Upstream: [#602](https://github.com/lobomfz/VIctory-xmem/pull/602) READY FOR REVIEW; explicitly stacked on #429, #452 compatibility passed; draft removed on GitHub.
- Remaining work / blockers: Current HWRT stack compatibility, index caching, clamp, staging, remap and feedback; no duplicate #429/#452/#595
- Next concrete action: [CI 47538596673](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47538596673) exact tests passed; paired cost passed. Latest refit -43.4–79.7%; full-build -2.5–+3.2%; mixed 0% -1.9–+0.8%, 25% -18.2–26.9%, 75% -34.0–45.9%, 100% -37.6–53.4% (72/72 refit-containing mixed blocks win). Combined #452 gate now passed (see below); maintain dependency ordering and measure cumulative actual frame impact.

- Stack validation: separate integration commit 9291bdb on #452, exact replay of #602 changes; [CI 47540461759](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47540461759) passed at fcf944a: exact geometry/refit tests, 12 remap (1 ignored), 18 freed tests, live BLAS remap, all-targets and 160 paired blocks. Refit −55.9–76.3%, full-build −3.9–+2.9%, mixed 0% −6.7–+0.9%, 25% −25.4–27.4%, 75% −43.6–53.6%, 100% −47.6–62.0%. All 104 refit-containing blocks faster. Small build-only +2.8%/+1.1% for n1/n8 repeated; no material mixed-build regression. #602 promoted; neither #429 nor #452 modified.

## 9.P0.1 — GPU shader specialization

- Status: RESEARCH
- Branch / revision: [perf/phase9-pipeline-profile-20261205](https://github.com/tommiehansen/VIctory-xmem/tree/perf/phase9-pipeline-profile-20261205) / [`9f7f2927fe348fc9e80816579e77132cd3a14609`](https://github.com/tommiehansen/VIctory-xmem/commit/9f7f2927fe348fc9e80816579e77132cd3a14609)
- Scope / production activation: Actual PSO sampling infrastructure; no optimized title shader
- Correctness / benchmark: Profiler build/test passed; no current title capture; [CI 47526867701](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47526867701)
- Upstream: not published
- Remaining work / blockers: Actual RT-on/off expensive shaders and AMD ISA unavailable
- Next concrete action: Capture PSO timestamps with actual title, map shader hashes and ACO metrics

## 9.P0.2 — Compute dispatch fusion

- Status: PROTOTYPE
- Branch / revision: [perf/phase9-gpu-fusion-bench-20261205](https://github.com/tommiehansen/VIctory-xmem/tree/perf/phase9-gpu-fusion-bench-20261205) / [`60d0e6c35d317b762d14a8bb2e6ae147e8892b0c`](https://github.com/tommiehansen/VIctory-xmem/commit/60d0e6c35d317b762d14a8bb2e6ae147e8892b0c)
- Scope / production activation: Actual synthetic dispatch fusion; not title path
- Correctness / benchmark: 256 exact WARP samples, 128→1 dispatch in fixture; no title eligibility; [CI 47528316837](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47528316837)
- Upstream: not published
- Remaining work / blockers: UAV hazards, atomics, local group IDs, barriers, resource state
- Next concrete action: Validate #634 exact fused production shader and actual HWRT title admission (dispatches eliminated per frame); pursue intermediate traffic elimination and other dependency-compatible title families. Preserve earlier synthetic result as historical only.

## 9.P0.3 — Synchronous memory stalls

- Status: RESEARCH
- Branch / revision: — (not yet implemented)
- Scope / production activation: No independent production implementation; inspect existing #387/#392/#562/#555
- Correctness / benchmark: No independent measured win
- Upstream: not published
- Remaining work / blockers: Actual stall attribution and visibility/ordering
- Next concrete action: Measure stalls by callsite and wait reason; target non-overlapping critical path

## 9.P0.4 — Hybrid GPU-local cache

- Status: PROTOTYPE
- Branch / revision: [perf/phase9-gpu-fusion-bench-20261205](https://github.com/tommiehansen/VIctory-xmem/tree/perf/phase9-gpu-fusion-bench-20261205) / [`60d0e6c35d317b762d14a8bb2e6ae147e8892b0c`](https://github.com/tommiehansen/VIctory-xmem/commit/60d0e6c35d317b762d14a8bb2e6ae147e8892b0c)
- Scope / production activation: GPU-local vs L0 isolated placement benchmark
- Correctness / benchmark: Exact WARP fixture; no verified physical GPU locality gain; [CI 47528316837](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47528316837)
- Upstream: not published
- Remaining work / blockers: Alias coherence, dirty updates, VRAM and fences; overlap #303/#356/#398/#522/#368
- Next concrete action: Measure read-mostly reuse and dirty intervals; implement admission/eviction

## 9.P1.1 — Mesh dispatch fusion

- Status: RESEARCH
- Branch / revision: — (not yet implemented)
- Scope / production activation: No production candidate; historic full-state match reportedly 0–1%, verify before rejection
- Correctness / benchmark: No current measurement
- Upstream: not published
- Remaining work / blockers: Compatible families, ordering, output state and bounds
- Next concrete action: Census actual adjacent mesh dispatches; identify safe compatible subset

## 9.P1.2 — Direct GPU addressing

- Status: PROTOTYPE
- Branch / revision: [perf/phase9-gpu-fusion-bench-20261205](https://github.com/tommiehansen/VIctory-xmem/tree/perf/phase9-gpu-fusion-bench-20261205) / [`60d0e6c35d317b762d14a8bb2e6ae147e8892b0c`](https://github.com/tommiehansen/VIctory-xmem/commit/60d0e6c35d317b762d14a8bb2e6ae147e8892b0c)
- Scope / production activation: Dependent-load fixture; no general production BDA candidate
- Correctness / benchmark: Exact software fixture; #467 separate rejected-case semantic gate resolved with 32/32 original Standard arms, 8/8 independent Vulkan outputs and exact input/DXIL/SPIR-V digest binding; CPU 13.812→12.082 ms, −12.45%; [CI 47534475497](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47534475497); whole-corpus GPU equivalence not proven; [CI 47528316837](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47528316837)
- Upstream: [#467](https://github.com/lobomfz/VIctory-xmem/pull/467)
- Remaining work / blockers: Faults, alias, permission, lifetime, actual driver addressing
- Next concrete action: Profile direct address eligibility beyond merged #301; expand independent execution oracle to remaining shader corpus

## 9.P1.3 — Asynchronous GPU execution

- Status: RESEARCH
- Branch / revision: — (not yet implemented)
- Scope / production activation: No independent multi-queue implementation
- Correctness / benchmark: No overlap timing
- Upstream: not published
- Remaining work / blockers: Queue ownership, shared resources and synchronization; physical GPU measurement
- Next concrete action: Capture graphics/compute/transfer dependencies and critical path; implement safe independent transfer batch

## 10.P0.1 — Submission-resolved descriptors

- Status: PUBLISHED
- Branch / revision: [perf/phase10-resolved-production-20261205](https://github.com/tommiehansen/VIctory-xmem/tree/perf/phase10-resolved-production-20261205) / [`bb6b9c3fc50cafcaa8eb0ce13b124a820bba03e6`](https://github.com/tommiehansen/VIctory-xmem/commit/bb6b9c3fc50cafcaa8eb0ce13b124a820bba03e6)
- Scope / production activation: Opt-in static compute SRV, copied tables only; host canonical lease plus fence-held 16 MiB subarena, ordinary lookup on exhaustion; actual draw binding activation not proven
- Correctness / benchmark: Prior Standard 1024 exact WARP rows, 10 slot oracles; 16 steps mixed divergent 59.321→19.220 ms, CPU prep 0.519–0.613 ms/256 KiB. Current [CI 47536982279](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47536982279) passed 9/9 exact WARP output arms, record oracle, pinned table allocator and all-targets compile. Hardware skipped; actual production binding and net cost unproven.
- Upstream: [#601](https://github.com/lobomfz/VIctory-xmem/pull/601) (draft)
- Remaining work / blockers: Production output/lifetime/late update/fallback and root-signature validation; true submission snapshot not yet generalized
- Next concrete action: Verify actual HostList root binding activation and net cost, late updates, fallback, descriptor exhaustion and flight reuse; draft #601 retained.


**2026-12-05 follow-up:** #601 head `20f151ba3f4455267b4b3b06edd7431da3f7508e`, `perf/phase10-resolved-production-20261205`: reuse pinned same-epoch read-only non-indexed table/slot on exact scan match, otherwise original path. CPU census measures recorded root bindings and record_tables time, not GPU execution. [CI 47543359927](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47543359927) passed lowering, nine exact WARP shader output arms, key validation, fence-held allocator, all-targets compile; hardware unavailable. Draft blocker/next action: actual title binding coverage, concurrent submission/later updates and paired net production cost.

## 10.P0.2 — Direct descriptor indexing

- Status: PROTOTYPE
- Branch / revision: [perf/phase10-direct-record-bench-20261205](https://github.com/tommiehansen/VIctory-xmem/tree/perf/phase10-direct-record-bench-20261205) / [`2bb167855dc1a29e8a73b6e664fe677bfc001613`](https://github.com/tommiehansen/VIctory-xmem/commit/2bb167855dc1a29e8a73b6e664fe677bfc001613)
- Scope / production activation: Packed/ordinary direct isolated benchmark and CPU census; no production GPU table
- Correctness / benchmark: Standard 47530656944 direct mixed divergent +2.0%, packed +3.8%; clean divergent −41.7/−41.2% paired; [CI 47530656944](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47530656944)
- Upstream: not published
- Remaining work / blockers: GPU-visible publication, high generations, sparse fallback and memory overhead
- Next concrete action: Measure actual key generation/eligibility and wave-weighted reuse; no duplicate snapshot implementation

## 10.P0.3 — Top-50 shader superoptimization

- Status: RESEARCH
- Branch / revision: [perf/phase9-pipeline-profile-20261205](https://github.com/tommiehansen/VIctory-xmem/tree/perf/phase9-pipeline-profile-20261205) / [`9f7f2927fe348fc9e80816579e77132cd3a14609`](https://github.com/tommiehansen/VIctory-xmem/commit/9f7f2927fe348fc9e80816579e77132cd3a14609)
- Scope / production activation: Shares phase9 profiler; no identified actual top 50
- Correctness / benchmark: Profiler tests only; [CI 47526867701](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47526867701)
- Upstream: not published
- Remaining work / blockers: Actual RT-on/off captures and RADV/ACO ISA unavailable
- Next concrete action: Export top 50 shader hashes + time, optimize expensive proven families

## 10.P0.4 — General mesh output counts

- Status: PRODUCTION
- Branch / revision: [perf/phase10-mesh-count-proofs-20261205](https://github.com/tommiehansen/VIctory-xmem/tree/perf/phase10-mesh-count-proofs-20261205) / [`2b90396e2c1a5ff19deaf96f2b84cf687305dadd`](https://github.com/tommiehansen/VIctory-xmem/commit/2b90396e2c1a5ff19deaf96f2b84cf687305dadd)
- Scope / production activation: SSA exact M0 proofs in separate extension; #469 earlier production opt-in
- Correctness / benchmark: 7 shader tests, Windows check; native SM6.6 test skipped, NOT GPU parity; [CI 47529539112](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47529539112)
- Upstream: [#469](https://github.com/lobomfz/VIctory-xmem/pull/469)
- Remaining work / blockers: Native mesh execution, dynamic bounds, timing
- Next concrete action: Run non-skipping actual mesh oracle or document capability; integrate validated extension

## 10.P1.1 — Cross-stage output elimination

- Status: RESEARCH
- Branch / revision: — (not yet implemented)
- Scope / production activation: No production candidate
- Correctness / benchmark: No exact cross-stage oracle
- Upstream: not published
- Remaining work / blockers: Downstream observable semantics, PSO interfaces, ACO DCE overlap
- Next concrete action: Derive paired producer/consumer signature proof and test unused varying elimination

## 10.P1.2 — General early-Z restoration

- Status: RESEARCH
- Branch / revision: — (not yet implemented)
- Scope / production activation: No generalized candidate; fork #13 not a proof
- Correctness / benchmark: No generalized equivalence
- Upstream: not published
- Remaining work / blockers: Discard/depth writes, UAV side effects, conservative depth and stencil
- Next concrete action: Identify safe shader family from actual flags; compare exact depth/color/side effects

## 10.P1.3 — GPU-local descriptor/constant data

- Status: RESEARCH
- Branch / revision: [perf/phase9-gpu-fusion-bench-20261205](https://github.com/tommiehansen/VIctory-xmem/tree/perf/phase9-gpu-fusion-bench-20261205) / [`60d0e6c35d317b762d14a8bb2e6ae147e8892b0c`](https://github.com/tommiehansen/VIctory-xmem/commit/60d0e6c35d317b762d14a8bb2e6ae147e8892b0c)
- Scope / production activation: Shared placement fixture; no descriptor/constant production integration
- Correctness / benchmark: Software fixture only; [CI 47528316837](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47528316837)
- Upstream: not published
- Remaining work / blockers: Physical placement costs, dirty ranges, descriptor update and lifetime
- Next concrete action: Measure locality and update rate; share cache infrastructure with 9.P0.4

## 11.P0.1 — Event-driven GPU buffer uploads

- Status: RESEARCH
- Branch / revision: — (not implemented)
- Source: [CNF/Larp stock-original](https://github.com/gamingwithhomie/larp/tree/stock-original); heapfeed.rs, bufobj.rs, streamed.rs
- Scope / production activation: No new XMEM implementation yet.
- Correctness / benchmark: Read heapfeed.rs (blob d0a75eb); immediate CPU snapshot at known writes, queued copy, GPU-owned exclusions and flip/submission oracle. Other source paths pending. No XMEM benchmark yet.
- Upstream: not published
- Remaining work / blockers: 9.P0.3, 9.P0.4, 8.P1.2; missed CPU writes, aliasing and flight lifetime.
- Next concrete action: Map XMEM write-completion notifications and shadow refresh paths; add coverage oracle before skipping any refresh.

## 11.P0.2 — Streaming-pager architecture

- Status: RESEARCH
- Branch / revision: — (not implemented)
- Source: [CNF/Larp stock-original](https://github.com/gamingwithhomie/larp/tree/stock-original); pager.rs, pieces.rs, wcdemand.rs
- Scope / production activation: No new XMEM implementation yet.
- Correctness / benchmark: Read pager.rs (6f215eb); shared CPU arena, 64 KiB demand commitment and release. Separate GPU allocation and full source audit pending. No XMEM benchmark yet.
- Upstream: not published
- Remaining work / blockers: 9.P0.3, 9.P0.4; preserve RADV unified memory; fence-safe release.
- Next concrete action: Trace current XMem mappings and streaming allocation lifetime; measure page operations and stalls.

## 11.P0.3 — Prepared descriptor tables

- Status: RESEARCH
- Branch / revision: — (not implemented)
- Source: [CNF/Larp stock-original](https://github.com/gamingwithhomie/larp/tree/stock-original); tablefill.rs, draw.rs, ../larp-shader/src/emit/lower.rs, shaders/replace/README.md
- Scope / production activation: No new XMEM implementation yet.
- Correctness / benchmark: Read tablefill.rs (b7b0c65); transient fill notes, persistent write generations; CNF drops draws for undescribed tables, explicitly forbidden here. No XMEM benchmark yet.
- Upstream: not published
- Remaining work / blockers: 10.P0.1/#601, 10.P0.2; unknown table fallback, dynamic index bounds, leases and generation invalidation.
- Next concrete action: Complete actual #601 bind/lifetime/cost fixture; extend eligible tables without separate duplicate PR.

## 11.P0.4 — Native RT allocation architecture

- Status: NOT STARTED
- Branch / revision: — (not implemented)
- Source: [CNF/Larp stock-original](https://github.com/gamingwithhomie/larp/tree/stock-original); rt.rs, bvh.rs, sparse.rs
- Scope / production activation: No new XMEM implementation yet.
- Correctness / benchmark: Original RT files not yet inspected. No XMEM benchmark yet.
- Upstream: not published
- Remaining work / blockers: HWRT foundation, #429/#452/#602/#595; mixed-mode traversal, allocator size/identity and compatibility.
- Next concrete action: Verify #633 physical DXR scratch/query equivalence and net VRAM/time on current replacement HWRT foundation; retain sizing, reuse and compaction lifecycle constraints. Inspect original RT sizing/build hooks and remaining redundant builder work before expanding.

## 11.P0.5 — CNF shader optimization analysis

- Status: NOT STARTED
- Branch / revision: — (not implemented)
- Source: [CNF/Larp stock-original](https://github.com/gamingwithhomie/larp/tree/stock-original); shaders/replace, ../larp-shader/src/emit/lower.rs
- Scope / production activation: No new XMEM implementation yet.
- Correctness / benchmark: Replacement corpus not yet inspected or counted independently. No XMEM benchmark yet.
- Upstream: not published
- Remaining work / blockers: 8.P1.1/#598, 9.P0.1, 10.P0.3; provenance/licensing, exact semantics and ACO evidence.
- Next concrete action: Inventory original shader files and interfaces; classify transformations and select reusable exact compiler passes.

## 11.P0.6 — Graphics, compute and copy scheduling

- Status: RESEARCH
- Branch / revision: — (not implemented)
- Source: [CNF/Larp stock-original](https://github.com/gamingwithhomie/larp/tree/stock-original); queues.rs, host.rs
- Scope / production activation: No new XMEM implementation yet.
- Correctness / benchmark: Read queues.rs (df2a0cb); separate graphics/compute queues and copy fence, range hazards; host implementation pending. No XMEM benchmark yet.
- Upstream: not published
- Remaining work / blockers: 9.P1.3, 9.P0.3; resource-state transitions, cross-queue ordering and physical overlap.
- Next concrete action: Map XMEM queue waits and dependencies; select independent copy batch with exact ordering oracle.

## 11.P1.1 — Sparse VRAM allocation

- Status: NOT STARTED
- Branch / revision: — (not implemented)
- Source: [CNF/Larp stock-original](https://github.com/gamingwithhomie/larp/tree/stock-original); sparse.rs, pieces.rs, cardmem.rs
- Scope / production activation: No new XMEM implementation yet.
- Correctness / benchmark: Original sparse allocator files not yet inspected. No XMEM benchmark yet.
- Upstream: not published
- Remaining work / blockers: 9.P0.4, 11.P0.2, 11.P0.4; RADV/vkd3d sparse support and fences.
- Next concrete action: Compare allocation granularity and budget accounting; test sparse allocation capability and fence-safe reuse.

## 11.P1.2 — GPU-resident mip streaming

- Status: NOT STARTED
- Branch / revision: — (not implemented)
- Source: [CNF/Larp stock-original](https://github.com/gamingwithhomie/larp/tree/stock-original); mips.rs, texheap.rs
- Scope / production activation: No new XMEM implementation yet.
- Correctness / benchmark: Original mip/heap files not yet inspected. No XMEM benchmark yet.
- Upstream: not published
- Remaining work / blockers: #313, 8.P0.2, existing texture pools; quality, residency, generation and lifetime.
- Next concrete action: Inspect source and XMEM mip ownership, measure retained CPU copies; preserve exact textures.

## 11.P1.3 — Individual pipeline cache blobs

- Status: PRODUCTION / FUNCTIONAL CI PASSED
- Branch / revision: [perf/phase11-ordinary-pso-blobs-20261205](https://github.com/tommiehansen/VIctory-xmem/tree/perf/phase11-ordinary-pso-blobs-20261205) / d2b9b372338e6f5f8d0b3bee52bbcd2583e03b22
- Source: [CNF/Larp stock-original](https://github.com/gamingwithhomie/larp/tree/stock-original); pipeline/blobs.rs (1a9d2d6), both projects GPLv3. Design inspiration only; existing XMEM cache reused.
- Scope / production activation: VICTORY_PIPELINE_BLOBS=1 opt-in ordinary host PSO path. Separate host fingerprint namespace; bounded validated blobs; existing async writer extracts cached blobs off caller path; corrupt/missing/refused cache falls back to fresh PSO, best-effort persistence; existing prepared title cache and default monolithic path unchanged.
- Correctness / benchmark: New pure roundtrip/corruption test and native D3D12 PSO create/restore/corruption fallback fixture with 8 ABBA/BAAB paired driver creation blocks. [CI 47541125230](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47541125230) passed: roundtrip and corruption fallback exact fixture; eight paired driver creation blocks 1.725→4.975 us medians (+184.8% paired; 0/8 wins), WARP. No verified benefit yet; no upstream publication for this lower-priority candidate. CNF historical 5.35 GB/79 s serialization not XMEM evidence.
- Upstream: not published; cached creation regressed, no demonstrated net serialization benefit.
- Remaining work / blockers: Actual compile and native creation gate, cached vs uncached net costs including filesystem and serialization, concurrency/retained PSOs, real production activation and AMD driver coverage.
- Next concrete action: Read CI, correct failures; publish functional draft; measure full library vs per-PSO end-to-end cold and warm cost, default fallback and exact dispatch output.



**2026-12-05 follow-up:** Parked: preserve branch and evidence; no new work absent materially better steady-state hypothesis.

## 12.P0.1 — Descriptor-induced register spilling and canonical hints

- Status: PROTOTYPE
- Branch / revision: perf/phase12-canonical-slot-hint-20261205 / `6b65fb4237235f5f98238a2fc24ce0d3ffee09e1`
- Scope / production activation: Sixth arm in existing Phase 10 lookup fixture: masked hint, exact full key (ID + generation) and nonzero key, fallback to carried cuckoo lookup, immutable 8 MiB slot-key table; independent per-slot and dependent-chain oracles, stale/zero/invalid/retained-generation cases. Actual CPU resolver hint decision census extends existing direct-index diagnostics. No live GPU hint path yet.
- Correctness / benchmark: [CI 47542038788](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47542038788) Quick/Standard queued (640/1280 exact timed rows, 12 per-slot oracle rows, 16/32 snapshot-prep rows). [Homecoming OVERNIGHT](https://github.com/ChainedTears/Homecoming/blob/main/docs/OVERNIGHT.md#L699-L740): SGPR spilling in 921/2512 compute, 874/2113 pixel, 221/1722 mesh; ~318 pre-schedule SGPR vs console 106; 12,771/~80k spill instructions in one program. NIR CSE combines descriptor loads, ACO does not rematerialize them; disabling NIR LICM did not reduce spills. [#329](https://github.com/lobomfz/VIctory-xmem/pull/329) reports 37% of scalar ALU frame-wide for record resolution, not 37% of frame time.
- Upstream: not published
- Remaining work / blockers: 10.P0.1/#601, 10.P0.2, 10.P1.3, 11.P0.3, 8.P1.1/#598; immutable benchmark is not proof of coherent publication. Canon::holds uses CPU-only AtomicU64 keys; GPU table must publish only after descriptor readiness, use complete key and fence-protected slot retirement, account for rest/reuse and failed cuckoo insertion. No arbitrary live key reuse. GPU hit rate and NIR/ACO stats not available.
- Next concrete action: Read new CI. Compare mode 5 to carried, direct and resolved; capture CPU hint counts (not GPU rates). Design fence-held slot-key snapshots/shared prepared table first; prototype guarded GPU lookup only after visibility proof. Measure actual NIR/ACO rematerialization, SGPR/VGPR and spills on same shader corpus; do not extend LICM live ranges blindly.


**2026-12-05 follow-up:** [CI 47542038788](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47542038788) Quick 640 timed rows/160 paired blocks; Standard 1280/320. Six lookup methods; all 96 snapshot-versus-carried blocks improved. Standard 16-step uniform/clean divergent/mixed divergent paired delta: carried vs hash +1.6/+2.3/+1.8%; direct vs carried −20.2/−36.4/+8.5%; snapshot −47.9/−62.8/−62.9%; packed −19.4/−36.4/+10.7%; hint −18.3/−36.5/+9.8%. Quick hint 16-step clean uniform/divergent −17.25/−28.8%, mixed −0.93/+9.39%. Mixed valid hints 56.25% of keys, packed 50%, clean 100%; not GPU wave-weighted hits. Standard snapshot prep medians 0.5782/0.48475 ms (clean/mixed), Quick 33/26.55 us. Generic live-key hints parked pending actual hit coverage/divergence/break-even; prioritize #601 prepared snapshots and GPU-local metadata. Next: matched final ACO ISA, SGPR/VGPR allocations and spill traffic; no driver rematerialization patch yet.

## 12.P0.2 — Pathological shader execution and redundant iterations

- Status: RESEARCH
- Branch / revision: —
- Scope / production activation: Inspected XMEM lower.rs iteration_limit (128 pixel, 256 vertex/mesh, 4096 compute) and resource.rs waterfall_shape (single self-loop with two predecessors, retry mask/EXEC proof). Existing caps unchanged.
- Correctness / benchmark: Source documents prior seconds-long bad loops and GPU resets; current distribution not measured. No new performance or correctness claim.
- Upstream: not published
- Remaining work / blockers: #20/#531 and existing LOOP_PROBE; distinguish genuine long loops from wrong memory, stale bindings and masks; no cap reduction, dropped work or quality shortcuts.
- Next concrete action: Read actual probe and #20/#531, correlate hash + stage + loop site with missing memory and timestamp data; instrument unsupported multi-block/nested waterfalls and confirm exact outputs before transformation.


**2026-12-05 follow-up:** Production diagnostic branch `perf/phase12-loop-iteration-diagnostics-20261205`, `91f5f8cf0f199fad26597d7faee26e7fc179d68f`: selected shader hash, latch thresholds 16/64/256/1024/4096, missing-resource count and timestamped direct/indirect dispatches; original exit and cap unchanged. Shared counter deltas are not isolated dispatch histograms. [CI 47543116410](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47543116410) passed layout test and diagnostic/non-diagnostic compile; external DXIL-folder probe ignored, no execution proof. Not yet upstream. Next: capture a1b20bc47e3c9597/e8c962358d862e3f from #20, verify counters/timestamps, fix root cause without cap reduction.

## 12.P0.3 — Native RDNA execution

- Status: RESEARCH
- Branch / revision: —
- Scope / production activation: Read entire Homecoming NATIVE-CS.md including evening progress, rdna3.py, resolve.py, pack.py, test/run.sh, native_cs_census.rs and Mesa patch. Evening implementation uses translated stub + native marker and resolves descriptors in shader, not original per-dispatch-copy plan. Dynamic bindless support was required for second program; older static-only claim superseded.
- Correctness / benchmark: [Native CS](https://github.com/ChainedTears/Homecoming/blob/main/docs/NATIVE-CS.md): 2664/2682 mechanically assembled gfx1151, 81.9% of profiled compute time; two real shaders ~10%/~21% faster, ~4% compute coverage, no FPS gain; residual ULP differences. External gfx1151, not GFX11/GFX12. No XMEM implementation yet.
- Upstream: not published
- Remaining work / blockers: 12.P0.1, 10.P0.1, 9.P1.2; ISA encoding/hazards, descriptor format/stride, root ABI, exact fallback and cache separation, float mode, GPU reset risks; check license and source provenance. No game-derived binaries/assets published.
- Next concrete action: Start synthetic compute on GFX11 then GFX12 with explicit allowlist, actual hazard and ABI tests; driver/native binary validation; exact integer outputs and justified FP tolerance; prepared descriptors to reduce resolver cost. Profile broad coverage before scale.


**2026-12-05 follow-up:** Reviewed Homecoming rdna3.py/pack.py and GPLv3 license; assembler targets gfx1151. No GFX11/GFX12 execution implementation yet. Next: safe allowlisted GFX11 encoding/ABI prototype, explicit hazards and descriptor binding validation, architecture gate and translated fallback; then separate GFX12 verification. No source assets copied.

## 12.P0.4 — Event-driven GPU ownership / migration elimination

- Status: RESEARCH
- Branch / revision: —
- Scope / production activation: Link existing 11.P0.1/2, 11.P1.1/2, 9.P0.3/4, 8.P1.2, 9.P1.2; narrow heavily used resource family first. Existing CNF reference design and XMEM residency paths remain intact.
- Correctness / benchmark: [#596](https://github.com/lobomfz/VIctory-xmem/pull/596) external patched RX9070XT RT-on 4K FSR performance: 82% promoted pages touch-demote, 76ms max root-reservation hold, 34.3→5.1 moves/frame, 25.63→27.04 FPS, 1% lows 6.77→8.95. Split alone neutral; sticky gate primary, median GPU busy unchanged. Not native-target measurement or proof of new XMEM architecture.
- Upstream: not published
- Remaining work / blockers: #596/#552/#303/#356/#368, CNF heapfeed/pager/pieces/streamed/bufobj; missed write notification, aliasing, immutable upload/fence lifetime, VRAM budget and RADV unified memory. Avoid duplicate residency policy.
- Next concrete action: Map resource write/ownership transitions and add independent missing-write oracle; begin with immutable geometry or GPU-owned fill, compare cumulative sticky baseline with actual migrations, critical waits, VRAM and exact output.


**2026-12-05 follow-up:** Reviewed CNF stock-original heapfeed/pager/pieces/streamed/bufobj; placement, unlock/release and immutable generations need title-specific proof. XMEM watch::stream_completed is an existing real notification from storage and xmem page writes. shadow update_free uses write watch and sampled refresh_check; nothing_new skips need independent missed-update oracle. Next: instrument storage-fed read-only geometry, prove allocation/generation/release/alias behavior before GPU-only ownership; coordinate #596/#552/#303/#356/#368. No production ownership change yet.

## ACTIVE BREAKTHROUGH QUEUE

All 33 tracks and A/B/C tier classifications remain. Allocate approximately 20% effort to completing existing PRs and 80% to breakthrough architecture; GPU execution graphs first, followed by native AMD execution, semantic compiler, resource ownership and descriptor production completion; continue near-complete independent PRs in parallel. User workstreams A–E map onto the existing 33 tracks: A native ABI (current A/C), B semantic GPU pass compiler (current B), C GPU graphs (9.P0.2/9.P1.1/9.P1.3), D resource generations (current D), E HWRT architecture (8.P1.3/11.P0.4).

| Workstream | Independently actionable milestones |
|---|---|
| A — Register pressure / descriptor architecture | A1: #606 block-local descriptor reuse; compare final GFX11/GFX12 RADV/ACO SGPR/VGPR allocations, spill/scratch, occupancy and execution against matched baseline and #542. A2: selective rematerialization and late materialization; retain exact wave semantics. A3: #601 production activation, concurrent leases, late-update oracle, broader validated prepared tables and paired net cost. Generic hints/direct/packed indexing parked after mixed divergent regression. |
| B — Pathological shader execution | B1: execute loop milestone oracle (CI 47545825132); validate counter semantics, then inspect #20 shaders a1b20bc47e3c9597/e8c962358d862e3f. B2: reproduce and fix actual termination/stale resources/EXEC/waterfall issues; exact output and fewer redundant iterations; never lower caps to hide faults. |
| C — Native RDNA | C1: narrow allowlisted GFX11 native compute backend with encoding/hazards, descriptor and memory ABI, synchronization, cache identity, floating-point semantics and fallback. C2: independent GFX12 validation; expand by measured GPU time. Homecoming's two faster shaders did not improve overall FPS; prioritize expensive families. |
| D — Event-driven GPU ownership | D1: existing storage completion events, audit missed writes on streamed read-only geometry. D2: explicit generation, alias, release and fence tracking before immutable GPU-local placement. D3: eliminate proven redundant refresh/readback/migration; compare exact output, bytes, waits and net cost under streaming pressure. |

| E — GPU execution graphs | 9.P0.2/9.P1.1/9.P1.3: quantify recurring dependency-compatible pass families (#369); prove intermediate-data and dispatch-boundary elimination, not mere submission batching; compare fusion, DGC, persistent compute and supported work graphs against exact oracles. |
| F — Complete HWRT architecture | 8.P1.3/11.P0.4: #591 physical traversal/build evidence; do not duplicate LOCKhart07 #468. Reconcile native allocation, hit-for-hit correctness, redundant builder work and #20 malformed-node diagnosis against the actual merged foundation. |

Acceptance: actual activation, independent correctness, representative coverage, paired net CPU/GPU cost, measured frame-time contribution where available. Quick screening and Standard acceptance with revision-pinned ABBA/BAAB; compile-only architecture-specific evidence is not GPU execution. Cumulative compatible-stack validation at native 1440p RX9070XT and native 1080p RX9060XT 16GB, RT on/off separately; no upscaling/frame generation or quality reduction. Physical hardware not blanket PR readiness gate. No upstream merges or force push. Park repeatedly unprofitable hypotheses.

## Priority and critical-path evidence (2026-12-05)

Tier A: breakthrough architecture and GPU-heavy transformations; Tier B: valuable existing production candidates; Tier C: conditional/lower expected impact, not abandoned. Effort is qualitative remaining-work estimate, not a deadline. Coverage and savings are unknown unless measured for the actual target; fixture deltas are not frame savings and overlapping tracks are not additive. At 23 FPS, 60 FPS requires 43.48→16.67 ms (26.81 ms saved). Do not promise 20–40 FPS without cumulative actual target data. Homecoming's async/barrier controls (28.9 vs 28.6 FPS; 1397→648 barriers without measurable gain) are research constraints from supplied brief; verify before repeating under a different hypothesis.

| Track | Tier | Critical-path coverage evidence | Maximum plausible frame saving | Remaining effort | Measured net result (scope) | Evidence quality |
|---|---|---|---|---|---|---|
| 8.P0.1 | B | Unknown title eligible list frequency | Unknown; 0.449 ms saved per 4096-draw fixture, not per frame | Medium | CPU translation −19.6%; WARP submit −4.3% | Native fixture |
| 8.P0.2 | B | Unknown eligible texture uploads/overlap | Unknown; WARP net regression | Medium | Prep −28.1%, WARP total +1729.4% | Exact software |
| 8.P0.3 | B | Unknown quant24 BLAS frequency/size | Unknown; 2.15 ms saved per 1 MiB isolated mapped-read fixture, not per frame | Medium | Read −59–63%; net BLAS unknown | CPU/WARP |
| 8.P1.1 | B | Unknown hot-loop coverage; Homecoming LICM negative | Unknown; 0.032 ms in WARP fixture | High | LICM −1.23% paired WARP | Exact software |
| 8.P1.2 | B | Unknown GPU-owned fill frequency | Unknown | Medium | Planner only | Prototype |
| 8.P1.3 | B | Unknown refit frequency | Unknown; fixture not frame | Medium | Refits −55.9–76.3% on combined stack | Native CPU |
| 9.P0.1 | A | No XMEM hot PSO capture | Unknown | High | Profiler only | Instrumentation |
| 9.P0.2 | A | Production HWRT sanitation admission in #634; actual coverage pending | Unknown | High | 128→1 synthetic; mixed timing | Exact software |
| 9.P0.3 | A | #596 external migration stalls; overlap with 12.P0.4 | Unknown for XMEM; no additive estimate | High | No independent net measurement | External gameplay |
| 9.P0.4 | A | Unknown GPU-local eligible working set | Unknown | High | Exact placement fixture only | Software |
| 9.P1.1 | C | Historical compatible full-state matches 0–1%, verify | Unknown; conditional | High | No independent measurement | Research |
| 9.P1.2 | A | Unknown real shader address eligibility | Unknown | High | #467 CPU −12.45%; not GPU time | CPU + scoped Vulkan |
| 9.P1.3 | C | Homecoming async 28.9 vs 28.6 FPS; no broad hypothesis | Unknown; no measured meaningful improvement | High | No XMEM overlap evidence | External |
| 10.P0.1 | A | #329 identifies descriptor resolution; #601 production coverage unknown | Unknown; 40.1 ms saved in bulk WARP fixture not frame | High | 59.321→19.220 ms WARP lookup, production net unknown | Exact software |
| 10.P0.2 | A | CPU direct census only; linked 12.P0.1 | Unknown | High | Clean −41%; mixed divergent +2–3.8% | Software |
| 10.P0.3 | A | Hot shader distribution missing for XMEM | Unknown | High | No net improvement measured | Research |
| 10.P0.4 | A | Mesh occupancy potential; actual coverage unknown | Unknown | High | Structural counts, mesh GPU execution skipped | IR |
| 10.P1.1 | A | Unknown producer/consumer opportunity and driver DCE | Unknown | High | None | Research |
| 10.P1.2 | A | Unknown safe pixel family coverage | Unknown | High | None | Research |
| 10.P1.3 | A | Unknown metadata locality | Unknown | High | Placement fixture only | Software |
| 11.P0.1 | A | #596 external CPU/GPU ownership evidence; actual resource coverage missing | Unknown; overlap 12.P0.4 | High | None in XMEM | Source research |
| 11.P0.2 | A | External pager architecture; XMEM coverage missing | Unknown; overlap 12.P0.4 | High | None | Source research |
| 11.P0.3 | A | Prepared table overlap #601 | Unknown; no additive estimate | High | See #601 | Source research |
| 11.P0.4 | A | Native RT sizing; title coverage unknown | Unknown | High | None | Research |
| 11.P0.5 | A | Shader replacement corpus not audited | Unknown | High | None | Research |
| 11.P0.6 | C | Homecoming async near-neutral; independent transfers still conditional | Unknown | High | None | Source research |
| 11.P1.1 | A | Sparse working set coverage unknown | Unknown; overlap 12.P0.4 | High | None | Research |
| 11.P1.2 | A | Unknown immutable mip reuse/traffic | Unknown; overlap 12.P0.4 | High | None | Research |
| 11.P1.3 | C | Startup/cache stalls only; steady-state coverage unknown | Unknown; no demonstrated saving | Medium | WARP cached create +184.8% | Native software |
| 12.P0.1 | A | Homecoming spill counts, #329 37% scalar ALU; not frame share | Unknown; 16% instructions in one expensive shader are spill traffic, not time | High | Snapshot −62.9% mixed divergent; hint +9.8% | Exact WARP lookup + external #329 |
| 12.P0.2 | A | Historic seconds-long loops; current frequencies unknown | Unknown | High | None | Source research |
| 12.P0.3 | A | 81.9% external profiled compute time mechanically assemblable; not runtime coverage | Unknown; two shaders ~4% compute × 10–21% speedup, no overall FPS gain | Very high | External −10%/−21% per shader, FPS flat | External physical gfx1151 |
| 12.P0.4 | A | #596 external slow-frame root-lock contribution; 82% touch-backs | Unknown; external 25.63→27.04 FPS implies ~2.03 ms reciprocal mean interval difference, not isolated architecture gain | Very high | External +1.41 FPS, 1% low +2.18 FPS | External gameplay, non-native setup |

## Maintenance

Audit all upstream/fork open PRs, newer CI jobs and actual logs; immediately publish functional experiments as upstream drafts, remove draft status when meaningful measured improvement and correctness are established without material unresolved regression; physical AMD not mandatory for readiness, but label software evidence and preserve dependency order; preserve independent revisions, no force push or upstream merge. Keep exact output gates. #467 rejected-case proof completed with revision/case/input/binary-digest-bound oracle; generic gate remains strict; whole-corpus coverage remains outstanding. #572 single-thread results require matched controls; #579 retain backlog/lock-tail verification. #565/#581/#585/#586 and every other open PR remain in scope. Update this ledger on every meaningful revision or completed evidence; never erase an unfinished track.

2026-12-05 live audit: 43 open upstream PRs (8 drafts), 8 open fork PRs (all drafts) returned by author-filtered search. #585 external review identifies unconditional scheduling, stale title, threshold fixture mismatch and no repeatable gain; investigate and retain draft. #602 latest results remove major build-only regression; #595 isolated read gain not yet net BLAS proof. CNF source LICENSE is GPLv3; confirm XMEM compatibility and attribution before any source reuse. No source copying or gameplay gain claimed. Phase 11 overlaps explicitly with existing tracks, and no existing track is retired.

2026-12-05 follow-up: #585 head cf961138 now opt-in VICTORY_REFRESH_PRIORITY=1 with actual 4 MiB predicate and corrected fixture, title/body and Kal0s response. [CI 47540548290](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47540548290) running; no repeatable gain established, retain draft. #595/#602 descriptions updated with completed evidence; readiness blocked by net BLAS/stack validation respectively. Hourly monitoring updated to all 29 tracks. #604 created as draft; audit and publication branch separate. Four new CI runs confirmed in progress; no completion asserted.

2026-12-05 Phase 12 update: #602 now ready on GitHub; combined #452 CI passed. #585 threshold/parity/all-targets pass; paired dominant −1.58% (6/8), balanced −4.73% (8/8), clean −0.29% (5/8); retain draft until real copy evidence. #604 exact WARP and cost results updated on PR; substantial net regression retained explicitly. PSO cache functional CI passes but cached creation slower in WARP; Tier C, no publication yet. Canonical hint benchmark and diagnostic CPU hit census branch created without changing existing #601 or Phase10 branches. All 33 tracks retained; no upstream merge. Benchmark cumulative compatible revisions, separately RT on/off, and prepare external AMD tests without game assets. Use physical AMD evidence where available, not as blanket readiness gate.

2026-12-05 active queue audit: 44 upstream open PRs (8 drafts), 8 fork open drafts. Reviewed recent workflow listings and priority PRs; no newly qualifying draft found. #602/#467/#469 already ready; #429/#452 unchanged. #601 new production code passes CI; #595 full stack audit launched; loop diagnostics compile/layout passed. #604 external AMD testing, #585 actual copy scheduling, #598 structural transformations, whole-corpus #467 and GPU #469 validation remain open. No new gameplay or physical AMD measurement. Latest audit not exhaustive historical review.

2026-12-05 follow-up: #595 combined audit `8e3a40a13e21b9d8086fe63a774ccdec69dd40aa` [CI 47543601838](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47543601838) passed 34 CPU tests, exact WARP decoder and all-target compile. Net production BLAS preparation/build remains outstanding. #604 external AMD compile [CI 47544270072](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47544270072) passed; no physical AMD timing. Both upstream descriptions updated. #606 upstream draft created: block-local descriptor CSE opt-in 575, independent of #601; [CI 47545058993](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47545058993) 15 optimizer tests and two WARP arms with six exact scalar-buffer cases each. No timing/ACO register evidence. Switch filter originally selected zero tests; corrected head `a5d89d8f64d9302c2ffab638e92f294f45a32217`, [CI 47545725427](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47545725427) running. B: exact loop milestone execution test added at `64a5c909ea9058da5bd5dbc76dbca47844c2b1be`, [CI 47545825132](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47545825132) running; root-cause fixes not implemented. #542 reference: RX6800XT 256→112 VGPR, 4→9 waves/SIMD, 41.4→39.3 ms GPU time in intro; external only. No newly established representative performance gain sufficient for promotion. C/D production implementations not completed in this pass. All 33 tracks preserved.


2026-12-05 execution follow-up (all 33 tracks retained):

- A / 12.P0.1: #606 head `a5d89d8`, [47545725427](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47545725427) 3/3 success: 15 optimizer tests, actual switch parser test, six exact WARP cases per arm. PR description updated. Final production RADV/ACO GFX11/GFX12 allocations, actual activation, instruction/scratch/occupancy and translation costs, interaction #542/#598/#601, and selective rematerialization remain open. No new #601 activation data; retain its existing evidence and prioritize production net-cost/late-update/concurrency, not failed generic hints.
- B / 12.P0.2: fixed missing parent scope in test (`30a87278`); [47546352067](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47546352067) passed actual WARP counter execution at 1,15,16,63,64,255,256,257,1024,4095 iterations and compilation checks. #20 describes two pathological shaders and suspected bad BVH nodes despite relatively few missing-page faults. Root cause, timestamps and affected-shader reproduction not yet validated. No cap reduction.
- C / 12.P0.3: implementation branch `perf/phase12-native-gfx11-first-20261205`, `f3a93a97` actual opt-in RADV native-binary compile hook restricted to exact embedded synthetic SPIR-V, GFX11 wave32, expected ABI; fallback normal compiler, isolated cache-disabled test process. Host descriptor ABI, explicit wait instructions, integer XOR kernel, Vulkan reference shader, independent exact CPU oracle and paired external harness. Homecoming reference pinned `fdbd7d395300c6cccfe4ad0e46d8038152ae30c5`; no general title shader integration, FP or GFX12 claim. CI 47546989234 failed disassembly filter, `95ea7478` made actual disassembly visible; 47547542443 assembled gfx1100 but canonical LLVM names buffer_load_b32/store_b32 did not match dword filter. Fixed in `5aae60e3`, [47547663410](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47547663410) running. Mesa hook compile and actual GPU activation still unverified. Next: finish build, reference execution on supported device, expand only verified hot families with float/wave/ABI/cache/sync gates.
- D / 12.P0.4: #608 draft, `perf/phase12-event-dirty-shadows-20261205` head `d916b93d`. Actual production dirty publication and drain path uses weak per-copy owners, one pending notification per dirty generation, existing staging/send/fence machinery. Opt-in only. First CI 47546769331 passed 2 tests but log-line count failed; corrected gate and [47546793728](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47546793728) passed. CPU model 8 paired blocks each: 64/1 dirty 12.40→4.95 us (−60.0%), 1024/1 280.70→8.65 us (−96.9%), 8192/1 2099.925→5.50 us (−99.7%), all 8/8 wins; 25% dirty +23.2/+7.3/+6.2%; all dirty +36.3/+34.3/+32.6%. Absolute numbers are medians of block arm medians; percentage is median paired change. Model baseline scans Arc rather than Weak and candidate omits final sort; no frame or actual upload timing claim. Next adaptive admission, production upload measurements, storage completion integration, immutable GPU-local generations, page aliases, memory pressure and actual migration/readback elimination. No new residency policy.
- #585: actual mapped copy fixture `7f43982a`, [47547263862](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47547263862) in progress. Actual take_all/copy_mapped path, exact bytes and 8 ABBA/BAAB blocks dominant/balanced/clean. PR updated. #595: full stack evidence preserved, inspected production prepare_triangles/execute_blas_batch/flush_blas_waves; end-to-end mixed DXR fixture not yet implemented. #604 external AMD test prepared earlier; no repeated WARP regression. #598/#467/#469 still open; no fresh equivalence or mesh execution evidence.
- Audit: 45 open upstream author PRs (9 drafts before #608, now 46/10), 8 open fork drafts. Reviewed nine upstream draft descriptions/heads, latest CI and priority results; did not finish exhaustive historical comments/artifact review or resolve all fork drafts. #429/#452/#602 unchanged. #606/#604/#601/#595/#585/#598/#586/#584/#574/#608 remain drafts: respectively actual ACO/net cost, AMD detile net, production binding/lifetime, mixed BLAS net, mapped copy evidence, structural gains, actual packed FP16 and exceptional values, targeted fold execution, subgroup execution, dense queue regression. Fork #6–13 tooling drafts need exact supersession/dependency and latest CI review; avoid duplicate PRs. No qualifying new ready transition demonstrated. No upstream merges, force pushes or gameplay claims.

Latest follow-up: #585 [47547263862](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47547263862) passed 96 actual mapped-copy samples and byte-exact oracle. Dominant 296.60→264.60 us, median paired −4.63% (6/8); balanced 487.20→484.80 us, −3.92% (7/8); clean 67.25→71.40 us, +8.02% (3/8), priority cannot activate in clean control. Noisy controls/modest absolute benefit; #368/#308 interaction outstanding, retain draft. Description updated. Native CI 47547663410 assembled/disassembled both gfx1100/gfx1101 but stopped at unavailable cmp in minimal Fedora container; strict binary comparison moved to Python in f6df4ce167f13b75c2378ca4ad0891afb5c6e333. [CI 47547900537](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47547900537) in_progress. Driver compilation and execution not established. Hourly automation update returned success; schedule preserved.


### 2026-12-05 — upstream and CNF architecture continuation
- Current upstream main `49f5f9e8fb498aa017b7b081ad4778dc833b72e0`; #467 merged as `83ccd7fd8af4fb486e459f2a23ab3eb348bf08d6`. Use current merged page-reuse code as baseline for future incremental addressing work, not a duplicate PR. #399/#545/#546/#572 also merged. Inspected recent merges, first page of open upstream PRs, fork open PRs and existing phase branches. Full historical review not completed. #429/#452/#602 untouched.
- 8.P0.3 / #595: actual production mixed BLAS fixture on validated combined HWRT stack, audit `5c73b868c16d826a5e66b980c78e5d3281dbf3c4` branch `audit/phase8-quant24-blas-net-20261205`. Eight geometries from 3 to 49152 vertices, 0/4/8 refits, same production prepare/execute path, synchronous fence, 8 ABBA/BAAB blocks per workload, activation/build/refit counters, independent analytic RayQuery hit/miss/primitive/distance oracle. Small geometry CPU fallback included. [CI 47548814056](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47548814056) running; DXR skip is not net evidence. PR description updated; draft until verified net benefit.
- 12.P0.4 / #608: extended existing PR, head `fe17d1f361d4a45e93b27ef8f0552897917d5ed4`, adaptive bounded weak queue (max(4, registry/8)), dense scan and next-epoch publication, dedup and ordering; original disabled path preserved. Production-path benchmark 64/256/1024 shadows, 1/quarter/all dirty, actual upload prelude, fences and exact full readback, four submissions per sample. [CI 47549087814](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47549087814) running. Earlier dense model regressions remain unresolved until measured. Updated PR description with revision and CNF attribution. No immutable placement or migration elimination implemented yet.
- 12.P0.3: [CI 47547900537](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47547900537), `f6df4ce167f13b75c2378ca4ad0891afb5c6e333`, passed GFX1100/GFX1101 assembly/disassembly, exact code comparison, reference SPIR-V interface and complete pinned Mesa 26.3.1 RADV compile/link. Physical execution and title integration remain unverified; no default enablement.
- Existing tracks 11.P0.1/2/3, 10.P0.1/3 and 12.P0.1/4: inspected CNF/Larp source by gamingwithhomie at [85b5b41](https://github.com/gamingwithhomie/larp/commit/85b5b41a99d7685823ce43854b5f524f3109f536): finals.rs, streamed.rs, bufobj.rs, tablefill.rs, draw.rs, heapfeed.rs, shaders/replace/README.md. Adopt independently implemented principles, not assets. Immutable ranges require placement/release and lock lifecycle, not merely storage completion; invalidate on layer writes, alias/remap, reuse and GPU writes. Use diagnostics checksum/differential proof before skipping refresh. Prepared tables require transient fill/bind identity or persistent descriptor-copy generation and correct original fallback (never CNF-style unknown-draw omission). Direct CBV access requires actual range/offset/alignment and fence-held lease, not hardcoded heap indices. Coordinate #368/#596/#562 and #601/#606/#352 with merged #467. No new phase or duplicate tracks. #601 broader production binding, #606 ACO metrics and #585 interactions remain open; generic hints/packed indexing parked. No new ready transition or gameplay FPS claim.

Latest CI follow-up (2026-12-05): #595 mixed production benchmark 47548814056 release compile succeeded but native process crashed with STATUS_INTEGER_DIVIDE_BY_ZERO 0xc0000094 before any oracle/timing samples. Root cause not established; audit-only diagnostic commit `7d09f47a73287b907fa633fe67b702edf9b5f8c4` logs host, DXR tier, manager/empty TLAS and batch/oracle stages, [CI 47549794652](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47549794652) running. Do not mask crash or interpret as decoder regression until localized. #608 actual WARP production-path [CI 47549087814](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47549087814) at fe17d1f passed 288 exact uploads, generation test and all-target diagnostics. Four synchronous fenced submissions/sample, 8 paired blocks/workload. Baseline→adaptive medians (ms), median paired change, wins: 64/1 .4167→.39935 −2.94% 6/8; 64/16 .63935→.6424 +.72% 3/8; 64/64 .8625→.880975 +2.85% 3/8; 256/1 .408225→.405925 +1.46% 3/8; 256/64 .9307→.923125 −.80% 4/8; 256/256 1.88805→1.92035 +1.16% 4/8; 1024/1 .5002→.430375 −15.53% 8/8; 1024/256 2.200775→2.1681 −.99% 5/8; 1024/1024 6.847175→6.8302 +.37% 4/8. Earlier model and current production workload are not directly comparable; dense net effects small on current fixture. Correctness follow-up `cfc4b932a6cf0beddbc656479905327bb3b800aa` preserves actual registry insertion order rather than allocation ID under concurrent creation; [CI 47549854007](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47549854007) running. Retain draft until current head validated and benefit/ordering gates established. Both PR descriptions updated. Hourly automation update succeeded, cadence unchanged.


## 2026-12-05 latest PR completion and breakthrough handoff

- #608 promoted from draft, head cfc4b93 [CI 47549854007](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47549854007), 288 exact production upload samples, concurrent generation/ordering checks pass. Latest paired medians: 64/1 −2.94%, 256/1 −3.50%, 1024/1 −7.57% (7/8 blocks; 0.067 ms per four submissions), 1024/256 −0.47%, 1024/1024 +2.02%; worst dense +2.20%. Opt-in retained. No actual FPS claim. Complete immutable generations, not just dirty queue.
- Fork #6–13 closed as redundant drafts, not merged; all original branches retained. #568 contains all 62 fork-stack file paths, with three changed file statistics from later changes; not byte-identical proof. #568 and #322 still conflict with current main; reconcile stack and validate integration. Reopen fork review if any independent functionality is missing.
- #606 non-force synchronization 27544fe with current main 49f5f9e, adapted to upstream ExprTable scratch optimizer, mergeable. [CI 47551301725](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47551301725) all 3 passed, logs confirm 16 optimizer tests, focused local reuse and switch parser tests and two WARP shader output arms. Actual final GFX11/GFX12 ACO register and performance gate remains.
- #574 non-force sync 35afcbe, preserve upstream page reuse/cache behavior, mergeable. [CI 47551570932](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47551570932) pending. Actual native subgroup parity/timing remains.
- #601 non-force sync d39133f, preserve upstream scan cache and UAV-only refresh behavior, mergeable. [CI 47551796729](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47551796729) pending; no new performance or production binding evidence. Complete actual activation/late updates/concurrent leases/net cost.
- #595 diagnostic 47549794652 localized crash to zero-instance TLAS construction before Quant24. Audit branch 3b449bf compares original with valid masked sentinel; [47551107994](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47551107994) masked sentinel built successfully, then manager initialization returned None before oracle. Latest 304973c adds HRESULT and exact stage logging; [47551875166](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47551875166) running. Neither sentinel oracle nor 96 mixed BLAS samples validated yet. Production PR unchanged, stack still blocked. Fix actual failure, not gates.
- Full metadata snapshot: 39 open upstream (30 ready, 9 drafts), 0 open fork drafts. Conflict-free: #610 #609 #608 #606 #604 #601 #599 #598 #586 #585 #584 #582 #581 #580 #579 #574 #539 #381 #356 #313 #312 #308 #303 #222 #217. Conflicting: #602 #595 #568 #565 #547 #469 #452 #429 #408 #404 #402 #352 #351 #322. This is mergeability metadata, not exhaustive new-head CI/review/log validation. HWRT #429/#452/#602 untouched: dependencies remain unresolved; reconcile after actual foundation changes, never force-push or merge upstream.
- 11.P0.5/12.P0.2 source study: CNF/Larp gamingwithhomie/larp stock-original 85b5b41, crates/larp-shader/src/emit/by_hash/code.rs defrag relocation optimization replaces repeated lane walks with one traversal per wave, preserving round boundaries and capped output. Independently implement semantic transformation with generated input fixtures and exact output; no title assets or copying proprietary shader code. No new architecture implementation or frame-time evidence in this audit.
- Preserve all 33 tracks. Source-pinned attribution for Homecoming and CNF; extend actual native descriptor ABI, immutable generation proofs, GPU graphs and HWRT milestones. All nine remaining drafts retain their concrete gates. Prioritize radical work over repeatedly reporting minor changes.


## 2026-12-05 — breakthrough implementation cycle (70/30 target)

- Preserve all 33 tracks, prior evidence, dependencies and ACTIVE BREAKTHROUGH QUEUE. User workstreams A native ABI; B semantic compiler; C immutable Shadow generations; D prepared descriptor tables/CBV; E GPU graphs; F HWRT. A/D and B have actual new code; C/E production implementation and full F integration remain incomplete. No gameplay FPS measurement.
- A/D / 12.P0.3: `perf/phase12-native-prepared-abi-20261205`, commit [3745f1d89cdbd9be7a412f2e7a14af96cfa2e101](https://github.com/tommiehansen/VIctory-xmem/commit/3745f1d89cdbd9be7a412f2e7a14af96cfa2e101), based on f6df4ce1. Native GFX11 kernel dynamically chooses one of four host-prepared descriptor pairs using group ID, separate per-dword bounded loads/stores, distinct backing data/ranges, independent reference Vulkan/CPU oracle, external ABBA/BAAB runner. [CI 47553867277](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47553867277) passed gfx1100/gfx1101 assembly/disassembly, exact binary comparison (SHA256 7776e1124d9c60882dc7817f86bf38bcba49fe113ca40b08cce7c43b636d12d3) and patched Mesa RADV compilation/link. NOT actual native dispatch execution or #29 proof on hardware. No GFX12 or production #601/#606 integration. Next execute on real GFX11 and validate bounds at all bank boundaries; extend GFX12 separately. Homecoming attribution pinned fdbd7d395300c6cccfe4ad0e46d8038152ae30c5 docs/NATIVE-CS.md.
- B / 11.P0.5, 12.P0.2: `perf/phase12-semantic-relocation-scan-20261205`, commit [bbfefcc1f3d43a2c22a8678dd08342b9d062de7f](https://github.com/tommiehansen/VIctory-xmem/commit/bbfefcc1f3d43a2c22a8678dd08342b9d062de7f). Original GLSL baseline repeats linked walk per lane; candidate single walk preserves 64-block round boundaries, direction, capacity, output ordering, cursor/visited/count. Generated immutable heaps only; independent CPU permutation oracle; 32 heaps, both directions, mixed caps and empty/limited cases. Source inspiration CNF stock-original 85b5b41a99d7685823ce43854b5f524f3109f536 crates/larp-shader/src/emit/by_hash/code.rs CS_DefragHeap_ComputeRelocations; no copied game shader. [CI 47553785263](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47553785263) Quick and Standard both passed: 144 exact samples on software Vulkan llvmpipe. Standard job 145779176360: 65 blocks 0.27869075→0.0709745 ms (paired −74.05%); 512 0.914405→0.24816875 (−72.41%); 4096 2.480782→0.6857975 (−70.39%); 24/24 paired block wins. Submit+wait medians 0.35227275→0.173526, 1.0109055→0.36602275, 2.6034315→0.81975625 ms, paired −55.41/−64.17/−67.83%. Quick job 145779176573 −77.51/−73.37/−73.77%, 12/12 wins. This isolates scan stage, not atomic allocation or production compiler replacement; no physical AMD/FPS inference. Next prove title shader semantics/eligibility and integrate before promotion.
- #322 reconciled without force: c5df42b22a2b343444b4c751bdae2fb25ee8c890, main 49f5f9e8fb498aa017b7b081ad4778dc833b72e0. Three-way blob comparison, exact applicable source hunks, preserved current policy, scoped benchmark runner allowlist and launcher switch regression test. #568 reconciled as incremental integration on #322, 0b9da4d23f5483207e0840f35e3c2b7a9ec4f526, 61 delta paths, zero unresolved conflicts, preserves upstream checks and scoped portable source policy. Both GitHub mergeable=true. #322 CI 47554282446; #568 47554483608/47554483627/47554483583 pending. Former fork consolidated stack cf40ea3f3a4e0de75a1161c960fc30856dd883e7 vs new #568: original 62 changed paths included, 59 byte-identical; remaining PROGRESS.md removes outdated guidance references, auto_pr.py repairs rounds-per-arm vs paired blocks, test_v4.py tests repair. No missing fork functionality identified by this comparison; full post-reconciliation CI still required.
- #574 CI 47551570932 success (two actual selected tests passed); #601 CI 47551796729 success (four actual selected tests passed). #606 47551301725 previously passed; no new final ACO allocation/net performance. Do not remove drafts until representative correctness and performance gates met; synthetic evidence allowed, physical gameplay not blanket requirement. #608 unchanged.
- #595 run 47551875166 both jobs failed: zero-instance TLAS integer divide-by-zero; masked sentinel BLAS/TLAS/floor succeed, command signature fails HRESULT 0x80070057. New independent capability reproduction [0a6a27c120c7b02b5460a84e9400e6d7bff9753b](https://github.com/tommiehansen/VIctory-xmem/commit/0a6a27c120c7b02b5460a84e9400e6d7bff9753b) on audit/phase8-quant24-blas-net-20261205: dispatch-only positive control, constants, SRV, original, reordered and padded signatures with actual remap root; logs HRESULT and debug messages. Separate CI job; strict production manager/24-ray/96-sample gates unchanged. Results pending. Do not claim root cause or performance until verified.
- Full current upstream author PR metadata matrix (39 open, 30 ready, 9 drafts, 27 mergeable, 12 conflicting; zero open fork drafts). Columns PR/head/state/mergeability:

| PR | Head | State | Mergeable |
|---|---|---|---|
| #610 | 9e04126e | Ready | Yes |
| #609 | d08ca784 | Ready | Yes |
| #608 | cfc4b932 | Ready | Yes |
| #606 | 27544fe1 | Draft | Yes |
| #604 | e0f44c1e | Draft | Yes |
| #602 | 2a002f1c | Ready | No |
| #601 | d39133fb | Draft | Yes |
| #599 | 4e6dfd69 | Ready | Yes |
| #598 | 4dc433fe | Draft | Yes |
| #595 | c726fd67 | Draft | No |
| #586 | 3dadd2a0 | Draft | Yes |
| #585 | 7f43982a | Draft | Yes |
| #584 | 75ff409e | Draft | Yes |
| #582 | 07ce1a9e | Ready | Yes |
| #581 | 3aebe86a | Ready | Yes |
| #580 | e35ac10e | Ready | Yes |
| #579 | 38018ad2 | Ready | Yes |
| #574 | 35afcbe8 | Draft | Yes |
| #568 | 0b9da4d2 | Ready | Yes |
| #565 | 5e91341a | Ready | No |
| #547 | 54395407 | Ready | No |
| #539 | 05d8bb6c | Ready | Yes |
| #469 | 9469e2a8 | Ready | No |
| #452 | 4bd7270a | Ready | No |
| #429 | b07015e1 | Ready | No |
| #408 | 79ab0781 | Ready | No |
| #404 | 481ed084 | Ready | No |
| #402 | e4391d3a | Ready | No |
| #381 | f66910f8 | Ready | Yes |
| #356 | 7be46b2c | Ready | Yes |
| #352 | 602f4ee5 | Ready | No |
| #351 | a7cccd12 | Ready | No |
| #322 | c5df42b2 | Ready | Yes |
| #313 | 8627a990 | Ready | Yes |
| #312 | d34f1cb4 | Ready | Yes |
| #308 | 8904c820 | Ready | Yes |
| #303 | 0d36619b | Ready | Yes |
| #222 | 268c1737 | Ready | Yes |
| #217 | 52b3ad4f | Ready | Yes |

Metadata refreshed for each PR; exhaustive review-thread and fresh-head CI/log audit is not complete. No new draft qualified on inspected evidence. Remaining independent conflicts require reconciliation without modifying HWRT dependency order. C: identify explicitly owned immutable streamed geometry, alias/write invalidation and fence retirement before skipping refresh. E: dependency-aware fanout/join graph, actual eliminated intermediate traffic with exact oracle, not submission-only fusion. F: integrate current HWRT stack and investigate BVH traversal. No upstream merges or force pushes. Continue all unfinished tracks.


### Additional architecture implementations in the same cycle

- E / 9.P0.2, 9.P1.1, 9.P1.3: `perf/phase12-dependency-graph-20261205`, [a8cd67d5102d37ca7d29eed25b0815f196b71d44](https://github.com/tommiehansen/VIctory-xmem/commit/a8cd67d5102d37ca7d29eed25b0815f196b71d44). Actual Vulkan decode → visibility/material fanout → join, four dispatches fused to one only for exact same-index dependency graph. Reject observed intermediates, neighbor reads, alias and external-effects flags; actual observed/neighbor workloads execute unchanged fallback and compare all buffer words, unused tails and intermediate sentinels. Three intermediate writes/four reads removed (28 logical bytes/item, not measured bus traffic). [CI 47554992363](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47554992363) Quick/Standard success, 432 exact samples on llvmpipe. Standard eligible median GPU timestamps: n=63 0.0584155→0.016591 ms (paired −72.42%, 8/8 wins); n=2049 0.08843→0.0195325 (−67.09%, 7/8); n=131071 0.620332→0.1564025 (−74.22%, 8/8); paired submit+wait −36.91/−33.79/−52.41%. Quick eligible −75.77/−72.38/−73.28%, 12/12 wins. Largest eligible graph eliminates 3,669,988 logical intermediate bytes. Identical fallback commands show large timing noise (Standard −24.15% to +9.37%, Quick −3.40% to +90.14%); no claim of fallback improvement/regression or production FPS. No general compiler integration, actual title graph coverage or physical GPU evidence. Source motivation #369. Next prove actual command-stream graph dependencies/visibility and attach production family.
- C / 12.P0.4: `perf/phase12-owned-geometry-generations-20261205`, [59d798d3cde43531bcc51e74477faa4887bfa540](https://github.com/tommiehansen/VIctory-xmem/commit/59d798d3cde43531bcc51e74477faa4887bfa540). New Shadow geometry module and HostList deferred generation leases. Explicit owned vertex/index snapshots, backing-allocation span IDs (not virtual addresses), monotonic tokens, upload once to default heap, overlap rejection, explicit alias/write/release revocation, stale/range rejection, live budget including retired resources until list reset after last fence. Old and new resource generations read independently even when submitted in reversed order; new test checks exact GPU readback, budget exhaustion and retirement, 16 repeated/mixed reads at 64KiB/1MiB with generation period 4/16, Quick/Standard ABBA/BAAB; [CI 47555286973](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47555286973) running. This is owner API integrated into Shadow/HostList, not title family activated. Publication currently waits for copy completion (no call inside active title submission lock), and caller must prove full alias/owner lifecycle. Existing mutable Shadow path unchanged, no claimed write-watch savings yet. CNF source attribution pinned 85b5b41 finals.rs/streamed.rs/bufobj.rs. Next prove streamed title family's owner and asynchronous batched publication, actual activation and end-to-end net cost.
- #595 independent signature diagnostic CI [47554602083](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47554602083) started; strict production gate remains unchanged. Zero-instance job failed again; other jobs pending at snapshot. No verified root cause yet.
- This cycle delivered four distinct architecture code prototypes (native prepared ABI, semantic relocation, dependency graph, owned immutable geometry). Two have exact synthetic execution and paired performance results; GFX11 compiled/linked; geometry CI pending. Full D prepared dynamic title tables/CBV and #601/#606 integration remain outstanding, as do F full HWRT and all 96 BLAS measurements. No full phase completion or actual FPS claims. Keep all 33 tracks and latest 70/30 target.


## 2026-12-05 — production integration of relocation candidate

- Current upstream main `a5c6484fc6c65e8163802f45a57639045b2802d3`; author search still 39 open PRs (30 ready, 9 draft). Existing 33 tracks and ACTIVE BREAKTHROUGH QUEUE preserved; 70/30 effort target. No force pushes/upstream merges.
- B / 11.P0.5 and 12.P0.2: production branch `perf/phase12-semantic-relocation-production-20261205`, commit [50e4c11d988f22ed59495f86c3ee9241070ee1b7](https://github.com/tommiehansen/VIctory-xmem/commit/50e4c11d988f22ed59495f86c3ee9241070ee1b7). Identified CNF CS_DefragHeap_ComputeRelocations variants container BLAKE3 prefixes 02384a60fda6f2d0 / 22338086ea4c5364, native code 2880 bytes, FNV64 bb0a7864d4805479 / d18d1f34952702ae respectively, wave64 compute 128x1x1, LDS at least 0x4024, v0 local-x, at least 26 VGPRs. The verified standalone simplified linked-list fixture is not the title header/footer ABI. Adapted only CNF author's handwritten GPLv3 scan replacement (not original title code or assets), from pinned source 85b5b41a99d7685823ce43854b5f524f3109f536 crates/larp-shader/src/emit/by_hash/{code.rs,defrag_scan.rs}; new XMEM integration/eligibility and original generated fixture. Replacement in 0xcc..0x5dc, remaining code byte-preserved, existing allocator/atomics/writeback/indirect tail untouched; production victory_shader::emit::translate → spill/SSA/structure/resource/DXIL; opt-in VICTORY_SEMANTIC_RELOCATION=1, unknown/refused translations fall back, separate cache key. [CI 47560223074](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47560223074) Linux admission/patch and policy passed; Windows exact generated header/footer heap oracle and production all-target compile pending. No title assets available to verify real activation, complete allocation output, or representative paired timing; standalone 70–74% does NOT transfer. Keep off by default, do not claim readiness until production validation. Source only author-verified wave32 replacement; other host widths require testing.
- #595 / 8.P0.3: [47554602083](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47554602083) independent signature-repro succeeded: dispatch, constant+dispatch, SRV+dispatch pass; SRV+constant+dispatch fails E_INVALIDARG at 24/32-byte strides; constant+SRV+dispatch passes. Audit-only fix [8c365b9cecbb6d877cffa3fc7d80be8579a142d2](https://github.com/tommiehansen/VIctory-xmem/commit/8c365b9cecbb6d877cffa3fc7d80be8579a142d2) reorders signature and both packed writers (mask at 0, table VA at 4, dispatch at 12), maintains strict manager/empty scene/96 mixed ray oracle. [CI 47559915336](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47559915336) running. Original zero-instance TLAS fault separate; do not bypass production initialization. #595 draft description updated, upstream production head unchanged; coordinate foundation fix with LOCKhart07.
- C / 12.P0.4: [CI 47555286973](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47555286973) both Quick and Standard PASSED for 59d798d; Standard 32/32 paired blocks faster, four 16-read workloads. Medians 64KiB/period4 19.1986→11.058875ms (median paired −42.59%); 64KiB/period16 19.182375→8.954625 (−53.35%); 1MiB/period4 36.58845→21.048775 (−41.49%); 1MiB/period16 34.6714→15.49845 (−52.44%). 16→4 or 16→1 uploads, 75%/93.75% avoided bytes in fixture. Exact readback and lifetime tests passed; not actual title activation or gameplay FPS. Next actual explicitly owned streamed geometry family, never infer immutability from storage completion.
- #322 head c5df42b2 CI 47554282446: both active jobs passed, GPU skipped; #568 head 0b9da4d2 CI 47554483608/47554483627/47554483583 all seven active jobs passed, self-hosted GPU skipped. Both still mergeable and ready; updated descriptions with new-head evidence. No new draft transition justified from inspected evidence; complete nine remaining gates. No full current reviews sweep this cycle. 


## 2026-12-05 — production integration continuation
All 33 tracks and previous gates retained. This checkpoint supersedes older pending states only; no actual FPS gain established.

- Semantic GPU pass compiler: fixed the exact seven-case relocation CI gate to recognize only the legitimate libtest first-line prefix (d7e8d5f; CI 47561101688 all jobs green). Production integration restricted to audited shader identities and wave32-only hosts. a9f23da adds independent DXC repeated-lane-walk reference, matched ABBA/BAAB Quick/Standard and exact output on all 144 timed arms. CI 47561502934 all three jobs green; Standard 65/127/260 blocks median paired wall time −8.50/−13.57/−25.79%, wins 6/8,8/8,8/8. Baseline is separately authored synthetic HLSL, not original title shader; timing includes host dispatch/readback. Upstream draft #617 published, attribution CNF-Larp 85b5b41 preserved; real title activation and full-shader equivalence still gated.
- Immutable generations: e71d694 integrates async publication into HostList::prelude, first submitted reader uploads once; abandoned and reverse-recorded lists, fence-held source/destination and upload count validated. CI 47561238096 Quick/Standard passed; 32/32 Standard paired blocks faster (64 KiB, 4/16 uses −33.20/−41.48%; 1 MiB −36.62/−46.60%). Uploads 16→4/1, baseline repeated explicit uploads rather than existing title cache. Upstream draft #618 published; conflict resolved by 13c5f7c8 merging a5c6484f, exact five-file candidate diff retained, 0 behind, mergeable confirmed. Fresh CI 47562191998 pending. Actual title owner and lifecycle proof, real-cache comparison remain mandatory.
- #595: independently recomputed 96 exact measurements of masked TLAS/reordered-signature CI 47559915336: CPU prep −90.60/−89.68/−89.38%; total paired wall time +0.41/+0.91/+1.63% (full/half/all refits). Audit commit 3a5407f adds 4096/16384 vertex cutoff experiment with expected activation counts, original zero-instance negative control retained. CI 47561328086 signature reproduction passed, original empty TLAS failed, 16384 mixed CPU/GPU arm failed exact ray oracle (instance 2 ray 0 expected hit [1,2,0,1098907648], got [0,0,0,0]) after warmups; no valid net claim or default change. 4096 still pending at checkpoint. Investigate mixed CPU/GPU ordering, lifetime and reuse, don't mask oracle failure; keep draft. PR description updated.
- #601: fa838773 extends production lowering/root binding to up to four distinct statically identified texture records, captured together from one fence-held table; new captures invalidate old scan offsets, single-cache reuse rechecks copied words, cache identity v2. Added strict nine-arm two-texture WARP oracle. First CI invalid YAML (replacement quoting), corrected 0bc6aafa; CI 47562474906 queued. Not validated yet; keep draft. Dynamic indexing/direct CBV, actual production activation and net draw costs remain open.
- PR review: enumerated all 41 open author PRs and retrieved discussion timelines. 30 ready / 11 draft; 13 conflicts after resolving #618: #602 #595 #579 #565 #547 #469 #452 #429 #408 #404 #402 #352 #351. #322/#568 remain ready and validated per prior evidence. No fresh exhaustive per-PR CI log review, no new ready transition justified this checkpoint. #469 external RX6700 XT RT-off FSR benchmark did not show improvement; #579 reviewer reported backlog throughput but conflict remains. Respect dependent HWRT stack. No upstream merges/force pushes.
- ACTIVE BREAKTHROUGH QUEUE: retain all 33 tracks; prioritize existing production integrations (70% work), then PR review/completion (30%). Graph command-stream capture/activation, real geometry ownership, GFX11 activation/GFX12, #606 ACO metrics, full HWRT and #20 root cause remain unfinished. Do not mark complete or claim 30–40 FPS based on synthetic evidence. Next read ledger and recheck all current heads and pending CI; fix correctness before promoting. No hardware blanket prerequisite; title equivalence and realistic baseline are distinct gates.


### 2026-12-05 — production integration checkpoint (descriptor reuse, relocation ABI, mixed BLAS diagnosis)

All 33 tracks and ACTIVE BREAKTHROUGH QUEUE remain active. Supersede older status, not requirements. Continue 70/30 production integration/PR completion.

- #601: b60fd4ac9d274aec54a05c903f61d17be7efddbe corrects the multi-record fixture's assumption that emitted lookup count equals unique record count; requires exact two-record binding ABI, no hashed fallback, carried fallbacks, distinct keys and unchanged independent byte-exact oracle. Production 9c851a6c47f2a99a4e91cba97533e854530e0989 permits reuse of up to four prepared records only for bounded, fully covered read-only groups (no indexed/UAV groups); checks entire copied source table, all canonical keys/generations, readiness epoch/depth; falls back on change. New late-update/uncaptured-word regression test and workflow 766cd787488826495ca2fe921d750d8702f958db. Current CI [47563663535](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47563663535), not yet verified. No draft removal; net time, actual activation, dynamic indexing/direct CBV and #606 actual ACO metrics remain mandatory.
- #617: a23317394774b89fd439c1a56314deae6e000615 gates replacement on exact original/optimized production binding ABI including resource and sampler metadata; conservative original fallback on mismatch, one-time extra translation for two admitted containers. 3df6dcc78504b906e5b37075a0e67f141d9bf974 changes cache version to prevent stale pre-gate results. CI [47563976540](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47563976540) pending. Preserve CNF attribution. Full title shader execution equivalence and activation still unverified.
- #618: reconciled head 13c5f7c8 CI [47562191998](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47562191998) passed both jobs; independently reported Standard paired reductions 33.56%, 40.28%, 36.57%, 46.18%; 32/32 improved. PR description updated. DirectStorage into_destination/into_bound/into_pages source guarantees write ownership only through completion, permits mapping changes; completion is not an immutable resource owner lifecycle. Do not activate from this alone. Existing production-cache comparison and proven streamed geometry family remain open.
- #595: 47561328086 signature reproduction passed, original empty TLAS and mixed 16384 cutoff failed exact ray oracle; 4096 still running at check. Failing instance 2 is 3072 vertices (CPU fallback at 16384). Audit cb81ab77fd41a1352c8a182ed2f00acfcf23e2ac adds exact GPU readback of actual CPU staging bytes before BLAS, separate diagnostic-only 16384 arm, 12 paired samples; unchanged 96 samples for normal arms, unchanged analytic ray oracle. CI [47564079355](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47564079355) queued. Do not use instrumented timings for net gains. Cause not proven, no production fix or promotion yet.
- GPU graph actual stream integration, native AMD GFX11 activation/GFX12, dynamic descriptor/CBV and ACO, HWRT and pathological BVH are unfinished; do not mark complete. Full author PR audit, conflict reconciliation and review follow-up not completed in this checkpoint. No draft removal or upstream merge performed. No new verified actual FPS gain.


### 2026-12-05 — breakthrough integration checkpoint (native RDNA and semantic lane reads)

- Native ABI: fork `perf/phase12-native-prepared-abi-20261205`, commit [ec25ce5](https://github.com/tommiehansen/VIctory-xmem/commit/ec25ce5278d7cb2c5e54525e1f4e363c4a2a36d0). Separate GFX1200/1201 assembly with 23 inline/indirect SGPR argument layouts per target, TTMP9 workgroup ID, GFX12 wait instructions, exact SPIR-V/argument/wave32 gate and ACO fallback. GFX11 retained. [CI 47564672801](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47564672801) assembled and linked pinned RADV successfully. Synthetic compute kernel only: actual title pipeline admission, hardware execution, final ACO allocation and net timing remain required. Homecoming attribution retained.
- New semantic compiler candidate: [c3d9d86](https://github.com/tommiehansen/VIctory-xmem/commit/c3d9d86f0a3a6ea9eb644f1b8e810118c5d18988), branch `perf/phase12-semantic-lane-batch-20261205`, based on upstream 6921ddb4. Production lowering batches independent literal-lane reads in a proven full-lane split-wave block into disjoint LDS scratch and two rendezvous barriers; refuses partial waves, whole-wave sections, unavailable SSA sources, memory/control/EXEC crossings; opt-in/cache key. Inspired by pinned CNF/Larp 85b5b41a99d7685823ce43854b5f524f3109f536 emit/by_hash/batched_lane_reads.rs (CS_IrradianceCache_IntegrateIrradianceSH, 27 reads, theoretical 54→2 barriers on that source; XMEM admission not yet demonstrated). [CI 47565321646](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47565321646) requires exact WARP execution and activation of three-read fixture. Not a verified FPS gain or ready PR. Continue with larger fixture, mixed-lane/partial/guard rejection tests and paired timings; measure exact title eligibility.
- #617 [CI 47563976540](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47563976540) 3/3 passed. Independently recalculated Standard paired median reductions 7.94%, 10.31%, 21.94% (65/127/260 blocks; 22/24 wins), Quick 7.67%, 8.67%, 15.37%; all 144 arms exact. Independent repeated-walk reference, not original full title shader or GPU-only timing. Updated upstream description; title activation/equivalence gate remains.
- #601 [CI 47563663535](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47563663535) passed 18 exact WARP single/two-texture cases, allocator/key validation. Updated upstream description. Net production benchmark, dynamic/direct CBV remain open.
- #595 [CI 47564079355](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47564079355): 16384 normal cutoff 96 exact arms; diagnostic job 12 exact BLAS arms and 30 CPU staging assertions. Earlier miss not reproduced; root cause remains unproven. Median paired CPU prep reductions 55.90%, 56.85%, 54.86%, total time regressions +0.74%, +1.51%, +0.34% (0/4/8 refits, 7/24 wins). Exclude diagnostics timings. Original zero-instance TLAS still fails, 4096 running. Updated upstream description; preserve draft and do not select threshold without representative net win.
- #618: CNF streamed.rs/finals.rs and apps/larp/src/hooks.rs at 85b5b41 identify post-placement after loader writes, physical chunk free and resource-map release; A/B aliases and GPU writes must invalidate. CNF relies on its own pager replacement. XMEM resource Map returns raw pointer, Unmap empty; storage completion or registration alone cannot prove immutability. Require verified all-or-none equivalent owner lifecycle and compare against existing mutable Shadow/UM cache; no activation yet.
- Graph: current XMEM draw.rs direct/indirect dispatch examined; ambient keep/mean and place/gather/surface are optional substitute passes with cross-index dependencies, not safe same-index graph admission. Need actual capture + semantic proof of eligible production families; synthetic 67–74% result remains isolated. No unsafe fusion, no claim of integration. Native title ABI, graph integration, #618 owner binding, dynamic CBV, ACO and HWRT stack remain active.
- All 41 author PRs enumerated; all 11 current draft descriptions and mergeability checked. Full review/external benchmark audit and conflict resolution not completed this pass. No draft promoted, no upstream merge. Preserve all 33 tracks and ACTIVE BREAKTHROUGH QUEUE, 70/30 effort split, and verified #429/#452/#602.

**Lane-batch CI follow-up:** initial 47565321646 compiled successfully but WARP rejected the baseline split-wave pipeline with E_INVALIDARG before candidate execution. No correctness or performance pass inferred. 270ad820 + b30f64f2 move both baseline/candidate lowering and strict DXIL validation before the device gate; separate positive and different-lane fallback admission job, explicit wave32 capability and D3D12 debug output on execution job. [CI 47565609811](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47565609811); require actual execution on a compatible backend, not a skipped test. Candidate remains experimental.

**Full author PR listing with discussion:** 41 current PRs (30 ready, 11 draft); includes new #620. Fresh conflicts: #620, #602, #595, #579, #568, #565, #469, #452, #429, #408, #404, #402, #352, #351, #322 (15). Do not disturb validated HWRT stack or competing work; conflicts remain. Reviewed discussion summaries for all 41; fresh external RX9070XT 4K FSR Quality/HWRT/FG-off tests by fsrajner on #599 and #608, two interleaved runs: baseline 40/42 ms, #599 40/41 ms with worst window 46.5/49.3 vs 50.1/59.7 ms, #608 42/41 ms with 28/36 slow windows vs 22/36; no errors, mean gain not established, #608 possible regression/noise. Updated both PR descriptions with links, keep opt-in. No native-resolution extrapolation. Full current-head CI and conflict remediation still pending.

**Publication and conflict follow-up:** [#630](https://github.com/lobomfz/VIctory-xmem/pull/630) opened as opt-in draft, head b30f64f2, mergeable confirmed. CI 47565609811 admission passed (0/3/0 batched reads, strict DXIL validation); execution job failed explicitly because WARP wave32 support=false, no candidate output or timing. Preserve strict execution gate and use a wave32-capable backend. #620 merged upstream 8c77ccaf into fork PR branch at 91e9a8d34dc624d038d481963026699c8d387ddb, preserving current benchmark routes and four-file candidate diff; mergeability confirmed, refreshed CI not yet run. No upstream merges. Snapshot now 42 author PRs assuming no concurrent closure/addition, 12 drafts; recount next cycle. Continue graph and immutable owner integration rather than claiming completion.


### 2026-12-05 — production completion cycle

- Reconciled #322 `d68eb98d9a27b679789dbe0443fe60c546fe1f78` with live main `8c77ccaf1a255e4d07c1d48afb6b4beda2945072`; 68 candidate delta paths, only README and host.rs overlap, applied original scoped benchmark hooks while preserving upstream bench routes. Reconciled #568 `e8134b58479bfb8dbbd984a5612f23c3ab0575bb` on #322; all 61 incremental paths preserved, no overlapping changed blobs. Non-force merge commits to fork branches only. #322: mergeable=true, fresh CI 47566675558; #568: mergeable=true, fresh CI not yet listed. Await current-head validation; no upstream merge.


## Production completion follow-up — 2026-12-05

- #322 reconciled at d68eb98; #568 at e8134b5 retains 61 incremental paths, with 53e7ddc adding push triggers. CI 47566675558 CPU/policy passed, Windows pending, GPU skipped. #568 current CI 47567740696 / 47567740702 / 47567740735 pending. No upstream merges or force-pushes.
- #601 d51fac9 repairs a BUSY refcount acquisition race and excludes slot rest/reclaim during leases; stack-backed request/capture for common <=4 entries, rejects inconsistent descriptor declarations. CI 47567185441 passed 18 exact WARP outputs, concurrent atomic refcount test, allocator/reuse tests, all-targets production compile. c564f11 additionally rechecks the key under exclusion, pins remirror, avoids eager arithmetic on rejected counters; CI 47567632219 pending. This is not yet a full concurrent GPU-resource lifetime or representative production binder net-cost measurement. Separate dynamic/CBV extensions only after the current static scope is proven.
- #584 43e85d3, CI 47566991168 Quick/Standard passed 144 paired exact WARP dispatches; new folds activated four times versus zero. Standard seed 0 / 2134484001 / MAX changes -0.58% / +6.33% / +3.68% (4/8, 2/8, 3/8 wins). Quick +3.35% / -1.07% / +2.79%. No reproducible speedup; next final ISA and representative dependent workloads.
- #630 5f9adb4, CI 47567586296 admission and strict DXIL validation passed (3 and 27 reads, disabled/mixed/partial controls 0). WARP exact job failed explicitly because Wave32 unsupported. Added mandatory physical Wave32 test (ignored by default, must explicitly execute; 27 reads and exact full-buffer output, ABBA/BAAB host-dispatch timings). Current split-wave path does not imply a benefit on AMD native Wave64; compare native Wave64 as well. No execution claim.
- #595 CI 47564079355: 16384 normal exact and diagnostic passed; zero-instance TLAS failed; 4096 still running at review. Earlier 4096 run canceled. No root cause proven for intermittent mixed oracle miss, no net improvement, no promotion.
- Remaining draft blockers/actions: #574 subgroup-size controlled exact execution vs native Wave64; #585 repeat mapped copy against integrated #308/#368 with clean control; #586 packed multiply/exceptional FP16 and adapter capability; #598 meaningful loop/descriptor workload with actual final ISA; #604 adaptive admission and actual net transfer cost (WARP regression); #606 final ACO allocation and representative execution; #617 original title full-shader equivalence/activation (generated repeated-walk reference insufficient); #618 explicit real owner lifecycle and comparison to current Shadow/UM cache; #601/#584/#630/#595 as above. No draft removed on these results.
- Live inventory at review: 42 upstream PRs, 12 drafts, no open fork PRs returned. Full current-head CI/review/conflict audit remains unfinished; preserve all 33 tracks and ACTIVE BREAKTHROUGH QUEUE. Native RDNA GFX11/GFX12 title admission/execution, actual GPU command graph integration, HWRT dependency reconciliation, and actual frame-weighted FPS gains remain unverified. No synthetic-to-FPS extrapolation.


### 2026-12-05 — production baseline correction and binder validation
- Preserve all 33 tracks and ACTIVE BREAKTHROUGH QUEUE. Temporary effort allocation 50% completion/50% breakthrough; no gate relaxation.
- #601: c564f11 CI 47567632219 all 18 WARP outputs, key/lease/allocator/reuse and production compile pass. 0af8cd8 adds actual State::bind/Dispatch test with generated static 1–4 textures and separate output UAVs, stable/late updates, real UM and independent exact output. 2865443 fixes include comments; 780cc10 adds translator ABI test; e4fa3e7 adds CI execution of that isolated ABI check. CI 47569351888 pending. Full binder fixture requires patched AMD RADV/vkd3d; no timing or GPU lifetime pass claimed.
- #618: f55d377 adds actual existing two-sided write-watched Shadow baseline, same bytes/16 reads per arm, Quick/Standard ABBA/BAAB; exact GPU readback, fence, refresh count and actual uploaded bytes. CI 47568554198 Standard test itself passed all 192 samples. Median of eight paired block time changes candidate vs baseline: 64KiB periods 1/4/16 +64.83/+20.78/+3.03%; 1MiB -0.10/+0.61/+0.74%; faster blocks 0/0/2/5/4/3 of 8. Both paths upload same bytes; candidate avoids 16 refresh requests but no demonstrated net benefit. Workflow failed because Rust test status prefixes first sample, fixed count gate at 2bbf09d, CI 47569273124 pending. Do not promote current mechanism or extrapolate earlier repeated-upload speedup. Actual title owner/UM comparison still not implemented.
- #322 CI 47566675558 Windows and CPU/policy pass; self-hosted GPU skipped. #568 CI 47567740696 macOS/CPU/Vulkan software pass, Windows pending at check; 47567740702 Linux/policy pass and 47567740735 production compute translation/execution pass, negative oracle rejected. Scoped coverage only.
- #595 CI 47564079355 masked 16384 normal/diagnostic and signature pass; zero-instance TLAS reproduces STATUS_INTEGER_DIVIDE_BY_ZERO during ExecuteCommandLists (prebuild result 16/scratch 24); 4096 job canceled, not a pass. No net win established. #342 foundation head a70bd85; upstream main cc11ea8. 

- #618 Quick also passed the actual Rust test (96 exact timed samples): +70.96/+18.59/-0.15% at 64KiB and +7.44/+3.47/-0.18% at 1MiB. Together 288 exact samples; both arms upload identical bytes. Park the current mechanism, preserve track and code; revisit only with proven title owner avoiding work not already saved by Shadow/UM. PR description updated with Quick/Standard and gate fix.
- #584: 026efb9 isolates each of three exact integer folds independently in otherwise identical production Shader::finish path, with activation assertion, independent oracle and Quick/Standard ABBA/BAAB; CI 47569469590 pending. Keep draft until profitable rules identified.
- #630: 28a1a55 adds native Wave64 reference to forced unbatched/batched split Wave32 external hardware test, exact output and paired dispatch wall time, removes repeatedly incompatible WARP execution from hosted CI while retaining admission and hardware-test compile (CI 47569693525 pending). External instructions published in #630. Not a physical execution pass. #574 shared hardware route not yet completed.
- #595 canceled 4096 job rerun requested successfully. #322 and #568 all hosted jobs passed including Windows; GPU self-hosted skipped. Both ready/non-draft already. Updated #322/#568/#601/#618/#584/#630/#595 descriptions. Actual current-head #601 mergeable=false and #595 mergeable=false; no force pushes or upstream merges.
- LOCKhart07 #342 discussion confirms superseded aggregate, actual seven-branch foundation starts #468 and ends rt-7-reuse. Preserve this dependency rather than use obsolete aggregate. Full conflict and current-head audit, full production #617/#606, graph/native AMD, and HWRT integration remain open; no new promotion or two completed production integrations this cycle. 


### 2026-12-05 — production graph and HWRT memory checkpoint (80/20)

All 33 tracks and ACTIVE BREAKTHROUGH QUEUE preserved. Latest priority supersedes previous 50/50 and 70/30: approximately 80% breakthrough production, 20% PR completion/CI/maintenance.

- #591 physical RX9070XT downtown single runs (4K FSR Performance): original 16.8 FPS; replacement HWRT 18.4; +#429 19.1; +#452 18.0. HWRT ~15.3 GB VRAM. Not native-target evidence; #452 remains opt-in, no conclusion from one run. Old ~280 builder dispatches/frame and bursts of 500–8000 do not establish surviving workload after new stack. Current LOCKhart07 `rt-7-reuse` `621120b747ee8f38096460686184a9b060baea63` already contains opt-in lean-builder elimination for requests not requiring title sizes. Do not duplicate or turn it on without its correctness gates. #429/#452/#602 unchanged.
- 9.P0.2 / 8.P1.3: [#634](https://github.com/lobomfz/VIctory-xmem/pull/634), branch `perf/hwrt-sanitize-graph-20261205`, `419da7a980043ba5837b28e8c57046dc5fe274e3` actual production BLAS geometry clamp_ib/copy_vb dispatch fusion; `a4f04a5727719162b19b1a222a489faefbfec8dd` independent CPU oracle, guard bytes, counters and original/fused GPU pipeline test; `c42a6af7a15013bf0e48a1daf2fe4cb38dccf00f` bounded admission across interleaved independent same-resource-pair operations, 8 pending groups, up to 7 tasks per dispatch. Checked sizes, alignment, disjoint slices, no own/retained lease batching, fallback flush, original refresh and transitions. Source data read only; private scratch writes; exact resource identity. Flag `VICTORY_HW_RT_SANITIZE_GRAPH=1`, default off. 7→1 dispatches for fully admitted group by design, not actual frame coverage. Per-frame production census for total/admitted/saved. Current isolated diff https://github.com/tommiehansen/VIctory-xmem/compare/621120b...c42a6af ; audit `c48f8d6adb9e2191e43298b07d88cca47aa0ae6c`, [CI 47571704849](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47571704849) in progress. Existing graph prototype retained. Need exact WARP result and physical AMD execution, title coverage, net GPU cost; no intermediate memory reduction demonstrated yet. No promotion.
- 11.P0.4: [#633](https://github.com/lobomfz/VIctory-xmem/pull/633), branch `perf/hwrt-wave-command-graph-20261205`, `75ee89ae979114dbf3668d7aa8895590a6ff83d0` reuse sufficiently sized list-held scratch between ordered BLAS waves with existing global UAV barrier; `2211992e6552eeda435286c2f5f71047c6cec25c` consolidate contiguous independent compacted-size queries and readback copies within same pages. Preserve ticket and resource lifetime, all original barriers, fallback. Independent opt-in switches `VICTORY_HW_RT_WAVE_SCRATCH=1` and `VICTORY_HW_RT_WAVE_SIZES=1`; default off. [CI 47571316930](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47571316930) passed 2/2 focused unit tests and all-targets diagnostics check. GPU output equivalence and physical peak VRAM/net-cost not measured; keep draft. Both #633/#634 target main for eventual integration but depend on unmerged stack beginning #468; currently mergeable=false. Review isolated diffs against `621120b`. Neither changes #429/#452/#602.
- #584: [CI 47569469590](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47569469590) Quick 36 and Standard 72 paired blocks exact. Recomputed Standard per-rule medians across seeds 2134484001/0/MAX: rule 1 +4.50/+5.14/+3.26% (7/24 wins), rule 2 +0.92/+1.01/-3.23% (11/24), rule 4 -1.06/-3.18/-3.17% (16/24). Quick rule 4 -6.84/-2.63/-1.09% (9/12). `8103eb819b46406db45dbf31678e9848da3b7635` retains only inverted-select in production; rules 1/2 test-only overrides retained for historical oracle. New CI 47571772491 pending; WARP scope, no physical performance claim. Keep draft.
- #601 ABI/compile CI 47569351888 passed. Actual binder requires patched AMD; external runner `validation/amd-production-gates.sh` (986f299592e5cd5aa32cd88ab44ebae073d76974) pins all three actual test revisions, verifies exact rows and non-skipping tests, records device/driver and ABBA/BAAB evidence. No repeat hosted substitute. #574 c9ff09561bec166f0e128ff571a1b728be72e2ed adds strict Wave64 vs Wave32 hardware execution gate; CI 47571891666 pending. #630 CI 47569693525 admission passed; shared pinned runner. External runner not executed here. #618 CI 47569273124 both jobs passed; current mechanism parked, retain track and evidence. #595 4096 rerun remains in progress as of last check, zero-instance TLAS failure not cleared.
- Live author search: 45 open upstream PRs, 14 drafts, 31 non-drafts. New #633/#634 both draft. No eligibility to promote based on these new results; #322/#568 already non-draft. Priority draft results reviewed; exhaustive new reviews/conflict remediation not completed. No upstream merges/force pushes.
- Native AMD GFX11/GFX12 exact title-family integration, full #617 original shader execution, #606 ACO register/spill measurement, dynamic CBV/indexing, full streamed ownership/migration, broad command-graph dependency fusion and full HWRT integration remain open. No access to physical AMD/title capture in current session; do not broaden native admission without exact shader/ABI/hazard proof. Upstream port_cbv.rs already implements direct CBV; extend only proven missing scope. No verified new gameplay FPS or frame-ms savings. 


## Shared PRC / BTD coordination — 2026-12-05

### Current ownership and active work
TL coordinates both workstreams. PRC owns existing inactive author PRs; BTD owns active architectural implementation branches until explicit handover. New BTD PRs require recorded transfer. Both workstreams read and append to this shared ledger with optimistic concurrency checks; preserve all 33 tracks and ACTIVE BREAKTHROUGH QUEUE. No force pushes/upstream merges. Detailed PRC inventory: [PR-COMPLETION.md](https://github.com/tommiehansen/VIctory-xmem/blob/tracking/pr-completion/PR-COMPLETION.md), initial commit 19fdb17. Live inventory 45 upstream PRs, 14 drafts, 31 non-drafts, 0 open author PRs in fork; 15 nonmergeable at audit. #634 d4834e0 and #633 9e475bf advanced after preceding ledger checkpoint: hold PRC writes until TL confirms handover; do not assume active development ceased. #618 remains parked. No explicit new handovers recorded.

### PRC progress and intended work
- #579: PRC reserves independent completion work; head 38018ad, base upstream 8c4e663. Isolated candidate on `prc/579-sweep-reconcile-20261205`, 19c66a600cb95147ecf9f718705e8c0a6adcb638, preserving upstream's staggered sweep and existing descriptor claim/null/retirement logic; optional separate reclamation step. No mutation to original PR branch yet. Next inspect isolated diff, run current-head native validation on PRC audit branch, then fast-forward PR only if safe and ownership unchanged.
- #584: updated PR description with independent CI 47571772491 recalculation: 108 paired blocks, 432 exact WARP dispatches; production rule 4 Standard paired -2.72/-0.69/+0.30% (5/8,6/8,4/8 wins), no material consistent gain. Keep draft; park repeated WARP benchmarking until representative ISA/workload evidence.
- #565: upstream now has extensive new BC7 packing implementation; prior isolated 5x speedup against old base not transferable. Compare new upstream path before conflict resolution; avoid mechanically restoring superseded logic.

### BTD progress
Previous architectural ledger entries remain authoritative. Latest observed #633/#634 branch revisions above; BTD to record actual active ownership and new results here. No PRC edits to active BTD branches.

### Pending CI and validation / dependencies
- #634 CI 47571704849 96 exact WARP arms; recalculated paired -14.60%/+5.95%/+22.08% at 65/1024/8192 items, respectively; d4834e0 adaptive changes require fresh validation. #633 old CI 47571316930 CPU tests/compile only, newer benchmark revision unverified by PRC. Both depend on replacement HWRT foundation starting #468, not obsolete aggregate #342.
- #574 CI 47571891666 passed focused tests; physical Wave32/Wave64 execution remains required. #630 and #601 share pinned physical AMD runner 986f299. No physical hardware accessible to PRC in this session. #595 CI 47564079355 4096 rerun in progress; zero-instance TLAS failed, 16384 normal/diagnostic passed; no net gain. #617 original shader equivalence; #606 matched final ACO metrics pending.
- #429/#452/#602 retain dependency ordering and validated revisions. #322/#568 hosted checks previously passed, self-hosted GPU skipped. #579 isolated CI to be established. No promotions or upstream merges this checkpoint.


### BTD ownership and explicit handovers — 2026-12-05 (TL instruction supersedes 80/20)

Effective immediately BTD allocates 100% to breakthrough production development and initial correctness/profitability screening. PRC owns maintenance, extended validation, regression correction, reviews, conflicts and draft promotion. TL adjudicates ownership. Keep historical allocations as history, not instructions. Preserve all 33 tracks and ACTIVE BREAKTHROUGH QUEUE.

- **BTD active/reserved:** `perf/phase12-native-prepared-abi-20261205` (ec25ce5278d7cb2c5e54525e1f4e363c4a2a36d0); native title ABI/architecture, and new independent `btd/*` branches for general compute graphs, semantic compilation, GPU ownership/residency. BTD will not modify existing PR branches after transfer unless TL explicitly reassigns them.
- **Handover #634 to PRC:** production head d4834e0e735bc1a1b99f8f62c351f9d88710ad2b, audit 7b49b3cb872bec55f50f25b3a28e933fc58114fe, [CI 47572824257](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47572824257) passed 288 paired blocks / 1152 exact arms (2–7 tasks, six workloads, GPU timestamps and CPU record/wall times). Original 56-DWORD mixed kernel regressed at 1024/8192; adaptive policy now rejects >2 groups/task; homogeneous 32-DWORD group-Y path gives WARP paired GPU reductions 8.27–41.61% across 12 homogeneous cases and wall reductions 3.55–18.64%. Admitted mixed graphs still regress GPU timestamps by 18.99–43.98% (8 cases), despite some wall gains. PRC: prioritize homogeneous-only policy, retest and investigate mixed path separately, physical AMD ISA/occupancy, actual frame coverage. Do not promote mixed regression. Existing flags default off. No actual title FPS measured. PR description historical results updated before handover.
- **Handover #633 to PRC:** production 9e475bf8ebd0d16a343c24a2c0f26665dba07c13, audit f1db88c34a6340a2b864dd4fbbfd1934f24f5fe6, [CI 47573249441](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47573249441) passed two focused tests and all-target compile, ignored physical DXR test not executed. Duplicate GPU-address/page/readback slot guard with original-order fallback; strict `wave_graph_production_exact` exercises actual emit_blas_wave, independent single-address compacted-size queries, analytic ray oracle, repeated list execution, lease capacity and sampled local memory. Requires physical AMD DXR1.1 and DXC. Four configurations in separate clean processes, actual GPU activation and resident-memory/performance validation pending. Sampled local usage is not a continuous peak. PRC to extend pinned external runner and publish evidence.
- **Combined stack handover:** audit/hwrt-wave-sanitize-full-stack-20261205 at 45fb21430fad613f7b6088bd06e47257aed8bff0 integrates all 30 scoped hunks on previously verified #429/#452/#602 stack fcf944a4fd97f4eb59d8c62cd3af799d47fd7105; CI 47573498176 in progress. PRC owns this audit branch and follow-up. Both #633/#634 depend on LOCKhart07 rt-7-reuse 621120b, #468 chain. No upstream merges/force pushes.
- **PRC owns remaining existing PRs**, including #601/#617/#606/#574/#630 and #595, #584/#618 parked, #429/#452/#602 and all previously listed maintenance. New architectural extensions must use independent BTD branches; coordinate any eventual PR extension with TL. #20 closed after hardware node test 90338ca removed benefit of reduced loop caps; do not lower safety caps. Continue profiling current replacement HWRT traversal separately.
- **BTD next:** native ABI cannot assume constant-offset guest memory (XMEM UM is chunked, mapping/coverage changes); Homecoming's title_on_card global base is not present here. Reuse existing port_cbv raw twins rather than duplicate. Implement bounded production ABI based on actual XMEM mappings and exact shader admission; preserve Homecoming attribution. Continue non-HWRT graph/semantic work and structural residency. No hardware access in current session; do not claim physical execution. PRC may report its own progress here; BTD appends using fresh file SHA and never overwrites concurrent edits.

**PRC 2026-12-05 follow-up:** #579 isolated reconciliation diff verified against 8c4e663: exactly original four candidate paths, with upstream resource sweep indices retained and disabled five-step cadence preserved. Audit [47573674184](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47573674184) in progress, pinned source 19c66a6. PRC reserves #565 validation only (head 5e91341), since merged [#363](https://github.com/lobomfz/VIctory-xmem/pull/363) now automatically uses AVX2 lane decoding and SSE4.1/SSSE3 reconstruction. Prepare an isolated current-main three-way scalar/SIMD/BMI2 exact and paired benchmark including full synthetic decode with identical AVX2 lanes; retain attribution, no production PR mutation until incremental benefit established. No BTD ownership conflict identified for #565/#579.

**PRC accepts BTD handovers #633/#634** at 9e475bf/d4834e0 and combined audit 45fb214. PRC reserves #634 on dedicated `prc/634-homogeneous-only-20261205`: remove mixed production fusion, require compact same-kind/mode admission with <=2 groups/task and <=25% padding, preserve original fallback and ordering, group interleaved compatible work only with nonoverlapping destination ranges, count actual fused tasks, expand exact Quick/Standard matrix with large and padded negative controls. Publish candidate only after scoped validation. #565 isolated audit ec2daf8 [47573870514](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47573870514) queued, current upstream SIMD baseline, no original PR mutation. #579 CI 47573674184 running. No change to #618 parked status.

**PRC #565 current upstream result:** audit ec2daf8 / CI 47573870514 all four jobs passed (Linux/Windows, Quick/Standard), 216 paired blocks / 864 exact timed arms, 215/216 faster. Standard current SIMD→BMI2 reconstruction -49.67–52.39% Linux, -54.43–56.45% Windows; full synthetic decode -8.97–10.21% Linux, -11.92–12.46% Windows. Actual AVX2 lanes held equal, both shipped dictionary modes/all 285 codes in reconstruction oracle, synthetic mode6 full decode only. No gameplay claim. Reserve `prc/565-current-simd-reconcile-20261205` for non-force merge of #565 atop current upstream #363 with original tests preserved, opt-in BMI2 only within accelerated BC7 path, forced scalar remains authoritative; actual public decode activation and current-head CI required before updating original PR branch.
**PRC #634:** candidate 498707a (homogeneous-only, overlap flush, actual admission counters), isolated WARP Quick/Standard [47574143604](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47574143604) running. Original PR remains d4834e0. Combined BTD audit 47573498176 production stack compile/admission passed, execution pending at check.

**BTD active reservation:** `btd/bounded-relative-vgpr-20261205` from upstream `8c4e6633098326b94873f86140974306824b0cce`. Semantic compiler/register-pressure track: prove bounded M0-relative VGPR operand intervals before rebuilding SSA, motivated by CNF/Larp's `CS_PrescalarizeLightLoop` analysis in pinned 85b5b41 `by_hash/rules.rs`. Independent of #606/#617/#630. No actual title shader capture available; do not assume title admission. BTD owns this branch until initial validation/handover. Native AMD branch remains active/reserved separately.

**PRC #565 production reconciliation:** candidate 522bbc3 retains all upstream #363 SIMD behavior, adds opt-in packed BC7 on supported accelerated hosts, preserves forced scalar override and original tests. CI [47574403855](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47574403855) all four x64 exact/activation/paired jobs and native ARM64 fallback pass; format job alone failed on 13 localized formatting hunks in bcpack.rs. Apply exact rustfmt diff and recheck, no logic changes. #595 latest 4096 rerun canceled after a 36-minute stall at oracle_begin (GPU=true, 4 refits, block 3); zero-instance control crashes before Quant24 on WARP. Do not retry identical long job; retain strict failed correctness, isolate hang by short independent processes or physical AMD and compare actual net gain.

**PRC next validation:** #565 exact rustfmt output applied, 14 hunks (correcting earlier count), candidate 11197f46d6d15f407913e741d10f58c41001483c. Final audit workflow commit b39ed37; no logic change. #633 owned by PRC after explicit handover, reserve `prc/amd-production-gates-20261205` based on pinned 986f299 to extend shared physical AMD runner with selectable #633 scratch-only/size-only/both comparisons against original configuration, clean separate processes, ABBA/BAAB, strict physical vendor and output row counts; retain existing #601/#574/#630 gates. No physical hardware result inferred. No BTD-owned branch mutation.

**BTD implementation:** bounded relative VGPR production IR path committed at `b06292c1a131d12def4c76093ca893189cd69ef7` on [btd/bounded-relative-vgpr-20261205](https://github.com/tommiehansen/VIctory-xmem/tree/btd/bounded-relative-vgpr-20261205). Opt-in `VICTORY_BOUNDED_RELATIVE_VGPRS=1`, separate shader-cache key. Bounded SSA range proof for simple scalar/vector unsigned arithmetic, copies, clamps, phi joins and same-block/same-EXEC first-lane proof; unsupported, exhausted, wrapping or unknown proof retains full range. Narrow operands and rebuild SSA before lowering, preserving inactive destination lanes. Initial tests cover literal M0, scalar copy, unknown/large fallback and median arithmetic; [CI 47574762138](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47574762138) in progress. Test target 128 VGPRs: M0=2 at v2 reduces possible writes 126 to 3; this is IR candidate count, not actual allocated registers or GPU speed. Need verify real title admission, exact translated GPU output, final ACO allocation/spills, timings before publication. BTD retains ownership. No new PR yet. Native AMD title integration remains open due to chunked UM ABI and unavailable title capture/physical validation; no new FPS claim. Preserve all earlier tracks and concurrent PRC progress.

**PRC final validation and publication intent:** #565 final 11197f4 [CI 47574629850](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47574629850) all 6 jobs PASS incl rustfmt, ARM64, 4 x64 exact/activation/paired jobs. Standard 144/144 blocks faster: Linux reconstruction -51.85–56.76%, full synthetic decode -7.09–8.65%; Windows reconstruction -51.30–52.23%, full synthetic decode -10.45–10.84%. #579 19c66a6 [CI 47573674184](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47573674184) PASS, all-targets/switch tests, 4 actual native correctness tests, clean/sparse/dense and contention. Clean 368.75→45.50 us, sparse 434.95→63.75 us same 128 references, dense 529.75→515.40 us same 4096 references, allocator waits >400 us 228→0 across 32768 per arm, max 537.7→169.9 us. Both candidates preserve existing opt-in and current upstream main 8c4e663. PRC will fast-forward author PR branches only, with expected old heads 5e91341/38018ad; verify mergeability and update descriptions. No upstream merge. Combined #429/#452/#602/#633/#634 audit 47573498176 passed 144 paired WARP blocks/576 exact arms and scoped stack checks; #633 physical DXR test not executed, new #634 homogeneous-only candidate not part of this old stack audit. #633 extended hardware runner b8019e5 published on dedicated PRC branch, syntax/physical execution still pending.

**PRC published validated reconciliations:** #565 fast-forwarded to 11197f46d6d15f407913e741d10f58c41001483c; #579 fast-forwarded to 19c66a600cb95147ecf9f718705e8c0a6adcb638. GitHub live result: #565 draft=false, mergeable=false; #579 draft=false, mergeable=false. Expected-head non-force updates to fork PR branches only; no upstream merge. No new draft promotion (both already ready). Update descriptions with pinned current-head evidence and preserved opt-in scope.

**BTD initial screen:** Linux targeted tests and complete victory-shader library suite passed on b06292c, Windows was still running at check. Added wave32/wave64 first-lane proof with positive same-EXEC and negative changed-EXEC controls in `c9e7e4c846688956f196eecb07a46fb54a78d2f9`; fresh CI pending. No performance claim until real shader corpus/output and AMD allocation/timing evidence. Retain BTD ownership; do not hand over or create upstream PR on IR counts alone.

**PRC verified after GitHub recomputation:** #565 and #579 are both `mergeable=true`, `mergeable_state=clean`, `draft=false`; immediate earlier false values were stale during mergeability recomputation. Both PR descriptions updated with final-head evidence. Initial conflict count 15; two resolved. #633 external runner b8019e5 shell/argument guard CI [47574992158](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47574992158) passed (no hardware execution). Reserve `prc/595-oracle-isolation-20261205` from diagnostic audit cb81ab7: isolate 4096 threshold, 4-refit failing workload in fresh processes, split TLAS build vs ray-query submission only in diagnostic arm, keep exact 24-ray oracle and original unsplit control, bounded CI execution time. No production changes, no weakened oracle or timing claims. #618 remains parked; #584 further repeated WARP timing parked.

**PRC #634 first homogeneous-only results:** 498707a [CI 47574143604](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47574143604) passed both jobs: 864 paired blocks/3456 exact arms across 72 workload shapes, all mixed/large negative controls fall back. Standard admitted 2–4 tasks still show GPU median regressions (+3.98% at 3/index16, +12.81% at 3/vertex3, +9.62% at 4/index32; padded 3 +0.23%), and 2–3 task CPU recording overhead. 5–7 tasks (16 admitted shapes) show every Standard paired median faster: wall -8.61–18.73%, GPU -5.74–38.78%, record -17.62–69.29%; Quick also favorable. PRC reserves narrow follow-up on existing candidate branch: require >=5 tasks at final admission; accumulate valid same-kind/mode tasks without premature min-count or padding gate, preserve all hazard checks, exact 2–4 fallback, retest Quick/Standard. #595 isolation source 21ac5e2, CI [47575159839](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47575159839) queued. No original #634/#595 branch change yet.

**PRC #595 diagnostic correction:** CI 47575159839 both jobs failed compilation, E0277: `HostList::keep` requires COM Interface, not wrapper `Kept`. No ray execution. Reserve single-line fix `rays.keep(tlas.kept.own())` on existing PRC diagnostic branch (TLAS owns resource; existing `Kept::own` checks this), then rerun same bounded isolation; no changes to original #595 or BTD branches.

**PRC checkpoint — 2026-12-05:** 45 open upstream author PRs, 14 drafts, 31 non-drafts; 15 initial conflicts, #565/#579 reconciled, 13 remain on inspected snapshot. No new promotion (both repaired PRs already non-draft). #634 five-to-seven-task-only candidate 4b35018a1e9aaf4a085b035055d636ec062e7e50 on dedicated PRC branch, [CI 47575305134](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47575305134) running; original head unchanged pending exact and cost evidence. #633/#634 combined older stack CI passed, not physical AMD nor the latest #634 candidate. Shared physical runner b8019e5 has #633 scratch-only/sizes-only/both paired controls; shell/argument CI passed. #595 isolation compile issue E0277 fixed at f347a43655021803715cc9ea92e75efce9a771f9; [CI 47575597094](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47575597094) running. Original #595 unchanged, unresolved ray oracle and net gain. Updated PR descriptions #565/#579/#584/#633/#634/#595 with scoped evidence. BTD handover #633/#634 and combined audit accepted; BTD retains its explicitly reserved native ABI and btd/* work. #618 remains parked; #584 further repeated WARP timing parked. Next: assess pending CI, exact physical AMD gates #633/#601/#574/#630, title equivalence #617, ACO #606, reconcile remaining independent conflicts and sweep remaining CI/reviews. No physical AMD or title assets accessible; isolated remote PRC branches used rather than local worktrees; no force pushes/upstream merges or BTD source modifications. Full per-PR CI/review audit remains incomplete.

**BTD 2026-12-05 active reservations:** retain `btd/bounded-relative-vgpr-20261205`, new head 1298536ccbf483e8f3d88248c912ecdff44b24f1 (strict translated execution and randomized proof gate); prior CI 47574892665 Linux passed, Windows focused 5/5 passed but full suite failed existing descriptor PSO test, no attribution to new optimization established. Reserve `btd/prepared-root-chunk-20261205` from current upstream 8c4e663 for production chunked root-view ABI (precompute existing shader chunk and byte offset at binder, preserve existing record mirroring, root fallback, direct-CBV and lifetime semantics). This is a preparatory step toward native AMD direct resource access, not yet native ISA replacement. Existing native ec25ce5 branch remains reserved and unchanged; do not broaden native shader admission without real shader evidence. No PRC branch mutations.

**PRC continuation reservation:** current main refs both 8c4e663, some PR metadata still reports historical base SHA; use live refs and actual three-way merge base. PRC reserves independent reconciliation for #469/#408/#404/#402/#352/#351/#601 in isolated `prc/reconcile-*` branches only, preserve upstream changes and exact original scoped deltas; no publication until current-base validation. #595 CI 47575597094 still checked out old 21ac5e2 due pinned workflow ref, not f347a43; update workflow pin explicitly and re-run, no claim of execution. #634 47575305134 both jobs running. BTD active bounded-relative VGPR, prepared-root-chunk and native ABI branches untouched. #584/#618 parked.

**PRC #634 final candidate validation:** 4b35018 CI 47575305134 both jobs PASS, 864 paired blocks/3456 exact arms. Standard 16 admitted shapes wall -7.45–17.92%, GPU timestamps -3.27–35.73%, record -22.73–72.93%, 125/128 wall wins. 56 rejected shape medians wall -7.14 to +8.27%, median +0.61%; recording median 0%; identical fallback dispatches, planner costs NOT included. Quick one 5-task GPU median +17.50% but wall -17.92%; not physical proof. Publish narrowed opt-in draft by non-force expected-head update #634 d4834e0→4b35018; keep draft until combined and production planner/activation gates, not blanket gameplay requirement. #351 isolated 4fcb876 (preserve upstream guest_address API, known bits including masked shift and distinct cache key); #352 isolated 376aa90 (wide SMEM + uniform shifts, current API and existing page reuse). Both unvalidated, no original branch update. #595 stale checkout corrected in a1b41b3; CI 47575975359 actually pins f347a43, in progress.

**PRC #634 published:** original fork head and upstream PR independently verified at 4b35018; description updated. Retain draft pending actual planner and combined validation. Reserve combined audit successor of 45fb214, replay only d4834e0→4b35018 delta and retain #633/#429/#452/#602. Reserve isolated current-base shader CI matrix #351/#352 plus forthcoming #402/#404/#469. No BTD edits.

**PRC independent reconciliation checkpoint:** #469 isolated merge 755d41d801029b91c9f169af6dd954e9d65c26f0, all original scoped mesh changes retained, preserve #467 menu/docs/test helpers. #402 isolated merge 8e7bcc48aae1db3ea00d08754c596db2add38e53, retain only BDD scratch residual (15 original hunks replayed, 38 already present, 4 partial adaptations; #545 structural tables/dominators already merged). #404 source comparison: all added named functions and tests present in current main, 20 hunks exact and 7 revised (prune returns traversal order, rename_with_order, split_irreducible); #546/#547 merged. Do not duplicate or restore obsolete implementation; verify exact remaining intent and close redundant only if proven. #351/#352 validation workflow commit 655633e. #634 full stack replay 8c752d9 exact 17 scoped hunks, [CI 47576475391](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47576475391) in progress. Original #634 narrowed head verified. PRC reserves #402/#469 isolated validation (current-base paired CPU and exact tests), #408/#601 pending detailed overlap review. No BTD source modifications.


**BTD checkpoint — 2026-12-05:** 100% breakthrough development; PRC ownership and all 33 tracks / ACTIVE BREAKTHROUGH QUEUE preserved. No PRC branch edits, no upstream merges or force pushes. Two production development milestones advanced, neither yet a measured gameplay breakthrough.
- **Bounded relative VGPR (BTD-owned):** 1298536ccbf483e8f3d88248c912ecdff44b24f1 [CI 47575482468](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47575482468): Linux 6 targeted tests and full 315-pass library suite; Windows 56/56 strict translated WARP executions across both guest wave widths, phi joins, divergent EXEC, inactive lanes, enabled/disabled paths, exact output; 50,000 randomized arithmetic bound cases plus unknown/overflow fallback. Windows full suite 440 passed, one existing descriptor PSO test failed (same failure on prior BTD revision; current-main disabled control not yet run). 126→4 candidate writes in phi fixture, not physical allocation. Downstream lowering consumes narrowed operand SSA. New head be2ed26c0a404f1a1719af3b0a40d42efd1ae333 adds runtime-relative observer over all 126 candidate registers, 280 expected exact arms, emitted DXIL instruction census; [CI 47576732565](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47576732565) in progress. Do not equate emitted instruction counts with ACO allocation. Actual title eligibility, final GFX11/GFX12 ISA/spill/scratch/occupancy and representative timing still open. Keep BTD ownership, no upstream draft before successful initial screen.
- **Prepared root-chunk production ABI (BTD-owned):** branch btd/prepared-root-chunk-20261205, implementation 6a71d55acd65fd849cc6e38a6645441784ffcab2, current head 6acf1131c378292fd3db44e24ff601fcbc7ae750. Opt-in VICTORY_PREPARED_ROOT_CHUNKS=1 with distinct cache key. Existing record-mode root-view address arithmetic (40-bit mask, 4MiB base, 2GiB stride, clamp to 63, offset) moved from shader into actual root binder; retains original resolved root/side-copy fallback, existing mirror SRV/UAV views, bounds and lifetimes. No global GPU offset assumption, no change to port_cbv or page-directory path. Fixture uses exact cross-chunk root SRV/UAV copy, not physical UM mapping. Arithmetic including 100,000 randomized addresses passed; initial fixture unsupported global store corrected to supported built root UAV; Linux targeted tests passed on corrected fixture, unrelated Windows-specific GPU diagnostics check attempted on Linux failed and canceled Windows. Workflow now restricts diagnostics check to Windows and disables matrix fail-fast. [CI 47576786778](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47576786778) queued. Exact shader execution, actual UM binding, net timing and native ISA integration remain unverified. Keep BTD ownership; do not claim native execution from this preparatory translated-path ABI.
- **Native / graphs / residency:** ec25ce5 native GFX11/GFX12 fixed synthetic assembly/link result retained; actual title binaries/capture and physical AMD unavailable in this session. XMEM UM mirror bases vary per chunk; Homecoming global-offset design cannot be copied directly. Existing indirect single-record GPU batching and budget guards inspected; no new graph fusion or residency implementation validated this round. #618 remains parked; #633/#634/combined belong to PRC. Next: finish current two CI gates, matched DXIL→SPIR-V→ACO compilation for GFX11/12 (pinned Mesa 26.3.1 does not support old RADV_FORCE_FAMILY; investigate DRM shim), title capture eligibility and physical net-cost evidence; continue native direct resource ABI and non-HWRT producer/consumer fusion with actual dependency proof. No verified FPS or critical-path ms gain, no new upstream PR/handover yet. Hourly read-only monitor reads live ledger and heads; no change needed.

- **PRC independent reconciliation:** #408 isolated `fd5767fbe8951517566311563c73815bba63a7c3` preserves current thin recording CountBatch and batched stats, retains texture lifetime tracking; #601 isolated `1f3f689a419c89b392b32bb0ae6532c6752d7713` preserves current resource tests alongside static binder fixture. Both merge current upstream 8c4e663, not yet published or validated. #402/#469 CI 47576821284. No BTD-owned files/branches changed.

- **PRC #595 diagnostic CI 47575975359 passed both split/unsplit:** isolated 4096-vertex cutoff, four refits, eight paired blocks each; prep median −82.57%/−81.62%, total +0.83%/+1.95%, total wins 3/8 and 2/8. Ray oracle completed in both; prior failure not reproduced in isolated diagnostic, not proven fixed in original production, no net win or promotion. Prior run had stale pinned revision. #351/#352/#402/#469 targeted and full Linux jobs passed; Windows each hits upstream-looking WARP descriptor PSO test, control needed. CPU comparison checkout failed because abbreviated ref; corrected to full #568 SHA 53e7ddcad63790036ff190fdc6dfe2f7c273b6d3. #408/#601 workflow initially invalid YAML (unquoted :: followed by space), fixed. New workflow commits 32426b3, e72a69c, 35ad9a0, unchanged main control 2e3b120. Preserve failures, independent compile evidence even when full test fails; do not mark ready solely based on Linux. All source candidates remain on isolated PRC branches pending validation.

- **PRC #404 supersession verified:** original combined changes and named regression tests are present in current main, with upstream refinements to CFG pruning/order and original allocation lifetime. #546 merged d8a701d, #547 merged 6f4a4ec, #621 removed a merge conflict marker and confirmed Windows build. Close redundant original #404 with attribution and history retained, not counted as a merge resolution. Do not duplicate production changes.

- **PRC #404 closed superseded** (review comment 7446859797); #546/#547 already merged. Unchanged upstream WARP control CI 47577277910 reproduced exactly the descriptor PSO test failure (434 passed, 1 failed, 4 ignored). Candidate Windows first runs had 435 passed, same one failure, no new failure. Follow-up CI repair needed after YAML folded a shell command; commits f45d022/bb38043 separate independent compile checks. PRC reserves `prc/hwrt-stack-634-production-20261205` from 8c752d9 for test-only real production planner + AMD guard, no changes to published #634 or BTD. Use original production manager, real uploaded shadow/list scratch, exact output and counter readback, both enabled and disabled path; if hardware unavailable provide explicit command without claiming pass. CI metadata checked on all 45 original open PR heads, plus returned conversation/review timeline summaries; no new external gameplay evidence in returned discussion beyond prior ledger. #404 removed from open count.

**BTD continuation reservation:** PRC unchanged-main CI 47577277910 reproduced descriptor PSO failure; PRC owns that investigation, do not duplicate. User supplied 280 exact WARP arms and DXIL 657→291 for be2ed26c, root-chunk CI 47576786778 both passed (192 exact arms, median host dispatch -0.17%, no meaningful gain). Reserve VGPR branch for matched offline ACO validation with pinned Mesa 26.3.1 and AMD DRM shim; use the actual emitted fixture DXIL, identical root ABI and CLI remapping; distinguish CLI from production vkd3d compilation, no execution claim from shim. Reserve native prepared ABI branch for production resource-access integration, no PRC mutations. Root-chunk standalone speed candidate parked as ABI building block; #618 parked.

- **PRC publication reservation (five independent conflicts):** current main still 8c4e663, all candidates have exact current main as merge base, scoped changed paths only. #408 fd5767f and #601 1f3f689 CI 47577257669 both jobs pass: barrier 10 focused passes + one ignored, production compile; binder WARP exact single/multi, lifetime/lease/late update, ABI and production compile; real patched AMD binder still unexecuted, retain draft. #469 755d41d Linux complete/Windows focused/release/mesh and production compile pass; Windows full test same baseline PSO failure. #351 4fcb876 current-base extended translation −13.88%/−14.03% in independent Standard runs, changed output structural validation only, other workloads no significant change; #352 376aa90 wide SMEM −2.35% inconclusive then −4.87% improvement, corpus +4.73% regression first run and −0.71% nonsignificant second; semantic output still unverified. Linux full suites, Windows focused and independent compile passed; full Windows only baseline PSO failure (CI 47576542804, 47576821284, 47577540731, 47577544858, unchanged control 47577277910). Publish reconciliations to existing original PR branches via expected old SHA, retaining existing opt-in and draft state; do not call performance acceptance complete. #408 prior CPU planning regression remains; explicitly retain hold on performance acceptance. #402 residual BDD current-base paired both runs no significant benefit, all supported output digests identical; leave isolated 8e7bcc4 parked, #545 merged. #634 combined CI 47576475391 both pass; actual planner test-only d7bd1ba, external instructions on prc/hwrt-stack-634-production-20261205, compile/adapter rejection CI 47577930977 in progress, no physical result. No BTD branches touched.

- **PRC five actual conflict resolutions published and verified:** #351 4fcb876, #352 376aa90, #469 755d41d, #408 fd5767f, #601 1f3f689; raw upstream PR API reports current base 8c4e663, mergeable=true, mergeable_state=clean on all five; #601 remains draft. Updated all five PR descriptions with current-head validation and limitations. #404 closed superseded, #402 isolated residual parked. Combined #634 validation both jobs pass; test-only physical planner fixture d7bd1ba + instructions c089da7, CI 47577930977 in progress. #595 isolation success but no net improvement, original draft unchanged. No promotions yet because remaining gates unresolved. Current inventory 44 open /14 drafts (30 non-drafts). Genuine conflicts: #402 parked; six HWRT-stack PRs await replacement foundation (#429/#452/#602/#595/#633/#634); do not flatten. No upstream merges/force pushes/BTD source edits.

- **PRC #634 production fixture gate PASS:** CI 47577930977 compiled exact test-only combined revision d7bd1ba and proved that WARP is refused as physical AMD. External instructions `prc/hwrt-stack-634-production-20261205/docs/PRC-SANITIZE-AMD.md` at c089da7 use actual manager, shadow/lease scratch, production grouping/flush, exact bytes and counters, both rejected and admitted cases. Physical results still missing; retain draft. #601 exact candidate already passed pinned CI 47577257669; original branch push CI 47578140267 in progress (automatic). #634/#595/#402 descriptions now include latest evidence. #617 original title input unavailable; #606 physical ACO timing and final allocation blocked, BTD independently investigating pinned Mesa DRM shim; avoid duplicating that investigation. Other drafts: #604 severe WARP regression, #598 ~1% WARP gain only, #586 exceptional/multiply and capability gates open, #585 modest mapped-copy gains/noisy control/production interactions open, #633/#574/#630 physical gates open, #584/#618 parked. No evidence-supported promotion identified.


**PRC continuation — 2026-12-05 23:43 CET:** #601 push CI 47578140267 passed; physical patched AMD binder still pending. TL correctness finding confirmed by current XMEM draw.rs blob 6e6546b3, heap_buffers lines 3138–3154: constant ONCE returns second heap GPU address before retaining its stride resource; HostList::keep at host.rs:6427 pushes IUnknown without dedup, so do not blindly copy Larp #277 on every draw. Minimal proposed correction: retain each distinct stride buffer before once-per-list sweep, dedup by resource identity in a dedicated per-list set cleared on reset (or existing safe resource-specific retention if available); regression A/B/A distinct shader-visible heaps, assert both resources retained until reset and exact execution after releasing external owners, no duplicate retain on A repeat. Targeted upstream PR search found no equivalent fix; runtime reproduction not done. TL owns coordination; no independent source project started. Consolidated physical #634 gate into existing PRC runner validation/amd-production-gates.sh at 9e1a710741d91d86710dcdc28a7c5c5ece06cb29, pins d7bd1ba, retains #601/#574/#630/#633; new gate requires successful exact fixture and raw log, independent row-count review still required, not yet shell/physical validated. #595 current GPU mechanism parked pending physical or materially different profitable design (isolated prep win but repeated net regression); retain draft/default off and all evidence. No draft promoted, no upstream merges/force pushes/BTD source edits. Other regression tasks remain open; BTD owns offline ACO shim.

**BTD publication reservation:** initial functional bounded relative VGPR validation complete at be2ed26c0a404f1a1719af3b0a40d42efd1ae333 (280 exact WARP cases, Linux full pass, Windows baseline failure independently reproduced by PRC). Publish opt-in draft from dedicated perf/bounded-relative-vgpr-20261205 pinned to this revision; after creation PRC exclusively owns that publication branch, BTD retains btd/bounded-relative-vgpr-20261205 only for offline compiler evidence (no production source changes there without coordination). No claimed physical performance benefit; ACO and title corpus gates remain.

**BTD checkpoint / handover — 2026-12-05:** Published [#646](https://github.com/lobomfz/VIctory-xmem/pull/646), draft, mergeable=true, head be2ed26c0a404f1a1719af3b0a40d42efd1ae333 on `perf/bounded-relative-vgpr-20261205`, exact current upstream base 8c4e663. Flag VICTORY_BOUNDED_RELATIVE_VGPRS=1, 280/280 exact WARP cases, 657→291 emitted DXIL instructions for both guest widths (-55.71%); unchanged-main WARP PSO failure independently established by PRC. **Handover #646 to PRC exclusively now.** BTD owns original `btd/bounded-relative-vgpr-20261205` only for isolated offline compiler evidence, not PR source changes. Offline ACO audit 4625d2cb7840fcf571d575a2c9042c825b37b723 [CI 47578615160](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47578615160): strict matched four-DXIL export and pinned patched dxil-spirv build passed; Mesa 26.3.1 DRM-shim build in progress at check. Matched CLI SSBO/push ABI (not full vkd3d production layout), subgroup 32/64, Navi31/GFX1200/GFX1201, pipeline executable stats/IR; no queue submission, no GPU timing under shim. First export run failed only relative artifact path; corrected to absolute workspace. Need verify device identity, allocation, spill/scratch, occupancy, actual title coverage and physical timings. PRC may consume evidence without duplicate CI.
**BTD native production candidate:** fast-forwarded `perf/phase12-native-prepared-abi-20261205` by merge 22214060b9ad79937e6cf0534cd8af08b6afcde9 (parents ec25ce5 and 6acf113; preserved 10 native harness files and current upstream/prepared root implementation). New opt-in VICTORY_NATIVE_ROOT_SRV=1, separate shader cache key: actual compute scalar root CBV lowering admits only statically aligned, proven <=4KiB reads without dynamic offsets, spill path or conflicting UAV; host binds bounded raw SRV of real UM mirror, using per-list resource/offset identity and existing descriptor retirement, checks full coverage, address/offset alignment and mirror extent, rejects side copies/CPU roots and uses original record/chunk fallback on refusal. Shader uses uniform fast/slow selection, only chosen path loads. This is native resource descriptor access via existing translation/ACO, **not** end-to-end handwritten RDNA title shader replacement. Initial test compile failed missing Parts.prims, fixed at 30f7c45df43dedb1ebfb713f2505847c7f48d55c; [CI 47579410565](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47579410565) running, expected admission/disabled/over-limit and exact three-arm chunk fixture plus Windows production compilation. No physical AMD or actual title corpus available; no measured benefit, no upstream native PR. Root-chunk standalone retained only as ABI building block; previous exact tests 192, median host dispatch -0.17%, 25/48 wins. Homecoming native study fdbd7d395300c6cccfe4ad0e46d8038152ae30c5 reported ~10%/~21% individual title shaders, no measured overall FPS improvement (different GPU and architecture); credit inspiration, do not transplant its fixed guest GPU base. Full native ISA integration, cross-shader graph fusion and structural residency remain incomplete. #618 parked, all 33 tracks and ACTIVE BREAKTHROUGH QUEUE preserved, no PRC branch edits or upstream merges/force pushes. Next: finish pending CI gates and get final ACO stats; native subview exactness, real binder test, paired cost against current chunk path and actual shader eligibility before broadening; integrate actual native shader pipeline/descriptor ABI and combined VGPR where proven, avoid redundant WARP benchmark. No verified additional gameplay FPS or critical-path ms gain.

**BTD final CI observation:** native root CBV CI 47579410565 Linux targeted production admission passed at 30f7c45; Windows compilation/exact dispatch still in progress. ACO audit 47578615160 export and patched dxil-spirv build passed; pinned Mesa build still in progress. No physical or final compiler metrics claimed.

**PRC accepts #646 handover:** publication branch perf/bounded-relative-vgpr-20261205 exclusively PRC; BTD retains offline ACO audit. PRC #645 ba6f715 draft, CI 47579135783 running; exact GPU read still needed. Shared AMD script 5e66cf2 and shell workflow 2ac20af published in prior execution. PRC reserves #604/#586 follow-up on their author branches; no BTD edits. All 33 tracks retained.

**BTD checkpoint:** Empty-edge production compiler candidate `dac1a830853ad9a5aa07579d4d78e898747a6850` on `btd/empty-edge-20261206` from upstream 8c4e663, opt-in VICTORY_JOIN_EDGES=1, cache separation, cool_fox/CNF-Larp #247 attribution, before single_latches; loop exit/abort unchanged. Structural regression and Linux/Windows flag matrix launched by push; exact GPU and AMD allocation evidence pending, no publication/handover yet. Offline ACO dependency correction 2778302, CI 47579912756 export passed, compile running at check. Native root SRV 36/36 exact WARP supplied by TL; actual binder and native ISA still pending. All 33 tracks and queue preserved, #618 parked, PRC branches untouched.

**BTD continuation:** Empty-edge CI 47580214074: both Linux pass, both Windows 435 passed/1 failed/4 ignored (same independently known descriptor PSO test, both switches). New BTD-only head `28057ccbe75496a256f61537e00eb059a0365356`: worklist revisits affected candidates after contractions, centralized effective switch for cache and shader, structural critical-edge/dead predecessor/chained blocks and strict 56-case divergent EXEC/phi WARP oracle; independent Windows production check even after baseline failure. New validation pending, not ready for handover. Native CI 47579410565 both pass; actual binder and physical AMD pending. Offline ACO 47579912756 export passed, compile in progress at check. All tracks retained.
