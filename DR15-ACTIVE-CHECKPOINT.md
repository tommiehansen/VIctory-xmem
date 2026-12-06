# Active DR XV checkpoint — 2026-12-06

Owner: DR XV Dev (Semantic GPU Memory PR chat). Resume here first; reconcile live development head and CI before changing code. Independent of TL/BTD/PRC; no edits to their branches or PRs. One self-contained upstream PR, no upstream merges or force pushes.

## Authoritative references
- [Live TL policy and ownership](https://github.com/tommiehansen/VIctory-xmem/blob/tracking/phases-8-10/ACTIVE-CHECKPOINT.md)
- [Live DR XV mandate](https://github.com/tommiehansen/VIctory-xmem/blob/tracking/phases-8-10/DR-XV-SEMANTIC-MEMORY.md)
- [Full technical implementation history and limitations](https://github.com/tommiehansen/VIctory-xmem/blob/dev/dr15-semantic-memory-20261206/docs/dr15-semantic-memory.md)
- [Development branch](https://github.com/tommiehansen/VIctory-xmem/tree/dev/dr15-semantic-memory-20261206)
- Base upstream main: 8c4e6633098326b94873f86140974306824b0cce.
- Latest development commit: 35a5f36415bb9812f702bd408191b8de539883b4 (inline <=64-byte immutable event payloads, with exact length/revision and threshold tests). Prior 5cdc2bd buffered per-frame replay traces outside measured loop.
- Prior audited head: 504fe529071a184a55e9e113a95df99fbd2cca6a.

## Completed, with scope
- Reference provenance: Mandy #149/#150/#151 (root sizes, lifecycle/ownership, complete graphics events), Larp a02f9164, BTD sparse epoch evidence f77f25f/0ed0160. Full audit and integration still incomplete.
- Exact executable/hash gates; transactional root/lifecycle/graphics hooks, original cache writeback preserved. Root sizes observation-only; disabled draw paths restored.
- Unified ownership registry with allocation generations, alias/reuse/invalidations; actual graphics event callbacks in diagnostic mode; independent bounded coverage audit.
- Persistent GPU-local replica, immutable revision-tagged announcement payloads, existing CardPlan/send staging/scatter/retirement, exact ownership exclusion, consumer-scoped boundary advance, strict semantic fence completion, GPU-to-GPU copy routes. WARP fixture admission is not title admission.
- Full-diff hardening: rollback, lock provenance, native resource/physical aliases, legacy overlap, deferred version checks, strict regression parser. No promotion or measured gameplay FPS.
- One master opt-in VICTORY_SEMANTIC_MEMORY=1; diagnostics control separately. No normal live title replica admission yet.

## CI / benchmark evidence
[Run 47691327232](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47691327232) at 504fe529: portable and native PASS; paired WARP exact readback PASS (2048 measured frames, 1 MiB per frame); strict performance gate FAIL (inconclusive).
Pooled means (us), candidate vs baseline:
| Scenario | CPU prep baseline | Candidate | Wall baseline | Candidate | Wall change |
|---|---:|---:|---:|---:|---:|
| clean | 11.828 | 8.434 | 499.873 | 477.188 | -4.54% |
| sparse | 60.277 | 41.375 | 553.100 | 514.618 | -6.96% |
| dense | 106.977 | 39.043 | 660.945 | 681.906 | +3.17% |
| burst | 70.465 | 38.348 | 570.463 | 513.283 | -10.02% |
Dense wall direction inconclusive; wait interval +96.676 us, causal attribution unproved. Clean p50 and sparse p95 inconclusive; sparse announcement +0.156 us and burst packing +0.199 us observed diagnostic regressions. Exact readback and native copy accounting are separate gates; retain negative evidence.
[Run 47693635762](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47693635762) at 5cdc2bd: portable PASS; replay exact evidence accepted, strict gate FAIL (inconclusive); native still running when inspected. Pooled means in us:
| Scenario | CPU prep baseline | Candidate | Wall baseline | Candidate | Wall change |
|---|---:|---:|---:|---:|---:|
| clean | 11.266 | 7.266 | 467.750 | 490.016 | +4.76% |
| sparse | 58.520 | 46.879 | 627.814 | 522.046 | -16.85% |
| dense | 120.016 | 49.457 | 633.429 | 575.801 | -9.10% |
| burst | 74.875 | 49.109 | 540.425 | 527.213 | -2.44% |
Dense p95 +20.15% inconclusive; clean and burst wall inconclusive, sparse and dense wall non-regressed by paired direction. Log buffering did not resolve wait variation. Do not treat either run as promotion.
[Run 47694009294](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47694009294) at 35a5f364: running; inline payload removes per-event heap allocation for <=64-byte capture, not queue vector allocation or process memory read. Larger payloads retain exact fallible heap path. Queue entries larger; MAX_EVENTS bounds metadata, measure memory cost and performance. No validated gain yet.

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
