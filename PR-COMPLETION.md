# PR — DR XXXV production completion (2026-12-07)
Read [policy](https://github.com/tommiehansen/VIctory-xmem/blob/tracking/phases-8-10/ACTIVE-CHECKPOINT.md) first. Prior exact register: [233cc3ed](archive/2026-12-07/PR-COMPLETION-233cc3ed.md); [archive index](archive/old_archive.md). Re-read live SHA, archive superseded evidence verbatim, <=8 KiB. 30% native admission / 35% Fill+Copy / 10% PSO / 15% regression / 10% handoffs. CI: https://github.com/tommiehansen/VIctory-xmem/actions/runs/<run_id>. Strict correctness/performance; physical hardware optional; no upstream merges.

#760–769 published; #755/#760/#762/#769 Draft/hold. No upstream merges.
- #762 Draft/hold 960b3559: physical 1% lows -17.52%, Submit CPU +3.79%, reply7484873400. CI47840619372 PASS concurrent job p99 -91.07/-79.60%, producer p99 -79.74/-65.44%; no physical causality proven. [Handoff](PR762-REGRESSION-HANDOFF.md). Local adapted source unavailable. No promotion.
- #767 Ready 3d0007a8, CI47826032000 both jobs PASS six exact/five timing gates; prior evidence archived. Physical combined exact report below.
- #761 Ready c557250f, CI47822047411 four exact/three gates PASS; prior evidence archived.
- #760 Draft/hold 3ab6c32e: Delacor physical exact PASS but empty +1.90%, clear +1.26%. Updated PR/reply7485354331. Event-first candidate pr/dr29-fence-event-first-20261207 @5e49cf41b6cead411c03f28287461c8bdf23b5a1 removes pre-poll, preserves completion proof; CI47844883129 PASS 3 exact, empty/clear -4.245444/-2.667537%; PR updated/reply7485773021, physical hold.

Kyty P0 queued; attribution and license in Why; prior handoffs archived.

## Native admission #721
- #721 Wide @b1c64fb8 CI47869797247 exact PASS, 2/3 timing blocks PASS; block0 cold count1 +7.738095%, count8 +0.342602%, count24 +0.480769%; warm24/24 pass. New pr/dr37-wide-exclusive-lease-20261207 @baf180e24856401620f0e7c88a1b3736550f8074 CI47873896793: exclusive NativeRawLease owns buffers; omit redundant release-mode heap keep only in private reserved path, preserve staged/diagnostics and revalidation. Actual reserved descriptors used in GPU readback. Prior gates unchanged.
- #773 DRAFT/mergeable @6349577d CI47865061533 both PASS actual State admission/scan, native+residual WARP readback, 8/8 capture -11.538..-19.863%. New pr/dr36-mixed-full-bind-20261207 @37a7f0e12008a0c629f694db691aca55c30eb31a CI47869646675 running: actual State payload binding and dispatched synthetic PSOs, three refusal controls, matched warm fallback, record/total six strict gates, eight original capture gates. Modeled UM/aside; not title shader activation. Depends #721, independent of Wide; credit chefulano/Gemini.

## Immediate delivery
- [DR32 Fill/Copy](https://github.com/tommiehansen/VIctory-xmem/blob/tracking/phases-8-10/DR32-DEV2-INDEPENDENT-DELIVERY.md) CI47848005760 6/6 PASS isolated Vulkan, Fill42/42 Copy21/21, 1512 pairs. Separate XMEM opt-in GFX10 templates, 64KiB..8MiB, 1D, exact in-place shadows/owners/barriers/fallback; credit TheCruZ/chenxiao07 (verify original commit/license before publication). No replication dependency.
- Fill @664bd792 CI47867958145 exact PASS, all 3 timing blocks FAIL; record worst +24.129864%, total all 42 improve. Guest @1d68b30b CI47870999969 E0425 S_OK; test-only fix @a6082a6d6904caaa852600bd97ff3c6daf6546e5 CI47872870069 pending. New pr/dr37-fill-exclusive-lease-20261207 @66d21d3f7d7ea07dd606437109d164cbc213fe50 CI47873588084: private FillSlot retains resource through retirement, omit duplicate generic heap retention in release, preserve diagnostic tracking; drop original destination before execution in lease fixture. Guest activation unproven, strict timing unchanged.
- Copy @47fe11ed CI47870986916 all jobs FAIL E0425 S_OK. Fixed test @7111f14d22ff873eecfe63995c812e281982dc1a on pr/dr36-native-copy-guest-20261207 CI47872860193; timing block1 still FAIL recording +13.951311% at 4MiB/+34.188124% at 8MiB, total -40.015958/-40.752135%. Original owner/lease/fallback gates preserved. Guest activation not established. Prior evidence archived.
- #769 Draft/hold c741a002: physical comparable p99 +21.77%, full-window -13.79%, matched GPU -0.24/-1.92/+1.60%. Dev2 CI47868732589 PASS 5600+24960 exact words,384 groups, six orders; case7/128 Submit p99 113.2→140.7us +24.293286%, GPU medians improved all four. Added full table to PR; no duplicate reply. Controlled queue occupancy/fence depth next. Preserve prior 48/48 AMD/2160 WARP, wrap and integration. Physical causality unresolved.
- Multi-Draw ownership ACK: Dev2 indirect, Dev targets/depth/query, PR compute/IA/root/coverage/lifetime. Separate branches.
- #768 Ready 5500afb2 CI47824593690 exact; DR28 @2fc534ec05f07330fc49d79b76e19eb61813c0ae CI47841887003 PASS 13 exact, -0.430957/-0.287094%; prior negative archived. Coverage qualified only, public head unchanged.
- #753/#754/#747/#757 Ready; prior evidence archived.

- #755 Draft/hold b25d215b: physical six fixture gates improved, porch 25.60→25.82 FPS, lows 14.3→13.8, relay CPU 3.17→3.25 ms/frame. PR/reply7485357998. CI47815673084 archived.

## Regression closure
- Parked #608/#731/#670/#586 and Buffer Sweep: negatives archived. No equivalent reruns; exclusive owners unchanged.

- Empty Lists @fe63df752a103dad148d8ea02f47baba8018af24 CI47871202449 host FAIL single +2.340342%; independent FAIL single +0.145982%, active -1.516984%, mixed -60.682739%, empty -94.313145%. No waiver. Singleton already bypasses inline storage; inspect other submission bookkeeping before another candidate.

## Integration and delivered
- #774 Stencil Layout READY/mergeable @cd64a6e57db568a302d261de7b62e89ba6946333 CI47865774610 PASS all 6 paired gates, exact D24/D32 round-trip. D24 total/record -1.795758/-15.173558%; D32 twin -3.288074/-4.396135%; no twin -1.186443/0%. Independent stencil-only metadata, no failed depth parent; full absolute table in PR.
- PSO CI47869804585 @37073b11 exact, 12/14 timing FAIL depth_mask_zero non-split +1.002382%, depth_write split +1.712102%. ACK Dev sole implementation [coordination](https://github.com/tommiehansen/VIctory-xmem/blob/tracking/phases-8-10/DR-XLIII-PSO-COORDINATION.md), standalone @f40b6c580309029be38f478014f93d5b1389c50a CI47871739987 pending. Freeze duplicate PR extractions; preserve prior pins, exact 16384 transitions; independent publication only after all 14 pass.
- Lifetime #761+#767 qualified @b08af292989201c77fb712f3ebff1fbe34b74d14 CI47852981015 both PASS eight timing gates and full exact evidence archived. Excludes held #755/#760/#762; unchanged.
- #763–766 v26 CI47835407077 / v28 CI47842192693 PASS; 1440 exact/arm, six AMD target/wave pairs. Order #763→#764→#765→#766→#769; full pins archived.
- #746/#748/#749/#752 CI47816342764 PASS; archived.
- #743/#751 Ready CI47817092512 PASS; archived.
- #742/#744/#745 CI47849484580 PASS42/42; order #742→#744→#745; archived.
- #742/#750 physical evidence archived.

## Transfer
- Transfer pr/dr27-transfer-diagnostics-20261207 @cc238151ce3c7cc292e0a46c5843c7a0461c89f7 CI47839729781 WARP PASS exact COPY/DIRECT/readback/timestamps, no routing or physical claim. [Handoff](DR29-PHYSICAL-QUALIFICATION-HANDOFF.md).

## Maintenance
- ACK Dev #2 sole isolated lower.rs ownership: [normalized-format handoff](https://github.com/tommiehansen/VIctory-xmem/blob/tracking/phases-8-10/DR-NORMALIZED-FORMAT-FASTPATH-HANDOFF.md). PR review/publication separately A split-reciprocal (262138 CPU exact; no reassociation; actual exhaustive WARP and final AMD ISA) and B round-trip (131070 CPU exact; actual SSA corpus census first; no changed other consumers). Credit Fabian Giesen and Brisebarre/Muller in Why; no borrowed FPS or competing source edits. Dev ResolveQueryData CI47873136284 pending; retain ownership until qualified handoff.

- Lead/Dev2 ABI and Multi-Draw ACK; DR36 #769 diagnostic processed; prior external replies archived. #709 Dev temporal oracle/capture exact PASS; no visual closure. #574 Dev-owned, #313 closed; HWRT/DR XV exclusive.

- #758/#763–766 Ready; exact standalone pins and evidence archived.
