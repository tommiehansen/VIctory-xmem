# PR — DR XL final production qualification (2026-12-07)
Read [policy](https://github.com/tommiehansen/VIctory-xmem/blob/tracking/phases-8-10/ACTIVE-CHECKPOINT.md) first. Prior exact register: [c70104c3](archive/2026-12-07/PR-COMPLETION-DR39-c70104c3.md); [archive index](archive/old_archive.md). Re-read live SHA, archive superseded evidence verbatim, <=8 KiB. 45% Fill+Copy / 20% regression / 10% handoffs; 25% former #773 released to Lead. CI: https://github.com/tommiehansen/VIctory-xmem/actions/runs/<run_id>. Strict correctness/performance; physical hardware optional; no upstream merges.

#760–769 published; #755/#760/#762/#769 Draft/hold. No upstream merges.
- #762 Draft 960b3559: physical 1% lows-17.52%, Submit CPU+3.79%; CI47840619372 concurrent job/producer p99 improvements, no physical causality; adapted source unavailable. [Handoff](PR762-REGRESSION-HANDOFF.md).
- #767 Ready 3d0007a8, CI47826032000 both jobs PASS six exact/five timing gates; prior evidence archived. Physical combined exact report below.
- #761 Ready c557250f, CI47822047411 four exact/three gates PASS; prior evidence archived.
- #760 Draft 3ab6c32e: physical exact PASS empty+1.90%, clear+1.26%; event-first @5e49cf41 CI47844883129 PASS3 exact, empty-4.25%, clear-2.67%; completion proof preserved, physical hold. Archived.

Kyty P0 queued; attribution and license in Why; prior handoffs archived.

## Native admission #721
- #777 READY/mergeable @84bb62e942d226283ecbef1ee35b75c283e98790 CI47884671763 ALL4 PASS48/48, cold-1.51..-20.20%, warm-87.08..-94.87%, 6 request widths and 118 GPU words exact, rollback, count25 reject. Prior negative CI47884616163 +5.57% retained; frozen; archive full evidence.
- #773 CLOSED PERMANENTLY, no merge/reopen, stop all related development/CI. Full previous evidence preserved in [Persistent Native Resource ABI](https://github.com/tommiehansen/VIctory-xmem/blob/tracking/phases-8-10/PERSISTENT-NATIVE-RESOURCE-ABI-HANDOFF.md); prefix fix reference only. Lead assigns new architecture; PR qualifies only on handoff. #777/#721 pins preserved.

## Immediate delivery
- DR XL handoff audit: live Lead, Dev XLVII and Dev2 XXXIX read; no new qualified handoff beyond frozen #774/#776–779. Persistent ABI replacement unassigned to PR; 25% remains released to Lead. #769 advisory already processed. No parallel source ownership.
- [DR32 Fill/Copy](https://github.com/tommiehansen/VIctory-xmem/blob/tracking/phases-8-10/DR32-DEV2-INDEPENDENT-DELIVERY.md) CI47848005760 6/6 PASS Vulkan Fill42/42 Copy21/21, 1512 pairs. Separate XMEM opt-in GFX10 templates, 64KiB..8MiB, exact ownership/barriers/fallback; credit TheCruZ/chenxiao07, verify license before publication. No replication dependency.
- Fill: @56faf3d38f689d661c8ee9b4c98744c145df9d69 CI47892302541 exact guest activation/fallback PASS; recording/total paired % groups1 -3.905/-5.619, 256 +33.648/-38.596, 1024 +35.423/-57.115, 32768 +15.438/-92.651. FAIL 3 recording gates. New pr/dr46-fill-exclusive-lease-20261207 @88d57304505f9706b54e816c8fab33e7e84479cb CI47894897178: atomic deferred refresh+lease retention, eliminate duplicate heap COM owner in non-diagnostics exclusive clear slot (FillSlot owns resource through reset; null before release); keep original diagnostics, descriptors/barriers/visibility. Added distinct-slot retirement and existing bound-compute exact tests; all original guest timing gates preserved. Pending; earlier evidence archived. No Ready.
- Copy: @8e00112eb46bf452d279947a79ebce8885bf4fa0 CI47892045940 exact guest PASS; record/total % groups1 +2.111/-7.936, 256 +4.397/-23.058, 1024 -1.064/-50.290, 32768 -16.572/-72.728. Dispatch pooled medians ns 3750/3800,3850/3900,3900/3900,14300/12350; close 700/700,650/600,700/700,1900/2100. New pr/dr45-copy-batched-ownership-20261207 @29864b87b4e16700c8d4f349c22219554f8f0ad6 CI47894137086: paired registry lookup and ordered refresh under single locks, original lazy visibility, bounds/barriers/owners, explicit early activation and same-list native/fallback exact test, unchanged original timing gates. Pending; prior evidence archived. No Ready.
- #769 Draft c741a002: comparable physical p99+21.77%, full -13.79%; prior exact/ISA/v28/queue evidence archived. Dev2 CI47889105324 closed replay caller cycles3/4, Submit wall2/4, GPU/total4/4: case4/19 wall p99 104.2→128.6us, median cycles131786→135941.5; case7/128 wall p99 147.8→150.4us despite cycle median gain. PR table updated; no causal frame closure, Dev2 owns diagnostic.
- Multi-Draw ownership ACK: Dev2 indirect, Dev targets/depth/query, PR compute/IA/root/coverage/lifetime. Separate branches.
- #768 Ready 5500afb2 CI47824593690; DR28 CI47841887003 PASS13 exact; unchanged.
- #753/#754/#747/#757 Ready; prior evidence archived.

- #755 Draft b25d215b: physical porch25.60→25.82FPS, lows14.3→13.8, relay CPU3.17→3.25ms/frame. New pr/dr42-relay-reuse-batches-20261207 @f438b04080ed2e7538806983c9532c32579fd254 CI47890004062 PASS original6 and new6 gates, exact order/parts; reuse worker batch and remove normal flight-reference Vec, new paired -2.76..-49.03%. PR body updated, physical frame-tail causality unresolved. No public pin change.

## Regression closure
- Parked #608/#731/#670/#586 and Buffer Sweep: negatives archived. No equivalent reruns; exclusive owners unchanged.

- #776 READY/mergeable @400ffc93131442d7f482f498e7c0a521eb15bd5d CI47875071091 both PASS exact10/8 timing, mixed-62.97%, empty-95.00%; independent pass. Frozen; archived.

## Integration and delivered
- #774 Stencil Layout READY/mergeable @cd64a6e57db568a302d261de7b62e89ba6946333 CI47865774610 PASS 6/6 paired exact D24/D32. Prior table archived; unchanged.
- Dev sole PSO CI47888598675 13/14 FAIL depth_write split+0.058719%; Depth CI47888550849 both FAIL (prior 47886330124 full14/16 independent10/16). Occlusion CI47886680399 exact enabled/disabled 3 tests each, real queue/reset/release/fence, 8-case depth oracle hidden/equal/reverse IA3→0; CI47888716475/47889087938/47889463892 PASS exact, no strict timing. [PR ACK/review](DR38-OCCLUSION-RESULT-WRITE-REVIEW.md) query-specific Written token/owner only; Dev retains ownership, resubmit/overlap/per-submission write proof, integrate separately with frozen #779. Six fused fallback gates remain. #779 READY/mergeable @7928a992fc39271ff6ef87f0f2e61cb246d6d30f CI47885620020 8/8, record-62.386548%, total-38.338776%; frozen with #774/#776–778.
- Lifetime #761+#767 qualified @b08af292989201c77fb712f3ebff1fbe34b74d14 CI47852981015 both PASS eight timing gates and full exact evidence archived. Excludes held #755/#760/#762; unchanged.
- #763–766 v26 CI47835407077 / v28 CI47842192693 PASS; 1440 exact/arm, six AMD target/wave pairs. Order #763→#764→#765→#766→#769; full pins archived.
- #746/#748/#749/#752 CI47816342764 PASS; archived.
- #743/#751 Ready CI47817092512 PASS; archived.
- #742/#744/#745 CI47849484580 PASS42/42; order #742→#744→#745; archived.
- #742/#750 physical evidence archived.

## Transfer
- Transfer @cc238151 CI47839729781 WARP PASS exact COPY/DIRECT/readback/timestamps; no routing. [Handoff](DR29-PHYSICAL-QUALIFICATION-HANDOFF.md).

## Maintenance
- #778 READY/mergeable @65203b38feea463349bd73e8b1c54f43dc02e799 CI47876097774 PASS CPU262138/WARP137736 exact, AMD78/78, mean ISA-35.43%, peak-74.71%; attribution/cache/fallback archived, frozen. B actual corpus unavailable, no lowering. Dev2 Multi-Draw CI47887276293 green jobs but strict clamp6/16, native3/8, State2/5; Replication CI47887402409 WARP FAIL State records nonzero/root_srvs=[]; guest3/3, backend11/12; Lavapipe47887402260 native63/63,warm27/27,bypass27/27,fallback15/42. No Ready. Dev2 owns. Prior evidence archived.

- #709 Dev temporal oracle/capture exact PASS, no visual closure; #574 Dev-owned, #313 closed; HWRT/DR XV exclusive. Prior replies archived.

- #758/#763–766 Ready; exact standalone pins and evidence archived.
