# DR XV active checkpoint — 2026-12-06
Owner: Semantic GPU Memory PR chat. Resume here first; reconcile live HEAD/CI. Independent of TL/BTD/PRC. One fork-only draft, no upstream publication or merge before authorization.

## State
- [Draft #14](https://github.com/tommiehansen/VIctory-xmem/pull/14), branch dev/dr15-semantic-memory-20261206, 73 commits/40 files, base 8c4e6633098326b94873f86140974306824b0cce.
- HEAD 318fe738f92f748a2de99f4c1eb6f62ac7658e5d.
- Read-only TL tracking/phases-8-10/ACTIVE-CHECKPOINT.md and DR-XV-SEMANTIC-MEMORY.md. Technical history docs/dr15-semantic-memory.md.
- Primary reference iceboerg00/larp-amd a02f9164cf1fe0057e6bdf9096ea4060fd76dcab; secondary Mandy main 0ae1217ec20c4f10fcd2a97ffd6776a55350fbe7 #149–152, #152 merge 2daa3ef8fee038e7b8b0b33b8799591bdc3edff5. GPL attribution. User target +20–30 FPS not measured DR XV gain. Use proven reference mechanisms, only deviate for safety/compatibility or measurable improvement. GPU data stays GPU-resident. No redundant work, waits, scans, or rereads. No accepted regressions, no softened gates or lucky reruns.
- Review priorities: 50% production, 25% ownership/concurrency/order, 15% operation elimination, 10% benchmarks. Mixed texture and event stress; representative workloads, not isolated WARP focus.

## Implemented
- Hash-checked lifecycle/heap hooks, unified generations, immutable revision events, GPU exclusions, monotonic boundaries, persistent replica/shared CardPlan/pool/fence and GPU copies. Opt-in; graphics diagnostic hooks, admission test-only.
- f4eea245/0e2e9798/ba1d4675/7c5004bb/208ac3ed: direct mapped capture/initial fill, omit CPU prep on GPU copies, ordered copy plan and arena reuse; exact fence lifetime.
- Pager core 127521ab, small-slot I/O quarantine 3e44a868, release guards c65ee8f8, DirectStorage RAII fef1244d, native System 0d808e4b. Native/portable PASS at c65ee8f8. I/O tracker disabled until admitted.
- 0d04a4af/ce313d1a: exact 26-site ABI, 13 functions+13 rewrites, shared CREATE/LOCK/root ownership, rollback short patches, fixed test harness.
- 1154b996/c59e8a20: device-local Pieces bindings, native producer destination, dedup list leases and actual fence, exact release Arc token. Native WARP exact binding and deferred release/reuse PASS.
- d79abf5b: omit empty legacy watch/refresh planning on native-only submissions. bb95fc12 Larp fault-safe mapped capture (WC sfence, dedicated fault exit avoids lazy/guard locks, exact kernel fallback, verified handler installation); 4e2e8daf single event payload representation; 12ebb086 strict component regression gates; f1b5ed2b indexed ownership intersections; f6129326 omit empty deferred CPU path, airborne range clone and empty batch fill/flush. Actual activation assertions and exact readbacks; native/portable/replay PASS at f6129326. Prior full evidence at a1656257 and earlier.
- ccc5ad69: actual title Pager adapter (Mandy title lock and counters, checked arena reservation, init/alloc/free/span handlers, storage callbacks), HLE frontend, native PASS CI47703985675. Complete activation still requires Pieces callbacks and startup selection. Do not mix allocator layouts; on init reservation failure reject, no native maps published.
- 7e18be4f/2401ead7/b80820b9: actual mixed semantic/legacy texture WARP test (same and split lists, 4 frames, exact independent GPU buffer/texture readback, bypass counters zero). Fix reset/borrow. Stress 4 concurrent producers x128, independent stable sources, guard rearm/decommit/remap refusal and new bytes; fault exit before timeline. Failed pager reservation uses XMEM free. Not proof of unsynchronized same-byte writes or atomic alias mutation.
- fc36bb77: actual unified stopped-image installation API in loader semantic_pager::install: 26 reference sites +9 additional lifecycle, 35 unique sites. Full image/site preflight, one Transaction rollback incl short patches, shared CREATE/LOCK wrappers dispatch replacements (original trampoline available) and lifecycle sinks exactly once. Root handlers supplied by caller, no separate root hook installation. Not invoked from launcher yet; requires complete native Pieces handlers.
- de79e1a4/318fe738: mapped immutable Pieces VRAM via GPU_UPLOAD/OPTIONS16/budget, GENERIC_READ only, distinct DEFAULT producer slots; direct exact fault-safe capture, no staging/system-RAM fallback; publish on success. Portable class test. Hardware/title caller pending; padded/header reads need proof.

## CI / regression evidence
Preserve adverse samples; WARP wall/interval includes queue + wait, not GPU timestamp/game FPS. Full earlier history at a1656257, 4e48fefe, a2c41260, 5c469971. Strict gate rejects any confirmed component regression + requires positive paired wall/p50/p95/prep; inconclusive component disclosed.
- [47703208607](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47703208607) f6129326 native/portable/replay PASS, exact 2048x1MiB. 
| Scenario | prep baseline us | candidate | wall baseline us | candidate | wall change | p95 change |
|---|---:|---:|---:|---:|---:|---:|
| clean | 8.008 | 5.766 | 421.539 | 396.066 | -6.04% | -12.79% |
| sparse | 43.664 | 22.090 | 458.615 | 412.765 | -10.00% | -10.49% |
| dense | 86.547 | 22.293 | 558.015 | 468.876 | -15.97% | -17.88% |
| burst | 53.672 | 28.719 | 588.309 | 434.738 | -26.10% | -13.96% |
Clean announce +0.002us/+3.81% inconclusive (no events); sparse/dense/burst announce -79.37/-70.95/-89.96%. Scope only isolated WARP, not full production.
- 47703985675 ccc5ad69 native/portable PASS, exact replay strict FAIL: sparse post-prep +1.598us/+0.34% regression; wall -5.50/-4.33/-17.51/-13.13%. 47704163569/47704364134 fail fixture compile due transition(&resource) fixed b80820b9.
- 47704549176 b80820b9 portable PASS, native pending; replay FAIL clean announce +0.007us/+16.07%, clean prep/p95 inconclusive; wall -22.68/-7.09/-18.21/-10.16%.
- [47704630126](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47704630126) fc36bb77 portable PASS, native pending; replay FAIL clean prep +1.074us/+6.75%, announce +0.006us/+12.03%; sparse p95 +23.8us/+2.14%, post-prep +13.414us/+1.90%; dense post-prep +133.289us/+17.82%. Wall -14.78/-2.02/-2.22/-6.84%. No causal attribution to runner without evidence.
- 47705147017 de79e1a4 portable PASS, native/replay pending; [current 47705210254](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47705210254) 318fe738 running. No promotion.

## Next work, prioritize actual production
1. Inspect latest native and mixed/stress tests, fix compile/runtime failures and regressions; no unchanged reruns. Separate queue submit/fence wait and actual GPU timestamps, keep old strict workload. More representative mixed streamed buffer/texture and storage workloads, not WARP-only isolated.
2. Actual Pieces frontend: reference Mandy pieces_front.rs create/lock/root/BVH/UAV/fills. Connect NativeBook to registry/object lifecycle before +0x38 rewrite. Map synthetic addresses in resource/descriptor/root/RT with exact per-piece leases, not whole-slot lifetime. Prove prefix/padding, initial content, mutation/CPU/GPU alias handoff. Wire pager_front prepare/handlers/storage/release callbacks and choose combined installer in launcher; no half installation.
3. Actual HeapFeed admission from exact outer heap, physical alias atomicity, GPU ownership/CPU handoff, deferred/cross-queue ordering, event coverage. Current guards/test admission not production. Larp staging 16 MiB arenas and >4 MiB dedicated pieces, capacity/partial-deferred/overlap controls; Larp texture/mip/readback coverage, #611/#652/BTD review. No duplicate discovery.
4. Production activation and exact fallback, paired strict CPU/wall/tails and scans/copies/waits/VRAM benchmarks, GPU-resident chains. Hardware follow-up scoped; no game FPS claim without game evidence. Keep draft until authorized.

## Checkpoint discipline
Update after material results or before chat/workstream changes. Pin SHAs, CI, decisions/blockers. Keep <=8 KiB; preserve history. Tracking-only commits here; no edits TL branch.
