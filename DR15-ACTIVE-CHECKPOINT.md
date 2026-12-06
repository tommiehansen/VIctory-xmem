# DR XV active checkpoint — 2026-12-06
Owner: Semantic GPU Memory PR chat. Resume here first; reconcile live HEAD/CI. Independent of TL/BTD/PRC. One fork-only draft, no upstream publication or merge before user authorizes.

## State and requirements
- [Draft #14](https://github.com/tommiehansen/VIctory-xmem/pull/14), [dev branch](https://github.com/tommiehansen/VIctory-xmem/tree/dev/dr15-semantic-memory-20261206), 61 commits/37 files, base fork main 8c4e6633098326b94873f86140974306824b0cce.
- HEAD d79abf5ba236526a8eb1dfda4fdcd111cd432a57.
- [TL active](https://github.com/tommiehansen/VIctory-xmem/blob/tracking/phases-8-10/ACTIVE-CHECKPOINT.md), [DR XV mandate](https://github.com/tommiehansen/VIctory-xmem/blob/tracking/phases-8-10/DR-XV-SEMANTIC-MEMORY.md), [technical history](https://github.com/tommiehansen/VIctory-xmem/blob/dev/dr15-semantic-memory-20261206/docs/dr15-semantic-memory.md).
- Primary iceboerg00/larp-amd main a02f9164cf1fe0057e6bdf9096ea4060fd76dcab; secondary Mandy main 0ae1217ec20c4f10fcd2a97ffd6776a55350fbe7 #149–152, #152 merge 2daa3ef8fee038e7b8b0b33b8799591bdc3edff5. GPL attribution. User target +20–30 FPS is not measured DR XV gain. Complete proven mechanisms first, only deviate for XMEM correctness/compatibility or demonstrated faster mechanism. GPU data stays GPU-resident; CPU data uploaded only if needed. No redundant discovery/refresh, copies, readback or CPU wait. Every regression is failure; investigate source/reference deeply. No gate relaxation or lucky reruns. While CI runs, continue code review, bug fixes and high-confidence operation elimination.

## Implemented and scope
- Hash-checked lifecycle/heap hooks, original writeback leaf, unified generations/ownership, diagnostic coverage; persistent GPU replica, immutable revision events, GPU exclusions, monotonic consumer boundary, existing CardPlan/send pool/fence retirement, GPU copies. Master opt-in VICTORY_SEMANTIC_MEMORY=1; graphics hooks diagnostics only. Admission still test-only; no live title activation.
- f4eea245/0e2e9798/ba1d4675/7c5004bb/208ac3ed: direct mapped capture/initial fill, omit CPU prep on GPU copies, ordered copy plan and arena reuse; exact fence lifetime.
- Reference Pager core 127521ab, small-slot I/O quarantine 3e44a868, release guards c65ee8f8, DirectStorage RAII fef1244d, native System 0d808e4b. Native/portable PASS at c65ee8f8. Frontend absent; I/O tracker disabled until admitted.
- d3bbcc29/215e8b58 reference Pieces 256-byte units, 256 MiB slots, 256-byte pad, 1 MiB tail; exact reserve/publish/release Arc identity; actual fences + exclusive ownership, shared Registry version authority.
- 0d04a4af loader reference 26-site ABI table (full engine hash, 13 functions +13 root-load instruction rewrites), existing detour Transaction supports exact short patches and rollback; explicit shared owners: create/lock lifecycle, graphics/compute root setters root owner; 9 unique pager functions +13 rewrites. Portable site ownership/disjointness and patch hash tests; native rollback test. ce313d1a fixes portable module-name collision. Native passed for 0d04a4af; portable passed corrected harness.
- 1154b996 native Pieces: lazy device-local UAV slots via existing allocator, final destination for native producer, exact GPUVA binds, list-scoped lease+resource retention, mark actual host fence at submit, strict completion for late and sync consumers. WARP fixture checks exact 4 KiB copy/readback, release before deferred consumer submission and reuse only after fence/list references. c59e8a20 release exact Arc identity, remove per-bind temporary COM and Arc clones by dedup before retain. Native fixture pending; title hooks still not wired. NativeBook currently needs caller-supplied Registry and proof; do not claim discovery-free production.
- d79abf5b: skip legacy write-watch global asking and refresh-front planning only for native-only lists with no legacy deferred steps, placed views/copies or audit reads. Boundary ask_once_end retained; mixed/legacy unchanged. Replay asserts exactly one activation per semantic frame, none baseline. Pieces synthetic reservation requires 256-byte alignment, not 256 MiB; test covers real 64 KiB-aligned reservation. This is a new candidate targeting clean overhead; no measured effect yet.

## CI / regression evidence
All previous strict replays failed. Historical raw samples/tables in Git history: c0b8e69b, 7412407f, e568f2bd, 4f8f8455. Preserve every negative result. Do not equate WARP post-prep/wait interval with GPU timestamps or game FPS.
- 47697851970 clean wall +20.98%; one 31.29ms post-prep stall, not excluded or attributed without proof.
- 47698892218/47699382815/47699695566 exact but strict inconclusive; 47699543625 sparse/dense p95 +15.86/+10.33% regression; native/portable passed. 47700848639 native PASS, portable name collision fixed ce313d1a; strict replay sparse wall +9.43% inconclusive. 47701056331 portable PASS, native pending, strict inconclusive. Full evidence retained at 5c469971 and earlier tracking commits.
- [47701289009](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47701289009) at 1154b996: portable PASS; native pending; exact replay accepted; strict FAIL (regression).
| Scenario | prep baseline (us) | Candidate | Wall baseline (us) | Candidate | Wall change | p95 change |
|---|---:|---:|---:|---:|---:|---:|
| clean | 5.910 | 6.387 | 375.097 | 395.370 | +5.40% | +0.20% |
| sparse | 34.145 | 26.953 | 417.170 | 406.199 | -2.63% | -9.65% |
| dense | 73.168 | 30.137 | 506.341 | 462.255 | -8.71% | -9.82% |
| burst | 42.023 | 39.898 | 430.952 | 436.068 | +1.19% | -3.92% |
Clean wall and p95 paired regression, sparse/burst p95 inconclusive, packing 0 us resolution. 
- 47701413257 at c59e8a20 portable 90 PASS; native/replay pending.
- [Current CI 47701654322](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47701654322) at d79abf5b: portable 91 PASS, native/replay pending. No promotion.

## Next work (source first; review while CI runs)
1. Inspect native/replay current head, actual new WARP native binding/fence and no-step activation test. Fix any issues, no weakened gates. Compare source-level prep and WARP post-prep wait variation with controlled paired measurements; instrument queue submission/fence wait separately without changing existing strict workload. Add mixed legacy/native fallback and mapped capacity/partial-deferred/overlap/failure controls. Audit arena size/retention against Larp 16 MiB arena and dedicated >4 MiB pieces.
2. Complete shared hook installation: existing semantic_events/create-lock and root_sizes handlers own shared sites; no duplicate detours. Integrate #152 26-site plan using existing Transaction (short patches now supported; explicit cross-group preflight and rollback). Need actual handler behavior/ABI, title counters/reservation and original fallback before patching; never activate half group. Inspect Mandy pieces_front create/lock/fills, root setters, BVH/UAV alias, +0x38 loads. Loader table currently only metadata, no installation.
3. Wire native Pager to maps/counters and storage leases; exact Pieces release, streamed/immutable placement, unique current-version identity, padded/header access and all list references. Eliminate repeated binding proof lookup using stable descriptor generation. Prove DirectStorage page destination exclusion and actual HeapFeed admission (outer allocation identity, atomic physical aliases, CPU/GPU handoff, deferred/cross-queue ordering, event coverage).
4. Review #611 (time reuse not fence proof), #652 (parked), BTD and Larp sparse/texture/mip/readback coverage, absent from full Mandy port. Retain proven fallback; no duplicate mechanisms.
5. Actual activation/fallback, paired strict CPU/wall/tails and scans/copies/waits/VRAM benchmarks, GPU-resident chains. No game FPS claim without game evidence. Keep draft until authorized.

## Checkpoint discipline
Update after material results or before chat/workstream changes; preserve history, pin SHAs, CI, decisions/blockers. Keep <=8 KiB. Tracking-only commits here; no edits TL branch.
