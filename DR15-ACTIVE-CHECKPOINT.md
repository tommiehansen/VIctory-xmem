# Active DR XV checkpoint — 2026-12-06

Owner: DR XV Dev (Semantic GPU Memory PR chat). Resume here first; reconcile live development head and CI before changing code. Independent of TL/BTD/PRC; no edits to their branches or PRs. One self-contained upstream PR, no upstream merges or force pushes.

## Authoritative references
- [Live TL policy and ownership](https://github.com/tommiehansen/VIctory-xmem/blob/tracking/phases-8-10/ACTIVE-CHECKPOINT.md)
- [Live DR XV mandate](https://github.com/tommiehansen/VIctory-xmem/blob/tracking/phases-8-10/DR-XV-SEMANTIC-MEMORY.md)
- [Full technical implementation history and limitations](https://github.com/tommiehansen/VIctory-xmem/blob/dev/dr15-semantic-memory-20261206/docs/dr15-semantic-memory.md)
- [Development branch](https://github.com/tommiehansen/VIctory-xmem/tree/dev/dr15-semantic-memory-20261206)
- Base upstream main: 8c4e6633098326b94873f86140974306824b0cce.
- Latest development commit: 531fb7810c690413b6c085ed4bacd186aafe6409 (bounded direct copy and 32-range scatter fallback tests), production 5e44cd8da4b2ca7f0130bda5da8806fdb4c05c2d. Previous head 2e586be4.
- Prior audited head: 504fe529071a184a55e9e113a95df99fbd2cca6a.

## Mandatory performance reference (user directive, 2026-12-06)
Primary: [iceboerg00/larp-amd](https://github.com/iceboerg00/larp-amd), main a02f9164cf1fe0057e6bdf9096ea4060fd76dcab; specifically this AMD fork, not generic Larp. User identifies it as PortWatch leader and cites potential +20–30 FPS; architectural target, not verified attribution or DR XV measurement. Secondary: Mandy main 0ae1217ec20c4f10fcd2a97ffd6776a55350fbe7, #149–152. Port the proven complete mechanisms with attribution; do not reinvent, narrow away coverage, or add costly redundant layers. Deviate only for required VIctory compatibility/correctness or demonstrated superior efficiency; compare matched scope and exact output. Prioritize actual production activation and end-to-end frame time over microbench tweaks.
New reference discovery: [Mandy #152](https://github.com/BoyfriendOfMandy/victory-linux-nvidia/pull/152), merge 2daa3ef8: streamed pager arena + persistent buffer pieces, 26 coordinated hooks, direct RT/UAV/root views, vertex-fill events and storage-read lifetime. Audit with Larp's pager/pieces/mip/texture/readback paths and #611, not just HeapFeed. Mandy did not port Larp's full texture-event or readback-destination redesign. No automatic attribution of aggregate fork FPS to one component.

## Completed (scope)
Reference provenance: Mandy #149-151, Larp a02f9164, BTD f77f25f/0ed0160. Hash-checked transactional hooks, original writeback preserved; root lengths observation-only. Unified generation/lifetime registry, diagnostic graphics callbacks and independent bounded coverage audit. Persistent GPU-local replica, immutable revision-tagged payloads, shared CardPlan/send staging/retirement, GPU exclusions, monotonic consumer versions, strict fences, GPU-to-GPU copies. Audit hardened rollback, lock/alias provenance, native resources, legacy overlaps and strict parser. Master opt-in VICTORY_SEMANTIC_MEMORY=1; diagnostics separate. No live title admission; WARP is test fixture qualification. Full implementation history in linked technical doc.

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
- 35a5f364 inline <=64-byte immutable captures; larger queue entries bounded by MAX_EVENTS. 8cea566c single range direct copy, no scatter/range heap plan. 9dbe843a routes asynchronous heap views to same proof; 2e586be4 verifies aside-only activation and direct copy counts.
- Larp a02f9164 heapfeed.rs lines 303-350, 478-565, 1601-1646: event-time capture directly into mapped staging pieces; allocate outside feed lock, re-evaluate exclusions, queue exact native copies, retire arenas by submission number. Mandy #151 merge 3e4d09d heapfeed.rs / shadow/fed.rs: persistent mutable CPU shadow, dirty interval collection and existing send path; lookup admits outermost actual heap allocation, excludes competing renderer-port in-place constants; direct CBV binding needs 256-byte alignment and padded extent. Do not copy their zero-on-failed-read or time/order assumptions without proving XMEM contracts. Current XMEM adds immutable revisions and second CPU copy to upload; next architectural work is reuse existing send pool for immutable event-time staging with exact bounded retirement, not separate staging allocator. Direct CBV integration remains gated on admission/alias proof.
- 5e44cd8d adapts Larp native copies for <=16 disjoint runs, no word-pair packing/compute dispatch; reuse shared recorder and pool, remove one per-upload Copy vector. 16 is experimental crossover, not a measured optimal value; evaluate command overhead versus saved bytes/CPU. >16 retains scatter. 531fb781 adds warmup 32-range scatter exactness/accounting and measured 16-range native-copy assertion. No benchmark gate changes. [CI 47695477041](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47695477041) portable PASS, native/replay pending; [current-head CI 47695504992](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47695504992) portable PASS, native/replay pending at last inspection.
- User directive: every regression is failure; investigate source-level causes deeply, compare existing forks first, remove regressions and seek substantial end-to-end gain. Do not accept favorable means alone, rerun unchanged candidates until lucky, or weaken gates. No actual title admission yet.

## Next work (source-first; independent work during CI)
1. Inspect current-head replay; deep cause analysis at every regression. Compare existing fork paths first; remove intrinsic overhead, preserve gates and adverse evidence.
2. Port complete event-time staging via existing pool, pinned Larp staging.rs + heapfeed, preserving immutable versions and consumer fences. Compare direct/scatter crossover across batch sizes, not just synthetic burst. Qualify actual title admission, outer allocation identity, alias atomicity, GPU ownership/CPU handoff, deferred/cross-queue ordering and complete event coverage.
3. Audit Mandy #152 and Larp AMD pager/pieces and associated hook ownership, texture/mip/readback coverage, plus #611 placed stream buffers and #652 freshness credits. #611 time-based reuse (4 frames/500 ms) is not fence proof; #652 parked, retain legacy fallback. Document retained/integrated/superseded/incompatible/fallback; no duplicate hooks, registry, allocator or premature supersession.
4. Actual title paths for streamed geometry/immutable/transient and GPU-resident chains; remove discovery entirely for major admitted classes. Exact oracles, warmed paired native/portable tests, activation/fallback, baseline and reference-equivalent workload comparison, CPU/wall, tails, scans/bytes/copies/waits/VRAM. One upstream PR when qualified; no unmeasured FPS, physical AMD follow-up not a promotion blocker alone.

## Checkpoint discipline
After each material code/CI result and before switching or ending chats: update this checkpoint, preserve prior evidence in Git history, pin SHAs, run IDs, decisions, negative evidence and next work. Keep <=8 KiB. Tracking-only commits here; no edits to TL's checkpoint. New chats resume here and reconcile live mandate/history/HEAD.
