# Active DR XV checkpoint — 2026-12-06

Owner: DR XV Dev (Semantic GPU Memory PR chat). Resume here first; reconcile live development head and CI before changing code. Independent of TL/BTD/PRC; no edits to their branches or PRs. One self-contained upstream PR, no upstream merges or force pushes.

## Authoritative references
- [Live TL policy and ownership](https://github.com/tommiehansen/VIctory-xmem/blob/tracking/phases-8-10/ACTIVE-CHECKPOINT.md)
- [Live DR XV mandate](https://github.com/tommiehansen/VIctory-xmem/blob/tracking/phases-8-10/DR-XV-SEMANTIC-MEMORY.md)
- [Full technical implementation history and limitations](https://github.com/tommiehansen/VIctory-xmem/blob/dev/dr15-semantic-memory-20261206/docs/dr15-semantic-memory.md)
- [Development branch](https://github.com/tommiehansen/VIctory-xmem/tree/dev/dr15-semantic-memory-20261206)
- Base upstream main: 8c4e6633098326b94873f86140974306824b0cce.
- Latest development commit: 7c5004bbdcb1bb03c5859cce06c43df22e72eadc; [fork-only draft #14](https://github.com/tommiehansen/VIctory-xmem/pull/14), base fork main 8c4e6633. No upstream publication or merge.
- Prior audited head: 504fe529071a184a55e9e113a95df99fbd2cca6a.

## Mandatory performance reference (user directive, 2026-12-06)
Primary: [iceboerg00/larp-amd](https://github.com/iceboerg00/larp-amd), main a02f9164cf1fe0057e6bdf9096ea4060fd76dcab; specifically this AMD fork, not generic Larp. User identifies it as PortWatch leader and cites potential +20–30 FPS; architectural target, not verified attribution or DR XV measurement. Secondary: Mandy main 0ae1217ec20c4f10fcd2a97ffd6776a55350fbe7, #149–152. Port the proven complete mechanisms with attribution; do not reinvent, narrow away coverage, or add costly redundant layers. Deviate only for required VIctory compatibility/correctness or demonstrated superior efficiency; compare matched scope and exact output. Prioritize actual production activation and end-to-end frame time over microbench tweaks.
New reference discovery: [Mandy #152](https://github.com/BoyfriendOfMandy/victory-linux-nvidia/pull/152), merge 2daa3ef8: streamed pager arena + persistent buffer pieces, 26 coordinated hooks, direct RT/UAV/root views, vertex-fill events and storage-read lifetime. Audit with Larp's pager/pieces/mip/texture/readback paths and #611, not just HeapFeed. Mandy did not port Larp's full texture-event or readback-destination redesign. No automatic attribution of aggregate fork FPS to one component.

## Completed (scope)
Hash-checked transactional hooks, root length observation, unified generations/lifetime, diagnostics/independent audit; persistent GPU replica, immutable revision payloads, shared CardPlan/send pool, GPU exclusions, monotonic consumer versions, strict fences, GPU copies. Rollback/alias/lock/resource/legacy guards. VICTORY_SEMANTIC_MEMORY=1 master opt-in; diagnostics separate. No live title admission; WARP fixture only. Details in technical history.

## CI / benchmark evidence
All previous exact replay runs failed strict performance; preserve historical tables and negative evidence in Git, e.g. 4f8f8455, 0126a872, 336609ae. No promotion.
[CI 47696867442](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47696867442) at f4eea245: portable/native PASS; exact replay PASS, strict FAIL (inconclusive).
[CI 47697475220](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47697475220) at 0e2e9798: portable PASS; native pending; exact replay accepted, strict FAIL (regression).
| Scenario | CPU prep baseline (us) | Candidate | Wall baseline (us) | Candidate | Wall change |
|---|---:|---:|---:|---:|---:|
| clean | 10.559 | 7.129 | 451.730 | 456.110 | +0.97% |
| sparse | 59.625 | 40.195 | 621.223 | 487.754 | -21.48% |
| dense | 120.520 | 42.414 | 630.205 | 553.259 | -12.21% |
| burst | 73.688 | 47.770 | 526.769 | 499.019 | -5.27% |
Clean p95 718.5->728.4 us (+1.38% paired regression), clean mean inconclusive; dense p95 +16.19% inconclusive; sparse/burst p95 inconclusive. Burst packing/plan +0.887 us regression. No causal attribution of WARP wait variation. No game FPS claim.

## Current candidates and reference research
- Earlier inline capture, single-copy/aside and direct-batch candidates documented in Git history; all strict failures retained.
- Larp a02f9164 heapfeed.rs/staging.rs: direct mapped upload at event time, exact copies, allocation outside feed lock, submission retirement. Mandy #151 heapfeed.rs/shadow/fed.rs: persistent CPU shadow, dirty intervals, actual outer allocation, direct CBV 256-byte alignment/padded extent. Do not copy zero-on-read-failure or unproved ordering. 
- f4eea245 direct event-time mapped upload via existing shared 1 MiB arena; immutable versions, exact reads, overlay, CPU fallback on capacity exhaustion, Arc fence ownership. No CPU read of mapped upload; diagnostic path remains old model. Mixed/partial/failure/lifetime and actual title admission need further qualification. 
- 0e2e9798 removes semantic GPU-to-GPU Step::Placed host prep, keeps ordering/scratch/lifetime, asserts zero CPU upload/placed step. All 32 PR patches checked: admission still test-only.
- ba1d4675 uses detached ordered disjoint mapped records as native copy plan: no extra range vector, mapped run vector, Arc cloning or second payload handling; overlap/unsorted/mixed keeps exact existing overlay. [CI 47697733845](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47697733845) pending.
- 7c5004bb preallocates initial mapped arena outside registry (same 512 MiB admission bound), installs before transactional initial fill, avoids initial CPU snapshot/repack. Diagnostic model and fallback retained; replay requires staged initial fill. [CI 47697851970](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47697851970) pending. Unqualified; verify mixed capacity, split revisions, alias/retirement and allocation cost. Larp staging.rs uses 16 MiB arenas, >4 MiB dedicated pieces, waiting+highest completed submission; our smaller pool/Arc approach needs production equivalence and measurement.
- User architecture clarification: GPU-resident data remains GPU-resident, no CPU readback/staging, duplicate refresh, scan, needless intermediate or CPU wait. Larp heapfeed explicitly uploads CPU-produced initial/announced bytes only, GPU-owned ranges excluded; pager/pieces keep immutable streamed resources on device. Do not equate fewer CPU copies with whole target. Prioritize direct resource binding, GPU-to-GPU paths and exact production activation. Same-resource D3D12 scratch remains until a safe direct alternative is proven.
- User requires draft fork only, one consolidated PR, no upstream publication before permission, no regression or weaker gate. 

## Next work (source-first; independent work during CI)
1. Inspect current-head replay; deep cause analysis at every regression. Compare existing fork paths first; remove intrinsic overhead, preserve gates and adverse evidence.
2. Qualify and complete event-time staging via existing pool, pinned Larp staging.rs + heapfeed; add mixed/partial-deferred/failure/lifetime controls, preserving immutable versions and consumer fences. Compare direct/scatter crossover across batch sizes, not just synthetic burst. Qualify actual title admission, outer allocation identity, alias atomicity, GPU ownership/CPU handoff, deferred/cross-queue ordering and complete event coverage.
3. Audit Mandy #152 and Larp AMD pager/pieces and associated hook ownership, texture/mip/readback coverage, plus #611 placed stream buffers and #652 freshness credits. #611 time-based reuse (4 frames/500 ms) is not fence proof; #652 parked, retain legacy fallback. Document retained/integrated/superseded/incompatible/fallback; no duplicate hooks, registry, allocator or premature supersession.
4. Actual title paths for streamed geometry/immutable/transient and GPU-resident chains; remove discovery entirely for major admitted classes. Exact oracles, warmed paired native/portable tests, activation/fallback, baseline and reference-equivalent workload comparison, CPU/wall, tails, scans/bytes/copies/waits/VRAM. One upstream PR when qualified; no unmeasured FPS, physical AMD follow-up not a promotion blocker alone.

## Checkpoint discipline
Update after material results or before chat/workstream changes; preserve prior evidence in Git. Pin SHAs, CI, decisions, blockers, next work. Tracking-only commits here. Resume from this file; reconcile live mandate/history/HEAD.
