# Active DR XV checkpoint — 2026-12-06

Owner: DR XV Dev (Semantic GPU Memory PR chat). Resume here first; reconcile live development head and CI before changing code. Independent of TL/BTD/PRC; no edits to their branches or PRs. One self-contained upstream PR, no upstream merges or force pushes.

## Authoritative references
- [Live TL policy and ownership](https://github.com/tommiehansen/VIctory-xmem/blob/tracking/phases-8-10/ACTIVE-CHECKPOINT.md)
- [Live DR XV mandate](https://github.com/tommiehansen/VIctory-xmem/blob/tracking/phases-8-10/DR-XV-SEMANTIC-MEMORY.md)
- [Full technical implementation history and limitations](https://github.com/tommiehansen/VIctory-xmem/blob/dev/dr15-semantic-memory-20261206/docs/dr15-semantic-memory.md)
- [Development branch](https://github.com/tommiehansen/VIctory-xmem/tree/dev/dr15-semantic-memory-20261206)
- Base upstream main: 8c4e6633098326b94873f86140974306824b0cce.
- Latest development commit: 2e586be4665302eb2430d0f3d71bac1bee4c8fd4 (aside-only activation and direct-copy accounting tests). 9dbe843a routes asynchronous heap-view refreshes through the same semantic proof; 8cea566c removes single-event scatter dispatch and range allocation; 35a5f364 inlines <=64-byte captures.
- Prior audited head: 504fe529071a184a55e9e113a95df99fbd2cca6a.

## Completed, with scope
- Reference provenance: Mandy #149/#150/#151 (root sizes, lifecycle/ownership, complete graphics events), Larp a02f9164, BTD sparse epoch evidence f77f25f/0ed0160. Full audit and integration still incomplete.
- Exact executable/hash gates; transactional root/lifecycle/graphics hooks, original cache writeback preserved. Root sizes observation-only; disabled draw paths restored.
- Unified ownership registry with allocation generations, alias/reuse/invalidations; actual graphics event callbacks in diagnostic mode; independent bounded coverage audit.
- Persistent GPU-local replica, immutable revision-tagged announcement payloads, existing CardPlan/send staging/scatter/retirement, exact ownership exclusion, consumer-scoped boundary advance, strict semantic fence completion, GPU-to-GPU copy routes. WARP fixture admission is not title admission.
- Full-diff hardening: rollback, lock provenance, native resource/physical aliases, legacy overlap, deferred version checks, strict regression parser. No promotion or measured gameplay FPS.
- One master opt-in VICTORY_SEMANTIC_MEMORY=1; diagnostics control separately. No normal live title replica admission yet.

## CI / benchmark evidence
Historical runs 47691327232 (504fe529) and 47693635762 (5cdc2bd) had exact replay, but failed strict performance gate (inconclusive). Full negative evidence and tables retained at tracking commit e1ec91bc. Never rerun unchanged candidates until lucky.
[Run 47694009294](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47694009294) at 35a5f364: native and portable PASS; replay exact evidence accepted, strict gate FAIL (regression). 2048 measured 1 MiB readbacks. Pooled means (us):
| Scenario | CPU prep baseline | Candidate | Wall baseline | Candidate | Wall change |
|---|---:|---:|---:|---:|---:|
| clean | 10.934 | 8.234 | 584.478 | 497.108 | -14.95% |
| sparse | 59.965 | 46.996 | 512.973 | 512.857 | -0.02% |
| dense | 118.828 | 48.863 | 634.408 | 563.541 | -11.17% |
| burst | 73.914 | 47.414 | 538.908 | 521.486 | -3.23% |
Sparse p95 777.7 -> 786.6 us (+1.14%, regression); other tail/mean metrics inconclusive (clean p50/p95, sparse wall, dense p95, burst wall/p95). Diagnostic regressions: clean announce +0.009 us (no events), sparse announce +0.085 us, dense pack +0.047 us. No promotion. Inline capture increases queue-entry size, bounded by MAX_EVENTS; no causal gain established vs prior revision.

## Current candidates
- 8cea566c: for one immutable range, no heap range plan/sort, one direct CopyBufferRegion even for a short aligned run instead of scatter dispatch (removes root/PSO/dispatch and halves pair staging bytes); multiple ranges retain overlap/scatter. Raw-only recording avoids compute pass lookup. Run [47694445504](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47694445504) portable PASS, native/replay pending at last inspection.
- 9dbe843a: HostList::take_coming formerly bypassed Deferred::refresh and could omit the semantic consumer flag for a fed view found asynchronously; non-diagnostic fed views now validate and retain lifetime without queuing a legacy Step::Refresh, diagnostic steps keep original order. Disabled path retains legacy partition/splice.
- 2e586be4: paired replay warm-up uses aside-only view discovery (no keep marker), exact readback and consumer-flag assertion. Sparse candidate asserts one raw copy per event, zero scatter words. Measured frame count and strict gate unchanged. Current-head CI not yet listed when inspected.
- User directive: regressions not allowed; aim for substantial actual performance gains, not just lower prep or favorable means. Keep all adverse evidence, do not claim readiness until qualified. No actual title admission yet.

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
