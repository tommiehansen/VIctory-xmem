# DR XV active checkpoint — 2026-12-06
Owner: Semantic GPU Memory PR chat. Resume here first; reconcile live HEAD/CI. Independent of TL/BTD/PRC. One fork-only draft, no upstream publication or merge before user authorizes.

## State and requirements
- [Draft #14](https://github.com/tommiehansen/VIctory-xmem/pull/14), [dev branch](https://github.com/tommiehansen/VIctory-xmem/tree/dev/dr15-semantic-memory-20261206), 66 commits/38 files, base fork main 8c4e6633098326b94873f86140974306824b0cce.
- HEAD f61293264acfa1c0bd7432aa182e5d0375fbb4ce.
- [TL active](https://github.com/tommiehansen/VIctory-xmem/blob/tracking/phases-8-10/ACTIVE-CHECKPOINT.md), [DR XV mandate](https://github.com/tommiehansen/VIctory-xmem/blob/tracking/phases-8-10/DR-XV-SEMANTIC-MEMORY.md), [technical history](https://github.com/tommiehansen/VIctory-xmem/blob/dev/dr15-semantic-memory-20261206/docs/dr15-semantic-memory.md).
- Primary iceboerg00/larp-amd main a02f9164cf1fe0057e6bdf9096ea4060fd76dcab; secondary Mandy main 0ae1217ec20c4f10fcd2a97ffd6776a55350fbe7 #149–152, #152 merge 2daa3ef8fee038e7b8b0b33b8799591bdc3edff5. GPL attribution. User target +20–30 FPS is not measured DR XV gain. Complete proven mechanisms first, only deviate for XMEM correctness/compatibility or demonstrated faster mechanism. GPU data stays GPU-resident; CPU data uploaded only if needed. No redundant discovery/refresh, copies, readback or CPU wait. Every regression is failure; investigate source/reference deeply. No gate relaxation or lucky reruns. While CI runs, continue code review, bug fixes and high-confidence operation elimination.

## Implemented and scope
- Hash-checked lifecycle/heap hooks, original writeback leaf, unified generations/ownership, diagnostic coverage; persistent GPU replica, immutable revision events, GPU exclusions, monotonic consumer boundary, existing CardPlan/send pool/fence retirement, GPU copies. Master opt-in VICTORY_SEMANTIC_MEMORY=1; graphics hooks diagnostics only. Admission still test-only; no live title activation.
- f4eea245/0e2e9798/ba1d4675/7c5004bb/208ac3ed: direct mapped capture/initial fill, omit CPU prep on GPU copies, ordered copy plan and arena reuse; exact fence lifetime.
- Reference Pager core 127521ab, small-slot I/O quarantine 3e44a868, release guards c65ee8f8, DirectStorage RAII fef1244d, native System 0d808e4b. Native/portable PASS at c65ee8f8. Frontend absent; I/O tracker disabled until admitted.
- d3bbcc29/215e8b58 reference Pieces 256-byte units, 256 MiB slots, 256-byte pad, 1 MiB tail; exact reserve/publish/release Arc identity; actual fences + exclusive ownership, shared Registry version authority.
- 0d04a4af/ce313d1a: exact 26-site ABI, 13 functions+13 rewrites, shared CREATE/LOCK/root ownership, rollback short patches, fixed test harness. Table only; no title installation.
- 1154b996/c59e8a20: actual device-local Pieces bindings, native producer destination, dedup list leases and actual fence, exact release Arc token. Native WARP exact binding and deferred release/reuse PASS at c59e8a20. No title frontend.
- d79abf5b: omit empty legacy watch/refresh planning on native-only submissions; replay activation asserted, 256-byte alignment corrected. Native/portable PASS, strict replay inconclusive.
- bb95fc12: reference fault-safe mapped capture, WC sfence, dedicated fault exit avoids lazy/guard locks, exact kernel fallback, verified handler installation, partial read/direct test. Preserve separate execute decay; no CPU reread of WC.
- 4e2e8daf: one payload representation per event, remove dummy 64-byte CPU snapshot for staged capture; explicit CPU/staged access. Replay asserts direct readable capture bytes incl initial fill.
- 12ebb086: all confirmed component regressions now fail (announce/pack/wait included); original strict wall/p50/p95/prep criteria unchanged; test regression despite favorable wall. Component inconclusive reported, not causal proof.
- f1b5ed2b: indexed existing sorted ownership/exclusion intervals, exact boundary comparison test, no parallel registry.
- f6129326: omit empty deferred CPU path, airborne range clone and empty batch fill/flush on proven native-only submissions; preserve prelude, barriers, copied_into/grown_copies and real fence. Replay asserts omission; no legacy/mixed path changes.

## CI / regression evidence
History a2c41260, 5c469971, 4e48fefe, c0b8e69b. Preserve all adverse samples. WARP post-prep interval includes queue/CPU wait and bookkeeping; not GPU timestamp/game FPS.
- 47699543625: sparse/dense p95 +15.86/+10.33%. 47701289009: clean wall +5.40%, p95 +0.20%. 47701413257 passed old gate but sparse announce +0.294us/+12.06% confirmed regression; not acceptable. 47701654322 native/portable PASS, strict inconclusive.
- 47702522729 bb95fc12 strict regression: direct event capture sparse/dense/burst announce -73.39/-56.32/-88.66%, but clean p95 +4.46%, prep +4.63%, sparse p95 +0.86%. Exact replay passed.
- [47702713202](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47702713202) 4e2e8daf exact replay, strict inconclusive:
| Scenario | prep baseline (us) | Candidate | Wall baseline (us) | Candidate | Wall change | announce change |
|---|---:|---:|---:|---:|---:|---:|
| clean | 17.414 | 14.258 | 698.398 | 606.370 | -13.18% | +11.85% inconclusive |
| sparse | 88.789 | 53.828 | 713.858 | 617.328 | -13.52% | -73.94% |
| dense | 160.184 | 53.793 | 811.555 | 662.598 | -18.35% | -64.27% |
| burst | 104.367 | 58.488 | 749.187 | 612.051 | -18.30% | -88.57% |
Clean p95 +0.19% inconclusive, sparse/burst p95 inconclusive.
- [47702740538](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47702740538) stricter gate at 12ebb086: clean wall +16.68%, p95 +25.39%, post-prep +70.273us/+17.81% confirmed regression; prep -0.086us inconclusive. Sparse/burst wall +29.06/+5.80% inconclusive, dense -11.07% inconclusive. Sparse/burst announcement -76.16/-87.49% non-regressed. Raw clean ABBA block means (us) 358B,430C,396C,467B; BAAB 734C,439B,398B,379C. C block 4 max 5953us. Regression remains, no causal runner attribution or sample exclusion.
- 47703017870 f1b5ed2b, [current 47703208607](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47703208607) f6129326 portable PASS, native/replay pending. No promotion.

## Next work (source first; review while CI runs)
1. Inspect latest native/replay and direct-copy activation/partial read; resolve every regression, don't rerun unchanged candidates to get lucky. Diagnose post-prep wait variation with independent GPU timestamp/queue/wait measurements without changing old strict workload. Add mixed native/legacy, mapped capacity/partial-deferred/overlap/failure controls. Audit arena rotation and memory vs Larp 16 MiB arenas / >4 MiB dedicated pieces.
2. Complete shared hook installation: existing semantic_events/create-lock and root_sizes handlers own shared sites; no duplicate detours. Integrate #152 26-site plan using existing Transaction (short patches now supported; explicit cross-group preflight and rollback). Need actual handler behavior/ABI, title counters/reservation and original fallback before patching; never activate half group. Inspect Mandy pieces_front create/lock/fills, root setters, BVH/UAV alias, +0x38 loads. Loader table currently only metadata, no installation.
3. Wire native Pager to maps/counters and storage leases; exact Pieces release, streamed/immutable placement, unique current-version identity, padded/header access and all list references. Eliminate repeated binding proof lookup using stable descriptor generation. Prove DirectStorage page destination exclusion and actual HeapFeed admission (outer allocation identity, atomic physical aliases, CPU/GPU handoff, deferred/cross-queue ordering, event coverage).
4. Review #611 (time reuse not fence proof), #652 (parked), BTD and Larp sparse/texture/mip/readback coverage, absent from full Mandy port. Retain proven fallback; no duplicate mechanisms.
5. Actual activation/fallback, paired strict CPU/wall/tails and scans/copies/waits/VRAM benchmarks, GPU-resident chains. No game FPS claim without game evidence. Keep draft until authorized.

## Checkpoint discipline
Update after material results or before chat/workstream changes; preserve history, pin SHAs, CI, decisions/blockers. Keep <=8 KiB. Tracking-only commits here; no edits TL branch.
