# DR XV: unified semantic GPU memory — implementation checkpoint
Status: in development; no PR or performance claim yet.
Base: upstream main 8c4e6633098326b94873f86140974306824b0cce.
Dedicated owner: DR XV Dev; no unrelated branch changes.

## Source provenance
GPL-3.0-or-later; upstream and reference repositories contain GPLv3 license.
- BoyfriendOfMandy/victory-linux-nvidia #149, merge 51c18bd0516bdba51a0174bfbaefc780545f8b07: detours, engine root sizes and production binding integration.
- #150, merge 0db9a7e7eacf84267933aab8a6f0c5d0bc63c9d6: final generations, write-combined heap, GPU-owned buffers and placed buffer objects.
- #151, merge 3e4d09d25b7d92b1af7514aaa338e82cc7adae1d: graphics HeapFeed, fed shadows, upload capture, queue ordering and diagnostic checks.
- iceboerg00/larp-amd a02f9164: heapfeed.rs, heap_events.rs, hooks.rs, shadow.rs, sparse.rs and texheap.rs. Initial import history for heapfeed: 85b5b41a99d7685823ce43854b5f524f3109f536 (from larp 1c2a608).
Reference files and PR patches retrieved, interface and dependency audit ongoing; no claim that the full port has been qualified.

## Implemented first slice
- 1bfb6372: port hash-checked loader detour and root setter infrastructure; exact original image hash; both sites validated before installation; event sink published only after both hooks succeed. Partial hooks forward to originals with no semantic event sink.
- 23e174ff: real graphics and compute SRV recording stores the engine-provided length; refresh uses the smaller of the stated length and shadow remainder. Descriptor extent, CBV/UAV behavior and unsized fallback unchanged. A mismatched/expired event is consumed, not recycled. Root sizes are thread/kind-separated. This is a conservative adaptation of Mandy #149.
- One process-lifetime master opt-in: `VICTORY_SEMANTIC_MEMORY=1`. Default disabled. Unsupported executable hashes refuse the hooks. No live A/B switching.
- Initial CI covers Linux pure logic, Windows live synthetic detours and root-size unit tests, and native application compilation. Actual WARP/production replay and comparative benchmarks still required.

## Initial overlap register (provisional)
| Mechanism | Classification | Reason |
|---|---|---|
| Mandy #149 exact root lengths | Integrated (initial code, qualification pending) | Supplies engine range information |
| Existing legacy shadow/watch | Required fallback | No admitted HeapFeed region yet |
| #652 announced credit + freshness recheck | Supersession candidate, not established | Still uses write-watch; paired net benefit not established in its PR |
| #611 placed streamed geometry | Integration candidate, not established | Requires exact CPU/GPU alias and fence lifetime contract; current frame/time reuse policy is not proof of retirement |
| BTD generation and sparse ownership work | Integration candidate | Audit pinned revisions and unify registry before importing |
| Mandy #150/#151 and Larp HeapFeed | Required implementation, not yet integrated | Port lifecycle/event table, persistent heap, fence ordering and checker |

## Remaining gates
Complete audit of the full reference implementations and history before corresponding code is ported. Root size carry still assumes the matching setter's view covers shader reads; same-address reuse and actual engine callback order require replay validation. The root-size port alone is not discovery elimination.
One authoritative ownership registry, complete graphics HeapFeed, streaming geometry, event-time capture, independent diagnostic model, explicit GPU-owned exclusions and real fence retirement remain mandatory. No shadow or write-watch bypass has been introduced.
Compare real production baseline vs existing ownership vs DR XV vs compatible combinations using warmed ABBA/BAAB and exact-output oracles. Record absolute CPU/submit/complete timing, calls/bytes/waits/VRAM and frame distributions in Markdown tables. No benchmark or FPS claim yet. Physical AMD gameplay is follow-up, not a promotion blocker.

## Reproduction (initial)
```sh
cargo test --locked -p victory-loader --lib detour::tests
cargo test --locked -p victory-loader --lib root_sizes::tests
cargo test --locked -p victory-gpu --lib rootsize::tests
cargo check --locked -p victory
```

## Review correction
CI 47680269836: Windows loader detour and root-hook tests passed; Linux failed before DR XV tests due to existing unconditional Windows imports in crash.rs and keyboard_events.rs. Use an isolated portable harness compiling the same production sources on Linux, without editing unrelated platform code. Native Windows compilation remains required. Portable harness is not a full native application test.
Root sizes are now observation-only until actual context/slot and allocation generation association is proved. Address equality alone can match an unrelated bind at a reused address. Hints expire at frame boundaries or a different root bind, but no legacy refresh can be shortened on those hints alone. This is intentionally a correctness gate, not a performance result. Detours refuse cross-page writes and check/restore protection and instruction-cache publication before activating; unrecoverable rollback aborts before title execution rather than running damaged instructions.

