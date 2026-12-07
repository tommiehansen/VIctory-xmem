# PR — DR XXXVIII final production qualification (2026-12-07)
Read [policy](https://github.com/tommiehansen/VIctory-xmem/blob/tracking/phases-8-10/ACTIVE-CHECKPOINT.md) first. Prior exact register: [0ad29270](archive/2026-12-07/PR-COMPLETION-0ad29270.md); [archive index](archive/old_archive.md). Re-read live SHA, archive superseded evidence verbatim, <=8 KiB. 45% Fill+Copy / 25% mixed / 20% regression / 10% handoffs. CI: https://github.com/tommiehansen/VIctory-xmem/actions/runs/<run_id>. Strict correctness/performance; physical hardware optional; no upstream merges.

#760–769 published; #755/#760/#762/#769 Draft/hold. No upstream merges.
- #762 Draft 960b3559: physical 1% lows-17.52%, Submit CPU+3.79%; CI47840619372 concurrent job/producer p99 improvements, no physical causality; adapted source unavailable. [Handoff](PR762-REGRESSION-HANDOFF.md).
- #767 Ready 3d0007a8, CI47826032000 both jobs PASS six exact/five timing gates; prior evidence archived. Physical combined exact report below.
- #761 Ready c557250f, CI47822047411 four exact/three gates PASS; prior evidence archived.
- #760 Draft 3ab6c32e: physical exact PASS empty+1.90%, clear+1.26%; event-first @5e49cf41 CI47844883129 PASS3 exact, empty-4.25%, clear-2.67%; completion proof preserved, physical hold. Archived.

Kyty P0 queued; attribution and license in Why; prior handoffs archived.

## Native admission #721
- #777 READY/mergeable @84bb62e942d226283ecbef1ee35b75c283e98790 CI47884671763 ALL4 PASS48/48, cold-1.51..-20.20%, warm-87.08..-94.87%, 6 request widths and 118 GPU words exact, rollback, count25 reject. Prior negative CI47884616163 +5.57% retained; frozen; archive full evidence.
- #773 Draft @6349577d. CI47887564909 @c2357042 exact/capture PASS, full-bind6/6 FAIL native record+212.895902%/total+4.567651%, cold+15.465402/+2.622337%, warm+20.330579/+1.682308%. CI47889648652 @d7359f23 exact/capture8/8 PASS (-21.63..-45.91%), full6/6 FAIL. 32-sample phase medians us: preflight0.20/capture0.30/resolve0.90/key0.50/publication5.75/final proof0.30/retain0.50/bind2.90; generic entire record2.75, native12.05. Publication dominates. New @88c84c31 CI47891314341 uses stable guest record key, existing exact-entry cache, missing-only reserved publication and final proof+reserve before commit. Full-bind5/6 FAIL native+219.08/+2.70%, cold+15.94/+0.37%, warm+18.41/-0.59%; capture PASS, exact pending. PR updated, Delacor reply7491650836: physical revised native record+25.62..72.82%, total+3.24..13.22%, warm+0.53..2.93%, census0/87109. Prior capture/prefix evidence archived; no Ready.

## Immediate delivery
- [DR32 Fill/Copy](https://github.com/tommiehansen/VIctory-xmem/blob/tracking/phases-8-10/DR32-DEV2-INDEPENDENT-DELIVERY.md) CI47848005760 6/6 PASS Vulkan Fill42/42 Copy21/21, 1512 pairs. Separate XMEM opt-in GFX10 templates, 64KiB..8MiB, exact ownership/barriers/fallback; credit TheCruZ/chenxiao07, verify license before publication. No replication dependency.
- Fill: cache fixture @adfa6a83 CI47887289658 native256 exact, translated1 FAIL; canonical modeled UM fixture @e45342bf CI47889479829 both exact PASS. @d1e99262 CI47890440821 actual guest pairs exact all4, record native+66.94..104.18%, total-29.67..-90.80%, small fallback+2.83/+15.11% FAIL. Earlier recorder phases CI47875299098, original timing failures archived. New pr/dr44-fill-before-bind-20261207 @56faf3d38f689d661c8ee9b4c98744c145df9d69 CI47892302541: exact early guard, no shader PSO/root bind, canonical heaps only after proof, pending plane fallback, original waits/writes, explicit early activation counter. All existing guest gates; raw timing gates still outstanding. No Ready.
- Copy: @4c55d56c CI47887317027 native256 exact, translated1 FAIL; modeled canonical UM @0a2fd900 CI47889515679 both exact PASS. @318c89cc CI47890485789 redundant COM owners removed only where refresh holds both placed Shadows; actual guest pairs exact all4, fallback -6.68/-3.02%, native record+43.77..54.17%, total-29.46..-72.43% FAIL. New pr/dr44-copy-before-bind-20261207 @8e00112eb46bf452d279947a79ebce8885bf4fa0 CI47892045940: early guarded buffer-only copy skips PSO/root/heap bind, retains existing state, maintenance and exact lifetime/barriers, pending plane uses original path. Need explicit early activation/same-list fallback proof and original raw timing closure. No Ready.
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
