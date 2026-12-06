# DR XV active checkpoint — 2026-12-06
Owner: Semantic GPU Memory PR chat. Resume here first; reconcile live HEAD/CI. Independent of TL/BTD/PRC. One fork-only draft, no upstream publication or merge before user authorizes.

## State and requirements
- [Draft #14](https://github.com/tommiehansen/VIctory-xmem/pull/14), [dev branch](https://github.com/tommiehansen/VIctory-xmem/tree/dev/dr15-semantic-memory-20261206), 65 commits/38 files, base fork main 8c4e6633098326b94873f86140974306824b0cce.
- HEAD f1b5ed2beb94b58978020a278ca30582061e32f6.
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
- bb95fc12: Larp AMD copy_known adapted to XMEM safe-copy handler; direct event-time mapped capture with WC sfence, dedicated fault exit avoids lazy materialization/guard locks under registry, exact full kernel fallback, no partial publication. Handler installation success checked. Native test for partial cross-page read and exact direct path. Microsoft D3D12 Map/Resource Barriers contract verified; preserve separate execute calls for implicit decay, no CPU reread of WC. 
- 4e2e8daf: one payload representation per event, remove dummy 64-byte CPU snapshot for staged capture; explicit CPU/staged access. Replay asserts direct readable capture bytes incl initial fill.
- 12ebb086: all confirmed component regressions now fail (announce/pack/wait included); original strict wall/p50/p95/prep criteria unchanged; test regression despite favorable wall. Component inconclusive reported, not causal proof.
- f1b5ed2b: use existing sorted ownership/exclusion intervals for single indexed intersection; GPU view/write, event/validation checks, exact boundary comparison test, no parallel registry.

## CI / regression evidence
Historical raw results at a2c41260, 5c469971, c0b8e69b and earlier. Preserve negative results. WARP wait is not GPU timestamp/game FPS.
- 47699543625: sparse/dense p95 +15.86/+10.33% regression. 47701289009: clean wall +5.40%, p95 +0.20% regression.
- [47701413257](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47701413257) c59e8a20 native/portable/replay PASS under old gate, pooled wall clean/sparse/dense/burst -27.62/-36.28/-28.79/-14.88%. Sparse announce 2.435->2.729 us (+0.294us/+12.06%) confirmed regression; not acceptable. New gate rejects it.
- [47701654322](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47701654322) d79abf5b native/portable PASS (91 tests), exact replay PASS but strict FAIL (inconclusive).
| Scenario | prep baseline (us) | Candidate | Wall baseline (us) | Candidate | Wall change | p95 change |
|---|---:|---:|---:|---:|---:|---:|
| clean | 16.805 | 16.230 | 695.306 | 642.023 | -7.66% | -0.78% |
| sparse | 89.391 | 57.203 | 706.353 | 651.121 | -7.82% | -3.08% |
| dense | 165.742 | 58.922 | 846.936 | 691.259 | -18.38% | -22.15% |
| burst | 107.992 | 61.230 | 743.448 | 657.290 | -11.59% | -4.98% |
Clean wall/p95, sparse/burst p95 inconclusive; sparse announce -1.59% inconclusive, packing 0 us resolution. No qualification.
- 47702522729 bb95fc12, 47702713202 4e2e8daf, 47702740538 12ebb086 portable PASS, native/replay pending at inspection.
- [Current CI 47703017870](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47703017870) f1b5ed2b running. No promotion.

## Next work (source first; review while CI runs)
1. Inspect latest native/replay and direct-copy activation/partial read; resolve every regression, don't rerun unchanged candidates to get lucky. Diagnose post-prep wait variation with independent GPU timestamp/queue/wait measurements without changing old strict workload. Add mixed native/legacy, mapped capacity/partial-deferred/overlap/failure controls. Audit arena rotation and memory vs Larp 16 MiB arenas / >4 MiB dedicated pieces.
2. Complete shared hook installation: existing semantic_events/create-lock and root_sizes handlers own shared sites; no duplicate detours. Integrate #152 26-site plan using existing Transaction (short patches now supported; explicit cross-group preflight and rollback). Need actual handler behavior/ABI, title counters/reservation and original fallback before patching; never activate half group. Inspect Mandy pieces_front create/lock/fills, root setters, BVH/UAV alias, +0x38 loads. Loader table currently only metadata, no installation.
3. Wire native Pager to maps/counters and storage leases; exact Pieces release, streamed/immutable placement, unique current-version identity, padded/header access and all list references. Eliminate repeated binding proof lookup using stable descriptor generation. Prove DirectStorage page destination exclusion and actual HeapFeed admission (outer allocation identity, atomic physical aliases, CPU/GPU handoff, deferred/cross-queue ordering, event coverage).
4. Review #611 (time reuse not fence proof), #652 (parked), BTD and Larp sparse/texture/mip/readback coverage, absent from full Mandy port. Retain proven fallback; no duplicate mechanisms.
5. Actual activation/fallback, paired strict CPU/wall/tails and scans/copies/waits/VRAM benchmarks, GPU-resident chains. No game FPS claim without game evidence. Keep draft until authorized.

## Checkpoint discipline
Update after material results or before chat/workstream changes; preserve history, pin SHAs, CI, decisions/blockers. Keep <=8 KiB. Tracking-only commits here; no edits TL branch.
