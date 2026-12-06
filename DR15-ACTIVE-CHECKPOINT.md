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

## Completed, with scope
- Reference provenance: Mandy #149/#150/#151 (root sizes, lifecycle/ownership, complete graphics events), Larp a02f9164, BTD sparse epoch evidence f77f25f/0ed0160. Full audit and integration still incomplete.
- Exact executable/hash gates; transactional root/lifecycle/graphics hooks, original cache writeback preserved. Root sizes observation-only; disabled draw paths restored.
- Unified ownership registry with allocation generations, alias/reuse/invalidations; actual graphics event callbacks in diagnostic mode; independent bounded coverage audit.
- Persistent GPU-local replica, immutable revision-tagged announcement payloads, existing CardPlan/send staging/scatter/retirement, exact ownership exclusion, consumer-scoped boundary advance, strict semantic fence completion, GPU-to-GPU copy routes. WARP fixture admission is not title admission.
- Full-diff hardening: rollback, lock provenance, native resource/physical aliases, legacy overlap, deferred version checks, strict regression parser. No promotion or measured gameplay FPS.
- One master opt-in VICTORY_SEMANTIC_MEMORY=1; diagnostics control separately. No normal live title replica admission yet.

## CI / benchmark evidence
Historical exact replay runs 47691327232, 47693635762 and 47694009294 failed strict performance; latter sparse p95 +1.14%. Run 47694445504 at 8cea566c: native/portable PASS, replay exact, strict inconclusive; historical tables/negative evidence retained in tracking history (336609ae etc.). No promotion.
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
- 5e44cd8d adapts Larp native copies for <=16 disjoint runs, no word-pair packing/compute dispatch; reuse shared recorder and pool, remove one per-upload Copy vector. 16 is experimental crossover, not a measured optimal value; evaluate command overhead versus saved bytes/CPU. >16 retains scatter. 531fb781 adds warmup 32-range scatter exactness/accounting and measured 16-range native-copy assertion. No benchmark gate changes. [CI 47695477041](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47695477041) running; [current-head CI 47695504992](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47695504992) queued at last inspection.
- User directive: every regression is failure; investigate source-level causes deeply, compare existing forks first, remove regressions and seek substantial end-to-end gain. Do not accept favorable means alone, rerun unchanged candidates until lucky, or weaken gates. No actual title admission yet.

## Overlap audit delta
- #611 geometry_card.rs patch: placed-buffer class and caller-provided stream address, count*stride copy, +0x38 redirection, 13 root loads, UAV aliases, stream chunk/map release. Existing reuse after 4 frames/500 ms is not consumer fence proof; tex_lock merely counts. Integrate exact identity and eligible placement semantics into unified generations only; do not copy second detour/allocator or rely on time retirement. Requires generation, alias, mutation, and actual in-flight consumer retirement contracts.
- #652 shadow.rs patch: watched ordinary replicas and per-shadow credit/copy/range lock order, complete pages only, real write-watch freshness recheck, independent late-writer tests. Parked with no repeatable net gain. Keep legacy fallback; supersession only for proven admitted resources, not claim for entire PR. No changes to either PR.

## Next work, in order (continue independent work during CI)
1. Inspect current-head replay assessment. Localize actual costs, eliminate avoidable capture/packing allocations and other intrinsic work; investigate wait variance with valid controlled measurements. Do not relax strict gates, rerun equivalent tests until lucky, or hide adverse evidence.
2. Finish whole-diff audit and integration overlap matrix for #611/#652 and applicable BTD mechanisms: retained/integrated/superseded/incompatible/fallback; use pinned revisions and GPL attribution. No duplicate registry or staging allocator, no premature supersession.
3. Qualify actual title admission: physical alias publication atomicity, exact allocation/descriptor identity, dynamic GPU ownership and CPU-visible handoff, safe deferred/cross-queue ordering, complete event coverage; preserve unsupported/disabled legacy behavior. Current guards intentionally refuse unsupported cases, not a complete production solution.
4. Extend streamed geometry/immutable/transient ownership and GPU-resident producer-consumer chains; remove discovery entirely for at least one major admitted production resource class.
5. Native/portable correctness, exact oracles, paired warmed tests, actual activation/fallback, baseline vs upstream/existing ownership/combined where feasible; measure scan/refresh/copies/bytes, CPU/wall, waits, VRAM and distributions. No unmeasured FPS. Deliver one upstream PR only when implementation and evidence qualify; physical AMD/gameplay is follow-up, not a blocker by itself.

## Checkpoint discipline
Update this file after each material code/CI result and before changing workstream or ending a chat. Preserve prior evidence in the development technical history or dated checkpoint commits; record exact source SHA, CI run IDs, completed scope, negative results, blockers, next concrete work and decisions. Keep active checkpoint concise; verify live refs. Tracking-only commits belong here, not on the production branch; do not modify TL's checkpoint. New chats resume from this file and the linked live mandate/history.
