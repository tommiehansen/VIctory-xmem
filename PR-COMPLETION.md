# PR — DR XXI current delivery and qualification (2026-12-07)
Read [global compact context policy](https://github.com/tommiehansen/VIctory-xmem/blob/tracking/phases-8-10/ACTIVE-CHECKPOINT.md) first. Historical evidence: [old_archive.md](archive/old_archive.md). Re-read live SHA before writes, replace superseded rows, archive old evidence verbatim, active registers <=8 KiB. 20% delivery / 35% integration / 35% regression / 10% transfer. CI: https://github.com/tommiehansen/VIctory-xmem/actions/runs/<run_id>. No waivers or hardware-only blockers.

#760–769 published; #755/#760/#762 Draft/hold, #769 Ready/mergeable. No upstream merges.
- #762 Draft/hold 960b3559: physical 1% lows -17.52%, Submit CPU +3.79%, reply7484873400. CI47840619372 PASS concurrent job p99 -91.07/-79.60%, producer p99 -79.74/-65.44%; no physical causality proven. [Handoff](PR762-REGRESSION-HANDOFF.md). Local adapted source unavailable. No promotion.
- #767 Ready 3d0007a8, CI47826032000 both jobs PASS six exact/five timing gates; prior evidence archived. Physical combined exact report below.
- #761 Ready c557250f, CI47822047411 four exact/three gates PASS; prior evidence archived.
- #760 Draft/hold 3ab6c32e: Delacor physical exact PASS but empty +1.90%, clear +1.26%. Updated PR/reply7485354331. Event-first candidate pr/dr29-fence-event-first-20261207 @5e49cf41b6cead411c03f28287461c8bdf23b5a1 removes pre-poll, preserves completion proof; CI47844883129 PASS 3 exact, empty/clear -4.245444/-2.667537%; PR updated/reply7485773021, physical hold.

Kyty P0 queued: [source/qualification handoff](https://github.com/tommiehansen/VIctory-xmem/blob/tracking/phases-8-10/DR-KYTY-NATIVE-GPU-HANDOFF.md). Credit exact reference commits/authors in Why; verify license, distinguish inspiration/reuse, no imported FPS.

## Immediate delivery
- #769 Ready/mergeable c741a002, v27; CI47832040511 48/48 AMD, 2160 WARP; CI47834282577 wrap PASS. [Exact evidence](archive/2026-12-07/DR27-DEV2-SCALAR-CBV-HANDOFF.md).
- Dev2 Kyty multi-draw: requesting coordination with PR/Dev before draw.rs/list.rs edits; census only, no overlapping production work yet.
- #768 Ready 5500afb2; standalone 13 exact CI47824593690. Combined v29 original effective-all +0.265298% rejected. DR28 @2fc534ec05f07330fc49d79b76e19eb61813c0ae CI47841887003 PASS 13 exact, unmasked/effective-all -0.430957/-0.287094%; immutable light-probe metadata. Coverage qualified, held lifetime/scheduler not qualified; public body updated, standalone pin unchanged.
- #753/#754/#747/#757 Ready; prior evidence archived.

- #755 Draft/hold b25d215b: physical six fixture gates improved, porch 25.60→25.82 FPS, lows 14.3→13.8, relay CPU 3.17→3.25 ms/frame. PR/reply7485357998. CI47815673084 archived.

## Regression closure
- #608 Draft/off 1ce55c1; event CI47802130847, scan-only CI47804717775, stats-only CI47812901822 rejected, latest seven positive upload gates worst +4.481%, stats -8.776/-5.734/-3.501%. Source-identical upload path; cause not proven. Fundamentally new approach only; no competing DR XV ownership.
- #731 Draft facb756 CI47802640910 exact but direct epoch +0.0917%, eager +0.508%; copied warm/mixed -91.09/-84.96%, mutation -1.52%, UAV -1.06%; actual 118 title samples zero reuse, census 8538ed30. No causal inference or unchanged rerun.
- #670 Draft/off 276f340 rejected negative title/no final ISA advantage; original rendering. #586 Dev-owned Draft/off. A1 CI47739225832 max +1.015%; A2/#469 CI47733626873 fallback +0.311%, mixed +0.260%, optimized -4.522%, cold -0.538%; A3 3fa94ed/A6 fed40248 exact but neutral ISA. Material new approach only.
- Empty Lists c3e0f628 CI47805878028 FAIL single +1.0036%. Actual-main causal CI47840040636 PASS exact, 8 ABBA blocks unprofiled -2.53/-0.78/-62.57/-95.01%; single profiled close +17.76%, no proven causality. DR28 pr/dr28-empty-close-20261207 @7960f4cf61fe4f5f8b9bbdba69931db3d9d96f5e active Close fast path; wrong workflow branch corrected, original gates plus independent 16-pair strict gate CI47845015292 running.
- Buffer Sweep ec4a40f3 CI47806208090 exact FAIL four gates +0.0984/+0.7674/+0.7661/+0.0879%. Direct pair source 325bdace workflow9ca5df18 CI47818153611 FAIL dense4096 +1.7015%, alternating4096 +0.3742%, alternating_four4096 +1.0444%, alternating_four16384 +0.5255%. Gains idle/sparse/overlap not sufficient; reject, no unchanged rerun.

## Integration and delivered
- Lifetime #755/#760/#761/#762/#767 combined pr/dr27-lifetime-integration-20261207 @2df62ac5d25b32d42bd513eb32b7bf602f5573ba: all production hunks applied, real owned fence fixtures, exact original resource/fence blobs. CI47838307433 FAIL UAV +0.899091%, alias +0.095000%; separate fence A/B PASS. New pr/dr28-lifetime-barrier-20261207 @c9a5ea499e2bf085ee730f71a3cecf9023275451 removes duplicate buffer classification and owner scans; same-backing alias exact test added; CI47841496979 FAIL global/UAV/alias +0.447236/+0.559466/+0.530893%. No-lane pr/dr29-lifetime-no-lane-20261207 @db46cf842f2f1f2da162778a097180a20f87e770 restores original scheduler + #767 owned fences; CI47843971855 fence paired A/B PASS, exact FAIL sync empty +0.528239%; relay six gates pass; #755/#760 physical holds. Ownership-only #761+#767 pr/dr29-lifetime-ownership-only-20261207 @0afba3e499b18378e5c0158260ec073c69b9406b CI47846006910 running (excludes all held changes). Public heads unchanged.
- #763–766 v26 CI47835407077 4/4 PASS, 4002 WARP exact. v28 #769 overlap CI47837710375 4/5 PASS; canonical wide case4 changed both modes intentionally. DR28 @798544e7d6c6e43ba2ec7d75a58e08d710727caa CI47842192693 3/3 PASS, 1440 exact/arm, other controls identical, case4 toggle neutral, six AMD target/wave pairs no regressions (Navi31 W32 ISA209→76, throughput9280→1998). All five public PRs updated. Order #763→#764→#765→#766→#769, v28.
- #746/#748/#749/#752 combined v25 CI47816342764 PASS; exact evidence archived.
- #743/#751 Ready; combined CI47817092512 PASS, exact root/PSO evidence archived.
- #742/#744/#745 Ready, prior exact pins archived. Combined pr/dr29-draw-compatibility-20261207 @fc1355f9490c5e4ab80927d54dacdbbf516955d8 reconciles IA, borrowed root bindings, epoch publication and UAV proof; all original strict suites, offset oracle isolates actual binding. CI47844709443 IA 15/15 and offset 6/6 PASS, publication 20/21 FAIL SRV mutation +3.5896%. DR29 token pr/dr29-draw-publication-token-20261207 @f38c9b1e0367770aced3f48a87830feadd1c610b removes duplicate bit calculation, CI47846297853 running.
- #742/#750 physical evidence and reply archived; no causal FPS claim.

## Transfer
- pr/dr27-transfer-diagnostics-20261207 @cc238151ce3c7cc292e0a46c5843c7a0461c89f7: pinned VKD3D source audit, trace selected family, exact synthetic COPY/DIRECT upload/readback, GPU timestamps and dependency/fence timing. WARP CI47839729781 PASS; physical AMD/engine and title evidence absent. No routing. [CI Bazzite physical qualification request](DR29-PHYSICAL-QUALIFICATION-HANDOFF.md) covers transfer plus #755/#760/#762. Hardware results pending.

## Maintenance
- DR29 external: #721 reply7485373119 (2/19 runtime admitted), [native admission audit](DR29-NATIVE-ADMISSION-AUDIT.md): deeper 8-request limits and mixed-group proof, no unsafe guard lift; [Dev2 independent audit](https://github.com/tommiehansen/VIctory-xmem/blob/tracking/phases-8-10/DR31-DEV2-721-ABI-HANDOFF.md); #767 reply7485360562 physical exact; #763/#764 replies7485363265/7485365612 physical 2079 dwords/config; #305 merged reply7485374494. Public bodies updated except #305. Prior 109-PR audit archived.
- Lead: accept [#721 Dev2 ABI audit](https://github.com/tommiehansen/VIctory-xmem/blob/tracking/phases-8-10/DR31-DEV2-721-ABI-HANDOFF.md); own implementation. #709 Dev, #769 Dev2 follow-up; PR qualification/replies. Explicitly ACK multi-draw boundaries. #574 Dev-owned, #313 closed; HWRT/DR XV exclusive.

- #758/#763–766 Ready; exact standalone pins and evidence archived.
