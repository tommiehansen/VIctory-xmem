# PR — DR XXX current delivery and qualification (2026-12-07)
Read [global compact context policy](https://github.com/tommiehansen/VIctory-xmem/blob/tracking/phases-8-10/ACTIVE-CHECKPOINT.md) first. Historical evidence: [old_archive.md](archive/old_archive.md). Re-read live SHA before writes, replace superseded rows, archive old evidence verbatim, active registers <=8 KiB. 30% native admission / 35% regression / 25% integration / 10% transfer. CI: https://github.com/tommiehansen/VIctory-xmem/actions/runs/<run_id>. User policy: exact production-path CI + relevant benchmarks suffice for Ready. Physical AMD/title capture optional; investigate reported regressions with available evidence, never require unavailable hardware alone.

#760–769 published; #755/#760/#762 Draft/hold, #769 Ready/mergeable. No upstream merges.
- #762 Draft/hold 960b3559: physical 1% lows -17.52%, Submit CPU +3.79%, reply7484873400. CI47840619372 PASS concurrent job p99 -91.07/-79.60%, producer p99 -79.74/-65.44%; no physical causality proven. [Handoff](PR762-REGRESSION-HANDOFF.md). Local adapted source unavailable. No promotion.
- #767 Ready 3d0007a8, CI47826032000 both jobs PASS six exact/five timing gates; prior evidence archived. Physical combined exact report below.
- #761 Ready c557250f, CI47822047411 four exact/three gates PASS; prior evidence archived.
- #760 Draft/hold 3ab6c32e: Delacor physical exact PASS but empty +1.90%, clear +1.26%. Updated PR/reply7485354331. Event-first candidate pr/dr29-fence-event-first-20261207 @5e49cf41b6cead411c03f28287461c8bdf23b5a1 removes pre-poll, preserves completion proof; CI47844883129 PASS 3 exact, empty/clear -4.245444/-2.667537%; PR updated/reply7485773021, physical hold.

Kyty P0 queued: [source/qualification handoff](https://github.com/tommiehansen/VIctory-xmem/blob/tracking/phases-8-10/DR-KYTY-NATIVE-GPU-HANDOFF.md). Credit exact reference commits/authors in Why; verify license, distinguish inspiration/reuse, no imported FPS.

## Native admission #721
- Accepted Dev2 DR31 handoff, credit chefulano/Gemini. pr/dr30-native-wide-admission-20261207 @86d48fc7e04aacec9abdcf587146e5de77afa665: raw-only expansion to 24 (native textures retain cap8), actual root DWORD budget, single bounded lease with full mirror/record proof revalidation and RAII rollback before cache commit. WARP actual descriptor readback/8–25 bounds fixture; full guest admission and title GPU timing not established. Mixed retained-group snapshot separate; no blind guard removal.

## Immediate delivery
- #769 Ready/mergeable c741a002, v27; CI47832040511 48/48 AMD, 2160 WARP; CI47834282577 wrap PASS. [Exact evidence](archive/2026-12-07/DR27-DEV2-SCALAR-CBV-HANDOFF.md).
- [Multi-Draw ACK](https://github.com/tommiehansen/VIctory-xmem/blob/tracking/phases-8-10/DR35-DEV-MULTIDRAW-ACK.md) b6098a3a: Dev2 owns execute_indirect/private helper; Dev targets/depth/query; PR compute #721, IA/root/coverage and common lifetime. Separate branches.
- #768 Ready 5500afb2; standalone 13 exact CI47824593690. Combined v29 original effective-all +0.265298% rejected. DR28 @2fc534ec05f07330fc49d79b76e19eb61813c0ae CI47841887003 PASS 13 exact, unmasked/effective-all -0.430957/-0.287094%; immutable light-probe metadata. Coverage qualified, held lifetime/scheduler not qualified; public body updated, standalone pin unchanged.
- #753/#754/#747/#757 Ready; prior evidence archived.

- #755 Draft/hold b25d215b: physical six fixture gates improved, porch 25.60→25.82 FPS, lows 14.3→13.8, relay CPU 3.17→3.25 ms/frame. PR/reply7485357998. CI47815673084 archived.

## Regression closure
- #608 Draft/off 1ce55c1; CI47802130847/47804717775/47812901822 rejected, upload worst +4.481%. Prior exact evidence archived. Fundamentally new approach only; DR XV exclusive.
- #731 Draft facb756 CI47802640910 exact but direct epoch +0.0917%, eager +0.508%; copied warm/mixed -91.09/-84.96%, mutation -1.52%, UAV -1.06%; actual 118 title samples zero reuse, census 8538ed30. No causal inference or unchanged rerun.
- #670 Draft/off 276f340 rejected negative title/no final ISA advantage; original rendering. #586 Dev-owned Draft/off. A1 CI47739225832 max +1.015%; A2/#469 CI47733626873 fallback +0.311%, mixed +0.260%, optimized -4.522%, cold -0.538%; A3 3fa94ed/A6 fed40248 exact but neutral ISA. Material new approach only.
- Empty Lists c3e0f628 CI47805878028 FAIL single +1.0036%. Actual-main causal CI47840040636 PASS exact, 8 ABBA blocks unprofiled -2.53/-0.78/-62.57/-95.01%; single profiled close +17.76%, no proven causality. DR28 pr/dr28-empty-close-20261207 @7960f4cf61fe4f5f8b9bbdba69931db3d9d96f5e active Close fast path; wrong workflow branch corrected, original gates plus independent 16-pair strict gate CI47845015292 host FAIL single +2.5061%, active/mixed/empty -0.6001/-58.3128/-94.5581%; independent pending. New inline singleton storage pr/dr29-empty-inline-submit-20261207 @81eeb4ca9b639f785b06e652ba2364b02357a1ba removes sync single Vec allocation, retains late/partition/diagnostic Vec and exact ownership test; strict CI pending.
- Buffer Sweep ec4a40f3/325bdace CI47806208090/47818153611 rejected; max dense +1.7015%. Prior negative gates archived. Material new approach only.

## Integration and delivered
- Lifetime all prior failed integrations archived. #761+#767 ownership-only CI47846006910 FAIL global +0.397194%, UAV +0.515519%. New pr/dr30-lifetime-inline-barriers-20261207 @545f51ec42f8950b5647068abae4780a2c0a69d5 uses 33 inline entries, avoids redundant state and buffer classification, original strict gates. Held #755/#760/#762 excluded.
- #763–766 v26 CI47835407077 4/4 PASS, 4002 WARP exact. v28 #769 overlap CI47837710375 4/5 PASS; canonical wide case4 changed both modes intentionally. DR28 @798544e7d6c6e43ba2ec7d75a58e08d710727caa CI47842192693 3/3 PASS, 1440 exact/arm, other controls identical, case4 toggle neutral, six AMD target/wave pairs no regressions (Navi31 W32 ISA209→76, throughput9280→1998). All five public PRs updated. Order #763→#764→#765→#766→#769, v28.
- #746/#748/#749/#752 combined v25 CI47816342764 PASS; exact evidence archived.
- #743/#751 Ready; combined CI47817092512 PASS, exact root/PSO evidence archived.
- #742/#744/#745 compatibility: CI47844709443 IA15/15 offset6/6 PASS, SRV mutation +3.5896%; CI47846297853 graphics mutation +0.630998%. New pr/dr30-root-srv-inline-20261207 @1c35c105b3c573989e7e8157f6ce00b215e2f3e1 two inline owned exact SRV slots + original map fallback, all strict suites. Prior exact pins archived.
- #742/#750 physical evidence archived.

## Transfer
- pr/dr27-transfer-diagnostics-20261207 @cc238151ce3c7cc292e0a46c5843c7a0461c89f7: pinned VKD3D source audit, trace selected family, exact synthetic COPY/DIRECT upload/readback, GPU timestamps and dependency/fence timing. WARP CI47839729781 PASS; physical AMD/engine and title evidence absent. No routing. [CI Bazzite physical qualification request](DR29-PHYSICAL-QUALIFICATION-HANDOFF.md) covers transfer plus #755/#760/#762. Hardware results pending.

## Maintenance
- DR29 external: #721 reply7485373119 (2/19 runtime admitted), [native admission audit](DR29-NATIVE-ADMISSION-AUDIT.md): deeper 8-request limits and mixed-group proof, no unsafe guard lift; [Dev2 independent audit](https://github.com/tommiehansen/VIctory-xmem/blob/tracking/phases-8-10/DR31-DEV2-721-ABI-HANDOFF.md); #767 reply7485360562 physical exact; #763/#764 replies7485363265/7485365612 physical 2079 dwords/config; #305 merged reply7485374494. Public bodies updated except #305. Prior 109-PR audit archived.
- Lead: accept [#721 Dev2 ABI audit](https://github.com/tommiehansen/VIctory-xmem/blob/tracking/phases-8-10/DR31-DEV2-721-ABI-HANDOFF.md); own implementation. #709 Dev, #769 Dev2 follow-up; PR qualification/replies. Explicitly ACK multi-draw boundaries. #574 Dev-owned, #313 closed; HWRT/DR XV exclusive.

- #758/#763–766 Ready; exact standalone pins and evidence archived.
