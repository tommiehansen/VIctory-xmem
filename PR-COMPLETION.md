# PR — DR XLI final production qualification (2026-12-07)
Read [policy](https://github.com/tommiehansen/VIctory-xmem/blob/tracking/phases-8-10/ACTIVE-CHECKPOINT.md) first. Prior exact register: [c7fd19cc](archive/2026-12-07/PR-COMPLETION-DR40-c7fd19cc.md); [archive index](archive/old_archive.md). Re-read live SHA, archive superseded evidence verbatim, <=8 KiB. 30% Fill / 30% Copy / 25% regression / 15% handoffs. User DR XLI. CI: https://github.com/tommiehansen/VIctory-xmem/actions/runs/<run_id>. Strict correctness/performance; physical hardware optional; no upstream merges.

#760–769 published; #755/#760/#762/#769 Draft/hold. No upstream merges.
- #762 Draft 960b3559: adapted physical lows-17.52%, Submit CPU+3.79%; CI47840619372 diagnostic passed concurrent job/producer p99, no title causal closure. New pr/dr49-lane-inline-head-20261207 @2ffe3e9745759d36725c0d30fe1c4b825ed1501a CI47896838205: inline first blocked queue head, preserve order/dependencies/folded handling; independent blocked 1/2/4/16-queue strict gates + original WARP and concurrent tests. Pending. [Handoff](PR762-REGRESSION-HANDOFF.md).
- #767 Ready 3d0007a8, CI47826032000 both jobs PASS six exact/five timing gates; prior evidence archived. Physical combined exact report below.
- #761 Ready c557250f, CI47822047411 four exact/three gates PASS; prior evidence archived.
- #760 Draft updated public @1c080bd1f58cfbdb765fa3099db14a571363ad57, exact host.rs blob 6ea7fd11 from 5e49cf41 CI47844883129 PASS3 exact, empty-4.245444%, clear-2.667537%; old 3ab6c32e physical +1.90/+1.26%. Public body updated; mergeable. Reported regression causality remains open, not physical-GPU prerequisite. Earlier evidence archived.

Kyty P0 queued; attribution and license in Why; prior handoffs archived.

## Native admission #721
- #777 READY/mergeable @84bb62e942d226283ecbef1ee35b75c283e98790 CI47884671763 ALL4 PASS48/48, cold-1.51..-20.20%, warm-87.08..-94.87%, 6 request widths and 118 GPU words exact, rollback, count25 reject. Prior negative CI47884616163 +5.57% retained; frozen; archive full evidence.
- #773 CLOSED PERMANENTLY, no merge/reopen, stop all related development/CI. Full previous evidence preserved in [Persistent Native Resource ABI](https://github.com/tommiehansen/VIctory-xmem/blob/tracking/phases-8-10/PERSISTENT-NATIVE-RESOURCE-ABI-HANDOFF.md); prefix fix reference only. Lead assigns new architecture; PR qualifies only on handoff. #777/#721 pins preserved.

## Immediate delivery
- DR XLI audit: Dev XLVIII, Dev2 XL, Lead read; no new qualified handoff. Persistent ABI only on Lead assignment. Dev2 replication CI47895547139 Linux PASS/WARP FAIL actual State activation and groups255 fallback +1.0/+1.048298%; guest 3/3 PASS. Dev2 owns. #769 advisory already processed. No parallel source ownership.
- [DR32 Fill/Copy](https://github.com/tommiehansen/VIctory-xmem/blob/tracking/phases-8-10/DR32-DEV2-INDEPENDENT-DELIVERY.md) CI47848005760 6/6 PASS Vulkan Fill42/42 Copy21/21, 1512 pairs. Separate XMEM opt-in GFX10 templates, 64KiB..8MiB, exact ownership/barriers/fallback; credit TheCruZ/chenxiao07, verify license before publication. No replication dependency.
- Fill: @88d57304505f9706b54e816c8fab33e7e84479cb CI47894897178 exact guest/lease/bound-compute PASS; paired record/total % groups1 +3.979511/+2.320237,256 +32.995169/-37.378881,1024 +28.752643/-55.980957,32768 +2.655427/-91.054340. New pr/dr47-fill-paired-barrier-20261207 @b206dbdcae9633aa654513789494ea39cd08ac7c CI47896344860: reuse one COM barrier interface per clear, exact original enhanced/legacy waits; raw exact + singleton A/A diagnostic (no gate waiver). Pending. Prior pins/evidence archived.
- Copy: @29864b87b4e16700c8d4f349c22219554f8f0ad6 CI47894137086 guest exact and same-list early2/fallback1 PASS; record/total % groups1 +1.020408/+3.815890,256 -0.943396/-25.774936,1024 +4.650350/-46.528293,32768 -10.771889/-72.408879. New pr/dr47-copy-paired-barrier-20261207 @e09b7755eb37ccda194a29727029fa2d6cf14723 CI47896310106: reuse one COM barrier interface per copy, unchanged waits/owners; raw exact and singleton A/A, strict original gates. Pending. Earlier evidence archived.
- #769 Draft c741a002: comparable physical p99+21.77%, full -13.79%; prior exact/ISA/v28/queue evidence archived. Dev2 CI47889105324 closed replay caller cycles3/4, Submit wall2/4, GPU/total4/4: case4/19 wall p99 104.2→128.6us, median cycles131786→135941.5; case7/128 wall p99 147.8→150.4us despite cycle median gain. PR table updated; no causal frame closure, Dev2 owns diagnostic.
- Multi-Draw ownership ACK: Dev2 indirect, Dev targets/depth/query, PR compute/IA/root/coverage/lifetime. Separate branches.
- #768 Ready 5500afb2 CI47824593690; DR28 CI47841887003 PASS13 exact; unchanged.
- #753/#754/#747/#757 Ready; prior evidence archived.

- #755 Draft updated public @4129e780d23358d145387662e0898f786d177462 exact host.rs blob 27cb7929 from f438b040 CI47890004062 PASS original6/new6 gates, exact order/parts, new -2.76..-49.03%; body updated, mergeable. Old physical lows14.3→13.8/relay3.17→3.25ms/frame. New pr/dr48-relay-in-place-pending-20261207 @a4c714ccadb612b43816d4b16e673a227ca2b864 CI47896581960: rebuild remaining write intervals in-place under existing lock, remove temporary and coalescing allocations; exact count/ranges/invalid/overlap, six strict gates, original tests. Pending; causal title closure open.

## Regression closure
- Parked #608/#731/#670/#586 and Buffer Sweep: negatives archived. No equivalent reruns; exclusive owners unchanged.

- #776 READY/mergeable @400ffc93131442d7f482f498e7c0a521eb15bd5d CI47875071091 both PASS exact10/8 timing, mixed-62.97%, empty-95.00%; independent pass. Frozen; archived.

## Integration and delivered
- #774 Stencil Layout READY/mergeable @cd64a6e57db568a302d261de7b62e89ba6946333 CI47865774610 PASS 6/6 paired exact D24/D32. Prior table archived; unchanged.
- Dev owns PSO/Depth/Occlusion. PSO 47888598675 13/14; depth 47888550849 full11/16 independent12/16; new bound owner CI47894703876 full FAIL ref assertion, independent 11/16 FAIL (peak +1.258322%). Occlusion 434da2e9 CI47893693824 6/6 on/off+ABI, per-occurrence snapshots; combined 615d9cf3 CI47895310150 exact on/off+ABI+mixed PASS, #779 timing7/8 kind0 singleton total+2.368598%, best record-82.690330%,total-66.676018%. [PR review](DR38-OCCLUSION-RESULT-WRITE-REVIEW.md) updated; actual guest replay after detach and six fused fallback gates unresolved, no delivery. #779 READY/mergeable @7928a992fc39271ff6ef87f0f2e61cb246d6d30f CI47885620020 8/8, record-62.386548%,total-38.338776%, frozen.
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
