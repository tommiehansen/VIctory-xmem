# Active DR XV checkpoint — 2026-12-06

Owner: DR XV Dev (Semantic GPU Memory PR chat). Resume here first; reconcile live development head and CI before changing code. Independent of TL/BTD/PRC; no edits to their branches or PRs. One self-contained upstream PR, no upstream merges or force pushes.

## Authoritative references
- [Live TL policy and ownership](https://github.com/tommiehansen/VIctory-xmem/blob/tracking/phases-8-10/ACTIVE-CHECKPOINT.md)
- [Live DR XV mandate](https://github.com/tommiehansen/VIctory-xmem/blob/tracking/phases-8-10/DR-XV-SEMANTIC-MEMORY.md)
- [Full technical implementation history and limitations](https://github.com/tommiehansen/VIctory-xmem/blob/dev/dr15-semantic-memory-20261206/docs/dr15-semantic-memory.md)
- [Development branch](https://github.com/tommiehansen/VIctory-xmem/tree/dev/dr15-semantic-memory-20261206)
- Base upstream main: 8c4e6633098326b94873f86140974306824b0cce.
- Latest development commit: f4eea24510e4687645f14aac6019465372f7f0fd. [Fork-only draft #14](https://github.com/tommiehansen/VIctory-xmem/pull/14), 45 commits/32 files, base fork main 8c4e6633. No upstream PR or merge; keep one draft until user authorizes publication.
- Prior audited head: 504fe529071a184a55e9e113a95df99fbd2cca6a.

## Mandatory performance reference (user directive, 2026-12-06)
Primary: [iceboerg00/larp-amd](https://github.com/iceboerg00/larp-amd), main a02f9164cf1fe0057e6bdf9096ea4060fd76dcab; specifically this AMD fork, not generic Larp. User identifies it as PortWatch leader and cites potential +20–30 FPS; architectural target, not verified attribution or DR XV measurement. Secondary: Mandy main 0ae1217ec20c4f10fcd2a97ffd6776a55350fbe7, #149–152. Port the proven complete mechanisms with attribution; do not reinvent, narrow away coverage, or add costly redundant layers. Deviate only for required VIctory compatibility/correctness or demonstrated superior efficiency; compare matched scope and exact output. Prioritize actual production activation and end-to-end frame time over microbench tweaks.
New reference discovery: [Mandy #152](https://github.com/BoyfriendOfMandy/victory-linux-nvidia/pull/152), merge 2daa3ef8: streamed pager arena + persistent buffer pieces, 26 coordinated hooks, direct RT/UAV/root views, vertex-fill events and storage-read lifetime. Audit with Larp's pager/pieces/mip/texture/readback paths and #611, not just HeapFeed. Mandy did not port Larp's full texture-event or readback-destination redesign. No automatic attribution of aggregate fork FPS to one component.

## Completed (scope)
Hash-checked transactional hooks, root length observation, unified generations/lifetime, diagnostics/independent audit; persistent GPU replica, immutable revision payloads, shared CardPlan/send pool, GPU exclusions, monotonic consumer versions, strict fences, GPU copies. Rollback/alias/lock/resource/legacy guards. VICTORY_SEMANTIC_MEMORY=1 master opt-in; diagnostics separate. No live title admission; WARP fixture only. Details in technical history.

## CI / benchmark evidence
Historical exact runs 47691327232/47693635762/47694009294/47694445504 failed strict performance; 47694009294 sparse p95 +1.14%. Evidence retained in Git history (336609ae). No promotion.
[Run 47694578739](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47694578739) at 2e586be4: native/portable PASS, 2048 exact 1 MiB replay readbacks; strict FAIL (inconclusive).
Pooled means (us), candidate vs baseline:
| Scenario | CPU prep baseline | Candidate | Wall baseline | Candidate | Wall change | p95 change |
|---|---:|---:|---:|---:|---:|---:|
| clean | 15.707 | 6.770 | 520.165 | 447.947 | -13.88% | -8.34% |
| sparse | 65.156 | 40.059 | 557.786 | 485.488 | -12.96% | -4.92% |
| dense | 149.801 | 46.668 | 812.790 | 550.229 | -32.30% | -23.70% |
| burst | 79.582 | 52.676 | 583.472 | 512.268 | -12.20% | -8.57% |
Sparse p95 809.1->769.3 us; previous adverse direction not reproduced, no universal claim. Dense p95 paired direction inconclusive. Burst packing 0.059->0.988 us (+0.930 us, regression); clean empty announce timer 0.052->0.054 us (no events, timing noise possible). All four pooled wall means improved but gate remains failed.

## Current candidates and reference research
- 35a5f364 inline <=64-byte capture; 8cea566c direct single copy; 9dbe843a asynchronous heap-view proof fix; 2e586be4 aside activation oracle. 5e44cd8d bounded direct batches; 531fb781 tests. [CI 47695504992](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47695504992): native/portable PASS, exact replay, strict FAIL (inconclusive); pooled wall clean/sparse/dense/burst -17.22/-15.42/-19.38/-17.18%, clean p95 inconclusive, dense/burst packing +1.168/+1.273 us regression. Full historical evidence in Git.
- Larp a02f9164 heapfeed.rs/staging.rs: direct mapped upload at event time, exact copies, allocation outside feed lock, submission retirement. Mandy #151 heapfeed.rs/shadow/fed.rs: persistent CPU shadow, dirty intervals, actual outer allocation, direct CBV 256-byte alignment/padded extent. Do not copy zero-on-read-failure or unproved ordering. 
- f4eea245 implements first native direct staging slice across five files in one atomic commit: pre-reserve 1 MiB from shared send pool outside registry, capture directly into mapped immutable pieces via exact kernel read, no CPU reread/repack; overlay across staged and CPU fallback, disjoint raw copies; Arc-held arena versions survive partial deferred detach and real consumer fences, last finished owner may return to pool. Diagnostic model remains old CPU path; capacity exhaustion retains immutable CPU capture. Replay asserts direct-staged byte count for every noninitial frame and 32-range warm-up. [CI 47696867442](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47696867442) pending. This is not a verified gain yet; fragmented direct copy cost, arena capacity, retained memory, mixed fallback, partial detachment, concurrent publication and full title admission need qualification. Do not claim 100% correctness or game FPS.
- User requires draft fork only, one consolidated PR, no upstream publication before permission, no regression or weaker gate. 

## Next work (source-first; independent work during CI)
1. Inspect current-head replay; deep cause analysis at every regression. Compare existing fork paths first; remove intrinsic overhead, preserve gates and adverse evidence.
2. Qualify and complete event-time staging via existing pool, pinned Larp staging.rs + heapfeed; add mixed/partial-deferred/failure/lifetime controls, preserving immutable versions and consumer fences. Compare direct/scatter crossover across batch sizes, not just synthetic burst. Qualify actual title admission, outer allocation identity, alias atomicity, GPU ownership/CPU handoff, deferred/cross-queue ordering and complete event coverage.
3. Audit Mandy #152 and Larp AMD pager/pieces and associated hook ownership, texture/mip/readback coverage, plus #611 placed stream buffers and #652 freshness credits. #611 time-based reuse (4 frames/500 ms) is not fence proof; #652 parked, retain legacy fallback. Document retained/integrated/superseded/incompatible/fallback; no duplicate hooks, registry, allocator or premature supersession.
4. Actual title paths for streamed geometry/immutable/transient and GPU-resident chains; remove discovery entirely for major admitted classes. Exact oracles, warmed paired native/portable tests, activation/fallback, baseline and reference-equivalent workload comparison, CPU/wall, tails, scans/bytes/copies/waits/VRAM. One upstream PR when qualified; no unmeasured FPS, physical AMD follow-up not a promotion blocker alone.

## Checkpoint discipline
Update after material results or before chat/workstream changes; preserve prior evidence in Git. Pin SHAs, CI, decisions, blockers, next work. Tracking-only commits here. Resume from this file; reconcile live mandate/history/HEAD.
