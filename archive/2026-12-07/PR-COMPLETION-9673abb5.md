# PR — DR XXX current delivery and qualification (2026-12-07)
Read [global compact context policy](https://github.com/tommiehansen/VIctory-xmem/blob/tracking/phases-8-10/ACTIVE-CHECKPOINT.md) first. Historical evidence: [old_archive.md](archive/old_archive.md). Re-read live SHA before writes, replace superseded rows, archive old evidence verbatim, active registers <=8 KiB. 30% native admission / 35% regression / 25% integration / 10% transfer. CI: https://github.com/tommiehansen/VIctory-xmem/actions/runs/<run_id>. User policy: exact production-path CI + relevant benchmarks suffice for Ready. Physical AMD/title capture optional; investigate reported regressions with available evidence, never require unavailable hardware alone.

#760–769 published; #755/#760/#762/#769 Draft/hold. No upstream merges.
- #762 Draft/hold 960b3559: physical 1% lows -17.52%, Submit CPU +3.79%, reply7484873400. CI47840619372 PASS concurrent job p99 -91.07/-79.60%, producer p99 -79.74/-65.44%; no physical causality proven. [Handoff](PR762-REGRESSION-HANDOFF.md). Local adapted source unavailable. No promotion.
- #767 Ready 3d0007a8, CI47826032000 both jobs PASS six exact/five timing gates; prior evidence archived. Physical combined exact report below.
- #761 Ready c557250f, CI47822047411 four exact/three gates PASS; prior evidence archived.
- #760 Draft/hold 3ab6c32e: Delacor physical exact PASS but empty +1.90%, clear +1.26%. Updated PR/reply7485354331. Event-first candidate pr/dr29-fence-event-first-20261207 @5e49cf41b6cead411c03f28287461c8bdf23b5a1 removes pre-poll, preserves completion proof; CI47844883129 PASS 3 exact, empty/clear -4.245444/-2.667537%; PR updated/reply7485773021, physical hold.

Kyty P0 queued: [source/qualification handoff](https://github.com/tommiehansen/VIctory-xmem/blob/tracking/phases-8-10/DR-KYTY-NATIVE-GPU-HANDOFF.md). Credit exact reference commits/authors in Why; verify license, distinguish inspiration/reuse, no imported FPS.

## Native admission #721
- #721 wide pr/dr30-native-wide-admission-20261207 @388ffb4fdfa8e903529cffd6d64afde28eb4a5d8: cap24 raw-only, actual root budget, single lease/rollback, exact mirror revalidation. CI47848899068 7 GPU readback arms 8/9/16/19/20/22/24 PASS, 25 reject, budget PASS; old proof failed absent VICTORY_RECORD_RANGES. Restored original env CI47851101855 running. Mixed separate pr/dr30-native-mixed-snapshot-20261207 @8e40342e45b2588968294dad98862515eb718eea CI47851114800 running: opt-in single static read-only cold group, full generic plan and same captured snapshot; rejects UAV/dynamic/warm/direct-mutable. Transaction commits lease after snapshot. Credit chefulano/Gemini. Actual guest admission and physical GPU timing pending.

## Immediate delivery
- #769 Draft/hold c741a002, v27; physical lows -3.05%, Submit +3.92% (one pair, no causality). PR/reply7486364575. Preserve CI47832040511 48/48 AMD, 2160 WARP; CI47834282577 wrap PASS and v28 integration. [Exact evidence](archive/2026-12-07/DR27-DEV2-SCALAR-CBV-HANDOFF.md). Dev2 follow-up.
- [Multi-Draw ACK](https://github.com/tommiehansen/VIctory-xmem/blob/tracking/phases-8-10/DR35-DEV-MULTIDRAW-ACK.md) b6098a3a: Dev2 owns execute_indirect/private helper; Dev targets/depth/query; PR compute #721, IA/root/coverage and common lifetime. Separate branches.
- #768 Ready 5500afb2; standalone 13 exact CI47824593690. Combined v29 original effective-all +0.265298% rejected. DR28 @2fc534ec05f07330fc49d79b76e19eb61813c0ae CI47841887003 PASS 13 exact, unmasked/effective-all -0.430957/-0.287094%; immutable light-probe metadata. Coverage qualified, held lifetime/scheduler not qualified; public body updated, standalone pin unchanged.
- #753/#754/#747/#757 Ready; prior evidence archived.

- #755 Draft/hold b25d215b: physical six fixture gates improved, porch 25.60→25.82 FPS, lows 14.3→13.8, relay CPU 3.17→3.25 ms/frame. PR/reply7485357998. CI47815673084 archived.

## Regression closure
- #608 Draft/off 1ce55c1; CI47802130847/47804717775/47812901822 rejected, upload worst +4.481%. Prior exact evidence archived. Fundamentally new approach only; DR XV exclusive.
- #731 Draft facb756 CI47802640910 exact but direct epoch +0.0917%, eager +0.508%; copied warm/mixed -91.09/-84.96%, mutation -1.52%, UAV -1.06%; actual 118 title samples zero reuse, census 8538ed30. No causal inference or unchanged rerun.
- #670 Draft/off 276f340 rejected negative title/no final ISA advantage; original rendering. #586 Dev-owned Draft/off. A1 CI47739225832 max +1.015%; A2/#469 CI47733626873 fallback +0.311%, mixed +0.260%, optimized -4.522%, cold -0.538%; A3 3fa94ed/A6 fed40248 exact but neutral ISA. Material new approach only.
- Empty Lists prior negative/exact evidence archived. CI47846899783 inline singleton FAIL host active +2.3218%, independent single +0.348189%; mixed/empty up to -95.1694%. New pr/dr30-empty-inline-batch-20261207 @04ef506377a39f1577188043e6e19421b95dd11d inline 64 entries for <=32 sync bodies/preludes, exact spill test; CI47851221718 running.
- Buffer Sweep ec4a40f3/325bdace CI47806208090/47818153611 rejected; max dense +1.7015%. Prior negative gates archived. Material new approach only.

## Integration and delivered
- Lifetime #761+#767 prior failed integrations archived. DR30 pr/dr30-lifetime-inline-barriers-20261207 @545f51ec42f8950b5647068abae4780a2c0a69d5 CI47849216468 exact PASS global/UAV/alias -0.393781/-1.198649/-1.388844%; paired fence FAIL relay +0.527134% (other four pass). Hold combination; #755/#760/#762 excluded.
- #763–766 v26 CI47835407077 4/4 PASS, 4002 WARP exact. v28 #769 overlap CI47837710375 4/5 PASS; canonical wide case4 changed both modes intentionally. DR28 @798544e7d6c6e43ba2ec7d75a58e08d710727caa CI47842192693 3/3 PASS, 1440 exact/arm, other controls identical, case4 toggle neutral, six AMD target/wave pairs no regressions (Navi31 W32 ISA209→76, throughput9280→1998). All five public PRs updated. Order #763→#764→#765→#766→#769, v28.
- #746/#748/#749/#752 combined v25 CI47816342764 PASS; exact evidence archived.
- #743/#751 Ready; combined CI47817092512 PASS, exact root/PSO evidence archived.
- #742/#744/#745 combined pr/dr30-root-srv-inline-20261207 @1c35c105b3c573989e7e8157f6ce00b215e2f3e1 CI47849484580 3/3 PASS, 42/42 gates (15 IA,6 offset,21 publication), graphics mutation -4.9660%, compute SRV mutation -17.6160%, IA warm -70.3190%. Exact readbacks and retained slots. Public bodies updated; order #742→#744→#745, reconcile against qualified combined pin; standalone heads unchanged.
- #742/#750 physical evidence archived.

## Transfer
- pr/dr27-transfer-diagnostics-20261207 @cc238151ce3c7cc292e0a46c5843c7a0461c89f7: pinned VKD3D source audit, trace selected family, exact synthetic COPY/DIRECT upload/readback, GPU timestamps and dependency/fence timing. WARP CI47839729781 PASS; physical AMD/engine and title evidence absent. No routing. [CI Bazzite physical qualification request](DR29-PHYSICAL-QUALIFICATION-HANDOFF.md) covers transfer plus #755/#760/#762. Hardware results pending; extended handoff for #721 and #769.

## Maintenance
- DR29 external: #721 reply7485373119 (2/19 runtime admitted), [native admission audit](DR29-NATIVE-ADMISSION-AUDIT.md): deeper 8-request limits and mixed-group proof, no unsafe guard lift; [Dev2 independent audit](https://github.com/tommiehansen/VIctory-xmem/blob/tracking/phases-8-10/DR31-DEV2-721-ABI-HANDOFF.md); #767 reply7485360562 physical exact; #763/#764 replies7485363265/7485365612 physical 2079 dwords/config; #305 merged reply7485374494. Public bodies updated except #305. Prior 109-PR audit archived.
- Lead: accept [#721 Dev2 ABI audit](https://github.com/tommiehansen/VIctory-xmem/blob/tracking/phases-8-10/DR31-DEV2-721-ABI-HANDOFF.md); own implementation. #709 Dev, #769 Dev2 follow-up; PR qualification/replies. Multi-Draw ACK complete. #709 synthetic temporal oracle CI47848608225 PASS; reply7486370841, no visual closure. #574 Dev-owned, #313 closed; HWRT/DR XV exclusive.

- #758/#763–766 Ready; exact standalone pins and evidence archived.