## Ownership implementation slice
c2a933c9 ports all 11 #150 lifecycle hooks (creation, release, lock/unlock, ring classes). The sink is published only on complete preflight and installation; failure injection tests cover all eleven positions. Not installed by the app until the semantic consumer is ready.
The unified registry and replica coverage implementation adapts Mandy finals/Held and the BTD sparse epoch evidence f77f25f/0ed0160. One allocation registry contains every ownership class with a secondary object index, explicit allocation lifetime, unique content generation, and exact non-overflowing intervals. Overlapping aliases poison both lifetimes rather than evict an existing owner. Whole exclusive write-lock completion can establish an immutable generation; partial/ambiguous locks and unknown writes remain legacy. The replica proof is per-copy coverage at a current generation, not a competing authority. No GPU-owned transition, retirement, upload, or scan bypass is wired yet. Integration must connect validated reservation/placement events, HLE writes, submitted producer ordering, real fence lifetime and checker before any fast-path authorization. BTD's existing texture subresource masks remain backend evidence (recorded-only is not submitted proof); legacy write-watch sparse epochs are fallback, not authoritative semantic ownership. No claim of elapsed savings.

## CI follow-up
47680269836 native detour/root-size unit tests and release app check passed; diagnostics compile failed at draw/tiled.rs with stale one-field Root::View. 47680780375 and 47680981123 portable tests passed all except the root-size telemetry text assertion (old wording); native 47680780375 had the same assertion failure. Correct both and keep all exact checks. Also invalidate the named allocation for an unknown/mismatched unlock even when its provided span is unrelated. No qualification is inferred from incomplete runs.

## Production lifecycle observation
The actual application installs all 11 lifecycle detours under the master opt-in, publishes the observer only after successful installation, and routes verified creation/release/lock events into the unified registry. XMem reservation provenance uses the exact original WC tuple; uncertain rings, borrowed allocations, readback and GPU-write binds are excluded. Explicit allocation, free, remap, kernel-write and recorded GPU-write events revoke classifications. Guard-fault paths are deliberately not locked by this observer. No semantic proof is consumed by a refresh or submission yet: complete event coverage, ordering, aliases and fence lifetimes must be qualified first. Reservation metadata and replica coverage are not independent ownership authorities. CI includes synthetic engine layout/eligibility and reservation lifetime regressions.

## Graphics heap event translation (#151)
Port the full 16-event translation implementation and its source tests, including transient pages, frame heap flips, graphics/compute enqueue/kick, material setters, record pool, draw packets and instance lists. Exact executable gate and complete preflight precede all hook placement; event publication requires every hook. Fault injection covers each failed placement. The cache-writeback whole-leaf RVA/length/hash is pinned from the reference, not yet hooked. Alignment rewrites are intentionally deferred; legacy constant filling stays intact. The app does not install these 16 hooks until cache-writeback, upload capture, GPU-owned ranges and actual queue/fence integration qualify together. Remaps now revoke reservation provenance; disabled GPU-write path avoids new range calculation.

## Event-time upload backend
Larp a02f9164 queues immutable upload pieces and sends them before consumers. Mandy #151 instead takes bytes into its mutable shadow CPU side. XMEM already has host/send.rs's shared SPARE memory pool, per-submission CardPlan and actual completion retirement. Reuse that pool; do not import a second staging allocator. EventBatch captures bytes immediately into exclusively owned mapped buffers, partitions out GPU-owned intervals and overlays last-writer byte ranges into disjoint copy commands. An invalid range/allocation failure poisons the batch; changed exclusions refuse recording, never fall back to stale contents. The native WARP test uses the same capture and record methods, real default-heap resource, actual queue submissions and fence then exact 8192-byte consumer readback. The independent portable byte oracle checks overlap ordering across 2000 announcements. EventBatch is not yet attached to the live heap hooks or CardPlan; production activation, event lock order, actual ownership exclusions and full lifetime integration remain required. No elapsed/FPS claim.

Review hardening: range splits use relative arithmetic even at usize::MAX; malformed GPU exclusions poison the batch rather than silently admit bytes. WARP fixture injects failed staging allocation and verifies failure is sticky and emits no copies. No activation on an incomplete ownership transition.

## Submission integration
EventUpload owns the destination and immutable EventBatch; CardPlan now accepts this directly, records semantic copies in the existing prelude before consumers, refuses any simultaneous legacy dirty sends to the same destination, and returns event staging to the existing pool only via card_done after the consumer fence. The WARP fixture now goes through card_before_events/card_done rather than a private upload submission implementation. The app still has no live persistent heap admission; card_before invokes the new shared path with no event batch until the exact live ownership and capture source are connected. This is native production submission infrastructure qualification, not evidence that the game uses HeapFeed.

