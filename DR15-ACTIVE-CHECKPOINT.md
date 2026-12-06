# DR XV active checkpoint — 2026-12-06
Owner: Semantic GPU Memory PR chat. Resume here first; reconcile live HEAD/CI. Independent of TL/BTD/PRC. One fork-only draft, no upstream publication or merge before authorization.

## State
- [Draft #14](https://github.com/tommiehansen/VIctory-xmem/pull/14), branch dev/dr15-semantic-memory-20261206, 81 commits/42 files, base 8c4e6633098326b94873f86140974306824b0cce.
- HEAD cac835425fa84418c962f91587c6839e8a710049.
- Read-only TL tracking/phases-8-10/ACTIVE-CHECKPOINT.md and DR-XV-SEMANTIC-MEMORY.md. Technical history docs/dr15-semantic-memory.md.
- Primary reference iceboerg00/larp-amd a02f9164cf1fe0057e6bdf9096ea4060fd76dcab; secondary Mandy main 0ae1217ec20c4f10fcd2a97ffd6776a55350fbe7 #149–152, #152 merge 2daa3ef8fee038e7b8b0b33b8799591bdc3edff5. GPL attribution. User target +20–30 FPS not measured DR XV gain. Use proven reference mechanisms, only deviate for safety/compatibility or measurable improvement. GPU data stays GPU-resident. No redundant work, waits, scans, or rereads. No accepted regressions, no softened gates or lucky reruns.
- Review priorities: 50% production, 25% ownership/concurrency/order, 15% operation elimination, 10% benchmarks. Mixed texture and event stress; representative workloads, not isolated WARP focus.

## Earlier implementation
- Hash-checked lifecycle/heap hooks, unified generations/ownership, immutable revision events, GPU exclusions, monotonic boundaries, persistent replica/shared CardPlan/pool/fence and GPU copies. Test-only admission.
- f4eea245/0e2e9798/ba1d4675/7c5004bb/208ac3ed direct mapped capture/initial fill, omit CPU prep on GPU copies, ordered copy plan and arena reuse; exact fence lifetime.
- Pager 127521ab/3e44a868/c65ee8f8/fef1244d/0d808e4b: native allocator, quarantine, release guards, DirectStorage RAII; title Pager adapter ccc5ad69 with actual title lock/counters and storage callbacks. Native PASS. Launcher selection and Pieces callbacks pending.
- 0d04a4af/ce313d1a 26-site ABI, 1154b996/c59e8a20 exact per-piece Arc lease/native producer and actual consumer fence; WARP PASS. fc36bb77 unified 35-site transaction; superseded by 52.
- d79abf5b/bb95fc12/4e2e8daf/12ebb086/f1b5ed2b/f6129326 omit empty legacy prep, fault-safe Larp mapped capture with WC sfence, exact fallback and handler, single payload, strict component gate, indexed ownership; exact WARP full PASS f6129326.
- 7e18be4f/2401ead7/b80820b9 mixed legacy texture/semantic exact WARP and disjoint producer stress PASS.
- de79e1a4/318fe738 mapped immutable VRAM via GPU_UPLOAD/OPTIONS16; GENERIC_READ only, distinct DEFAULT producer slots, exact capture, no staging/system-RAM fallback; publish on success. Portable class tests. Hardware/title caller pending.
- Full previous detail/evidence in checkpoint history before d8d96f0b.

## Third review fixes
- 884bffd4: empty native slots coalesce and retire only after exclusive leases/real consumer fence; reclaim excess warm slots and all under pressure, explicit trim, fragmentation counters. Both classes reject unknown local budget and require 10% headroom. Native/portable PASS 47705915651. Periodic title maintenance caller pending.
- fdd20b8f: unified transaction 52 unique sites, including 16 graphics hooks and full cache leaf; all preflight, rollback, publish after both groups. Native/portable PASS 47706043997. Launcher activation still pending.
- 20d60f68: stable existing remap gate across alias check/registry classification; revoke existing physical aliases BEFORE lazy physical bind. Competing same-resource locks and remap during write-window tests. Native/portable PASS 47706271891. Not proof for all OS mapping paths or unsynchronized same-byte writes.
- a9e2af84: existing timestamp ring measures upload prelude, consumer, queue gap, CPU fence wait independently in separate instrumented ABBA blocks. Native/portable PASS 47706550257; strict uninstrumented gate unchanged.
- 4fa9d3aa: rewind event staging at start of empty capture batch only when Arc exclusive; reuse hot prefix instead of rotating retired allocations. 246b4387: 32-frame same 16KiB resource WARP test, concurrent disjoint producers + ordered overlap, exact GPU readback, real page decommit/recommit revokes generation; portable PASS, native pending.
- 725c1e55: variable physical slots 16/32/64/128/256 MiB, preserve 256 MiB virtual stride and exact capacities/reclamation. Minimum committed memory -93.75% per small slot. Fragmentation tests. Portable PASS; native/replay pending CI47707579082.

## CI / regression evidence
Old full PASS f6129326 CI47703208607 wall -6.04/-10.00/-15.97/-26.10% clean/sparse/dense/burst, isolated WARP only. Earlier negative history in previous checkpoint commit. Strict gate rejects confirmed component regressions, requires paired wall/p50/p95/prep; preserve adverse samples.
- 318fe738 CI47705210254 native/portable PASS; strict replay FAIL dense post-prep +29.94%, burst p95 +4%; sparse wall +21.15% inconclusive. CPU dense prep -71.72%.
- 47705915651 inconclusive; 47706043997 clean wall +13.51%, dense post +24.05%; 47706271891 clean announce +0.003us confirmed (empty loop). No promotion.
- 47706550257 instrumented ABBA, 128 frames/mode/scenario, means us baseline->semantic: upload clean 0->0, sparse 69.743->58.801, dense 117.691->101.142, burst 69.748->66.109; consumer 380.076->326.685, 349.133->326.598, 534.062->328.246, 352.814->326.477; CPU wait 387.820->334.396, 426.679->399.684, 674.554->444.073, 435.746->404.149. Diagnostic only; WARP timestamps not hardware. Old gpu_interval includes submit/wait/cleanup, not pure GPU. Strict replay FAIL separately. No proven causal attribution to runner.
- 47706956533 after rewind strict FAIL dense post +3.15%, wall -12.91%, p95 -12.14%; 47707184330 strict FAIL clean wall +23.32%, post +25.65%; sparse/dense wall -22.43/-22.46%, burst +10.75% inconclusive. CI47707584366 (725c1e55): native/portable PASS, exact replay PASS, strict gate FAIL/inconclusive; wall +1.75/+1.69/+5.25/-3.28%, prep +28.34/-30.89/-62.83/-37.90%, post-prep +0.94/+6.99/+28.72/+4.75%. Dense +165.172us post-prep despite -100.348us prep. Never accept lucky reruns.
 
- cac83542: native-only single-body ordered/mapped event upload shares consumer ExecuteCommandLists; explicit COPY_DEST->COMMON restores original entry state. No change to mixed, scatter, multi-part, or separately timestamped diagnostic replay. Existing consumer fence retains both lists and payload; replay asserts inline path and exact bytes. Strict gate unchanged. Candidate not qualified; CI pending. Diagnostic timestamps still measure old separate-call path; do not infer inline benefit from them.

## Next work, prioritize actual production
1. P0 actual Pieces frontend: reference Mandy pieces_front.rs create/lock/root/BVH/UAV/fills. Connect NativeBook to registry/object lifecycle before +0x38 rewrite; resource::create_at_address and CPU map must resolve system address. Descriptor HostHeap.kept currently compares COM identity (different pieces in same buffer collide): per-placement lease, per-list retention, exact extent/generation, slot retirement. Root SRV/CBV consume exact views without legacy refresh; do not reinterpret GPU_UPLOAD as UAV. RT memory.rs uses append-only copy directory + raw UAVs and Memory::number requires ALLOW_UNORDERED_ACCESS; must design read-only SRV ABI or safe DEFAULT piece directory lifecycle with actual fence-based invalidation. Do not retain retired pieces forever or alias synthetic addresses. No actual title descriptor/RT integration yet.
2. Connect pager_front prepare/handlers/storage/release callbacks + unified 52-site installer in launcher; no partial activation. Periodic pressure trim and actual VRAM fragmentation tests. Prove prefix/padding, initial content, mutation/CPU/GPU alias handoff. AMD/Bazzite hardware and GPU_UPLOAD support unverified.
3. Actual HeapFeed admission from exact outer heap, physical alias atomicity across ALL mapping paths, GPU ownership/CPU handoff, deferred/cross-queue ordering, event coverage. Current test admission not production. Larp staging 16 MiB arenas and >4 MiB dedicated pieces, capacity/partial-deferred/overlap controls; Larp texture/mip/readback coverage, #611/#652/BTD review. No duplicate discovery.
4. Inspect newest CI and fix actual regressions, no softened gates or unchanged reruns. Combined representative streamed geometry/texture/storage workloads, exact readbacks and paired CPU/wall/tails/VRAM; separate timestamps, not WARP-only. No FPS claim until actual game evidence. Keep Draft.

## Checkpoint discipline
Update after material results or before chat/workstream changes. Pin SHAs, CI, decisions/blockers. Keep <=8 KiB; preserve history. Tracking-only commits here; no edits TL branch.
