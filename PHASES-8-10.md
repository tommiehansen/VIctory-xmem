# Phases 8–10 optimization ledger

Updated 2026-12-05. Goal: sustained 60+ actual native gameplay FPS, RX 9070 XT 1440p / RX 9060 XT 16 GB 1080p, RT on primary, RT off separately. No FG/upscaling/quality loss.

Status vocabulary: NOT STARTED → RESEARCH → PROTOTYPE → PRODUCTION → VALIDATED → PUBLISHED → READY FOR REVIEW; BLOCKED/REJECTED only with concrete evidence. PUBLISHED means a draft may exist, not completion of the full track. PRODUCTION means code integrated, not verified activation. No track is complete solely from synthetic timing. All 20 tracks retained; shared branches are explicit. No physical AMD gameplay evidence is currently established for these new candidates.

#429 `b07015e`, #452 `4bd7270` unchanged, mergeable; dependency order HWRT foundation → #429 → #452. [Final CI](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47526488261). Do not alter absent concrete new evidence.

| Track | Status | Upstream |
|---|---|---|
| 8.P0.1 Parallel list translation | PUBLISHED | [#599](https://github.com/lobomfz/VIctory-xmem/pull/599) |
| 8.P0.2 GPU texture detiling | PROTOTYPE | — |
| 8.P0.3 Quant24 GPU decoding | PUBLISHED | [#595](https://github.com/lobomfz/VIctory-xmem/pull/595) |
| 8.P1.1 Structural shader optimization | PUBLISHED | [#598](https://github.com/lobomfz/VIctory-xmem/pull/598) |
| 8.P1.2 GPU-resident buffer fills | PROTOTYPE | — |
| 8.P1.3 HWRT preparation | PROTOTYPE | — |
| 9.P0.1 GPU shader specialization | RESEARCH | — |
| 9.P0.2 Compute dispatch fusion | PROTOTYPE | — |
| 9.P0.3 Synchronous memory stalls | RESEARCH | — |
| 9.P0.4 Hybrid GPU-local cache | PROTOTYPE | — |
| 9.P1.1 Mesh dispatch fusion | RESEARCH | — |
| 9.P1.2 Direct GPU addressing | PROTOTYPE | [#467](https://github.com/lobomfz/VIctory-xmem/pull/467) |
| 9.P1.3 Asynchronous GPU execution | RESEARCH | — |
| 10.P0.1 Submission-resolved descriptors | PUBLISHED | [#601](https://github.com/lobomfz/VIctory-xmem/pull/601) |
| 10.P0.2 Direct descriptor indexing | PROTOTYPE | — |
| 10.P0.3 Top-50 shader superoptimization | RESEARCH | — |
| 10.P0.4 General mesh output counts | PRODUCTION | [#469](https://github.com/lobomfz/VIctory-xmem/pull/469) |
| 10.P1.1 Cross-stage output elimination | RESEARCH | — |
| 10.P1.2 General early-Z restoration | RESEARCH | — |
| 10.P1.3 GPU-local descriptor/constant data | RESEARCH | — |

## 8.P0.1 — Parallel list translation

- Status: PUBLISHED
- Branch / revision: [perf/phase8-thin-split-20261205](https://github.com/tommiehansen/VIctory-xmem/tree/perf/phase8-thin-split-20261205) / [`4e6dfd69202d659e798884fcda4ca3009992316e`](https://github.com/tommiehansen/VIctory-xmem/commit/4e6dfd69202d659e798884fcda4ca3009992316e)
- Scope / production activation: Opt-in eligible closed graphics lists; real synthetic draw activation, exact pixels on earlier head; independent opt-in production census of closed/compatible/large/queued/split lists added; actual title frequency not measured
- Correctness / benchmark: 4096 draws 2.287→1.838 ms CPU translation, tail 1.945→0.767 ms; WARP submit 75.412→72.193 ms; 1500 draws +2.83% paired; 256 no split; [CI 47525827524](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47525827524)
- Upstream: [#599](https://github.com/lobomfz/VIctory-xmem/pull/599)
- Remaining work / blockers: Real title frequency, descriptor reads, concurrency and list ordering under complex states
- Next concrete action: CI 47535448004 passed checkpoint tests and compilation but render fixture stopped before execution: missing VICTORY_D3D12_WARP=1; fixed CI at 4e6dfd6. Read [47536772033](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47536772033), then extend texture/SRV fixture; Standard, title capture

## 8.P0.2 — GPU texture detiling

- Status: PROTOTYPE
- Branch / revision: [perf/phase8-gpu-detile-20261205](https://github.com/tommiehansen/VIctory-xmem/tree/perf/phase8-gpu-detile-20261205) / [`12a965d411073bb8646b14f90db10665134120e5`](https://github.com/tommiehansen/VIctory-xmem/commit/12a965d411073bb8646b14f90db10665134120e5)
- Scope / production activation: Isolated WARP kernel; not production
- Correctness / benchmark: Exact parity on test formats; end-to-end timing absent; [CI 47526144417](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47526144417)
- Upstream: not published
- Remaining work / blockers: Staging lifecycle, placement, BC mips/tails/array/3D, GPU upload synchronization
- Next concrete action: Integrate existing kernel with texture upload path and fence-safe scratch; compare CPU/GPU

## 8.P0.3 — Quant24 GPU decoding

- Status: PUBLISHED
- Branch / revision: [perf/hwrt-quant24-snapshot](https://github.com/tommiehansen/VIctory-xmem/tree/perf/hwrt-quant24-snapshot) / [`4b1733b8c2d3a4440e9b9f661cbb1787ec04b179`](https://github.com/tommiehansen/VIctory-xmem/commit/4b1733b8c2d3a4440e9b9f661cbb1787ec04b179)
- Scope / production activation: Opt-in production decode with immutable CPU snapshot; actual BLAS activation not demonstrated
- Correctness / benchmark: Exact WARP + CPU tests, all-targets check; no net performance timing; [CI 47529024322](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47529024322)
- Upstream: [#595](https://github.com/lobomfz/VIctory-xmem/pull/595)
- Remaining work / blockers: #429/#452/HWRT stack, FMA/subnormal on AMD, staging costs
- Next concrete action: Add paired decode + BLAS timing and activation counts; test compatibility with #452

## 8.P1.1 — Structural shader optimization

- Status: PUBLISHED
- Branch / revision: [perf/phase8-exact-loop-hoist-20261205](https://github.com/tommiehansen/VIctory-xmem/tree/perf/phase8-exact-loop-hoist-20261205) / [`4dc433fef9c260c93753f23bf0221790851b9f26`](https://github.com/tommiehansen/VIctory-xmem/commit/4dc433fef9c260c93753f23bf0221790851b9f26)
- Scope / production activation: Opt-in exact integer LICM for reducible natural multi-block loops with unique dedicated preheader, dominance and inner-first order; IR activation
- Correctness / benchmark: 17 optimizer tests passed; lib/tests/examples checks pass; all-targets guard_runs E0603 reproduced on both base and head; [CI 47535356125](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47535356125); no actual shader execution timing
- Upstream: [#598](https://github.com/lobomfz/VIctory-xmem/pull/598)
- Remaining work / blockers: Descriptor-load hoisting, guard coalescing, SimplifyCFG and actual shader execution not yet implemented/validated
- Next concrete action: Actual DXIL fixture uses production LICM on a multi-block loop, independent 4096-word oracle, 32 paired dispatch timestamp arms; [CI 47537322843](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47537322843). Read result; separate descriptor hoisting, guard coalescing and SimplifyCFG

## 8.P1.2 — GPU-resident buffer fills

- Status: PROTOTYPE
- Branch / revision: [perf/phase8-card-fill-plan-20261205](https://github.com/tommiehansen/VIctory-xmem/tree/perf/phase8-card-fill-plan-20261205) / [`27627e3630e852b9fb1a65c936593ea34cc413f6`](https://github.com/tommiehansen/VIctory-xmem/commit/27627e3630e852b9fb1a65c936593ea34cc413f6)
- Scope / production activation: Conservative fill planner tests; production off
- Correctness / benchmark: Planner passed; readback elimination and timing unmeasured; [CI 47526093670](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47526093670)
- Upstream: not published
- Remaining work / blockers: Aliasing, host/GPU dirty state, visibility, fence ordering
- Next concrete action: Integrate into actual placed-buffer fill path; exact sequence oracle

## 8.P1.3 — HWRT preparation

- Status: PROTOTYPE
- Branch / revision: [perf/phase8-rt-geometry-current-20261205](https://github.com/tommiehansen/VIctory-xmem/tree/perf/phase8-rt-geometry-current-20261205) / [`8941adb7578594aafc842b104e1a0835dae817ad`](https://github.com/tommiehansen/VIctory-xmem/commit/8941adb7578594aafc842b104e1a0835dae817ad)
- Scope / production activation: Geometry layout/refit candidate on final #429 b07015e; compact builds retain Vec, updatable builds share Arc<Vec> without copying the full allocation; #429 unchanged
- Correctness / benchmark: Earlier head b54c1c5 [CI 47534887496](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47534887496) passed 64 paired rows, correctness and all-targets; refits roughly 54–72% faster but full builds n64/n256 ~28% slower; new adaptive layout pending mixed 0/25/75/100% refit workload (96 additional blocks)
- Upstream: not published
- Remaining work / blockers: Current HWRT stack compatibility, index caching, clamp, staging, remap and feedback; no duplicate #429/#452/#595
- Next concrete action: Read [CI 47536751725](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47536751725); check all-build and mixed regressions, publish stack-aware draft when functional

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
- Next concrete action: Instrument actual dispatch adjacency and compatibility; implement first proven family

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
- Correctness / benchmark: Standard 1024 exact WARP rows, 10 slot oracles; 16 steps mixed divergent 59.321→19.220 ms, CPU prep 0.519–0.613 ms/256 KiB; unchanged structural assertion (0,1), record key test and production compile passed at bcda336; [CI 47535701868](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47535701868) passed 9/9 exact WARP outputs for original, updated and unknown generation, resolved and fallback, plus record oracle and compile at 6d64f21; native AMD skipped; [CI 47533874361](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47533874361)
- Upstream: [#601](https://github.com/lobomfz/VIctory-xmem/pull/601) (draft)
- Remaining work / blockers: Production output/lifetime/late update/fallback and root-signature validation; true submission snapshot not yet generalized
- Next concrete action: Read [CI 47536982279](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47536982279) for pinned table allocator, compile and WARP oracle; then actual host binding activation and net cost. Draft #601 published; ready only with evidence.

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

## Maintenance

Audit all upstream/fork open PRs, newer CI jobs and actual logs; immediately publish functional experiments as upstream drafts, remove draft status when meaningful measured improvement and correctness are established without material unresolved regression; physical AMD not mandatory for readiness, but label software evidence and preserve dependency order; preserve independent revisions, no force push or upstream merge. Keep exact output gates. #467 rejected-case proof completed with revision/case/input/binary-digest-bound oracle; generic gate remains strict; whole-corpus coverage remains outstanding. #572 single-thread results require matched controls; #579 retain backlog/lock-tail verification. #565/#581/#585/#586 and every other open PR remain in scope. Update this ledger on every meaningful revision or completed evidence; never erase an unfinished track.