## Cache writeback hook
Port Mandy's verified complete 30-byte cache-writeback leaf (same RVA/hash), reuse the existing detour protection/rollback helper rather than a second patch implementation. Preflight the leaf and all 16 graphics hooks before patching; replace the leaf last and publish events only after all 17 sites succeed. The host-coherent leaf replacement preserves the reference's release ordering and emits the engine statement; no title bytes are stored in the repository. Tests include full-leaf hash/extent/entry checks and a failed final leaf placement. No game installation until the heap backend is connected.

## Unified graphics ownership and event capture
The registry now contains the graphics-heap reservation union from exact successful flags=0x27 allocations and the GPU-owned range announcement. Graphics capture has one admission proof, immutable per-event payloads, bounded pending data, exact CPU-source reads, no host allocation under the registry lock, sticky post-admission failure, and optional independent byte comparison for missed/late events. Changed GPU ownership is refused until a fence/readback or complete producer transition is proved. EventUpload can stage the detached payload through the existing send pool. The complete 17-site graphics hook set is connected to the real app only in explicit diagnostic observation mode (master switch + VICTORY_SEMANTIC_MEMORY_DIAGNOSTICS=1); no live replica admission/direct binding yet. This deliberately does not change legacy rendering or claim scan elimination. Initial failure before a destination escapes allows legacy; post-admission failure refuses the proof. Tests exercise exact union, missing GPU initialization, immutable capture, independent missed-write oracle, ownership/remap and source failures.

## Persistent replica on actual submission path
The singleton Replica retains the native device-local resource and exact single-registry proof. Host::card_before now detaches live immutable announcements, stages them outside the registry lock using the existing send pool, verifies ownership before recording and retains resource/staging via CardPlan and Flight. A poisoned proof or allocation failure after publication is fatal, never a stale legacy fallback. A separate WARP fixture calls the same registry reservation/event callbacks, exact process-memory capture, admission and ordinary card_before/card_done path with an actual persistent resource and GPU-owned producer; independent readback oracle verifies initial fill, overlap, excluded GPU bytes, a clean submission with no uploads, deferred source mutation, and late-write detection. The application still only observes graphics events under the diagnostic control; title resource lookup has not been authorized to admit a replica until UMA/alias and GPU-written/CPU-consumer contracts are established. This fixture is not gameplay qualification.

## Live legacy coverage audit
Add a bounded 64 MiB event snapshot audit inside the existing unified registry, diagnostics-only and not a second ownership model. It captures the actual announced CPU bytes even before any replica is admitted, clips to successful graphics reservations and known CPU-owned ranges, then compares independently against real deferred refresh and in-place binding requests during native submission preparation. Reuse disjoint last-writer interval indexing; unknown, mismatched, unreadable and dropped bytes are distinguished. Reset evidence on ownership changes and conflicting writes/remaps. Reports are submission-time samples (up to 4096 unique read requests per list), not proof of every GPU read or ordered title queue boundary. No render-path repair, bypass or activation. Test deliberately missed writes and ownership transitions; the diagnostic evidence is required before admitting real title memory.

## Address-directory integration
The native shader address directory now resolves admitted pages before direct UMA and arena paths, with exact resource identity, 32-bit offset and per-page ownership. CPU-only pages are read-only; GPU-only pages writable; mixed or straddling pages cannot represent the required byte-granularity contract and are refused. Existing incompatible directory entries are never overwritten after publication. Fault-time placement uses the same mapping; opening a GPU-written page cannot widen write permission across the heap. Direct UMA APIs that still require title-memory identity fail closed on an admitted overlap rather than substituting an unrelated resource. This is defensive integration, not an admission proof; the production replica remains disabled pending actual UMA alias isolation and deferred ordering evidence. Portable tests cover page permissions and boundary cases.

## Title submission boundary qualification
Preserve original graphics event revision through XMEM's existing deferred translation queue, split submissions, joins and waits. Joined jobs carry the minimum and maximum source revisions; the actual host submission records advanced, mixed and reordered boundaries without changing legacy scheduling. The admitted replica drains pending captures only if the original title boundary is exact at the registry lock; an older/mixed/unknown boundary refuses rather than sending later events to an earlier consumer. This deliberately does not solve general cross-queue versioning yet. Real gameplay admission remains disabled. Unit tests confirm that rejected boundaries never consume pending payloads, and report reorder/mix counters. WARP direct fixtures do not use the title queue and retain explicit ordering.

## Fence completion contract
The semantic CardPlan now requires an explicit completed consumer fence before its immutable staging can return to the existing pool. Both synchronous and deferred flights verify actual D3D12 completion before publishing completion or landing title-visible results, including the case of a clean semantic consumer with no new uploads. Reject zero/unsignalled, incomplete and device-removed (UINT64_MAX) values. WARP fixtures pass the real private fence they waited for. Legacy submissions retain their existing handling. Portable negative tests cover all invalid fence states.
