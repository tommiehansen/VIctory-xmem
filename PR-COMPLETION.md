# PR — DR XXI current delivery and qualification (2026-12-07)
Read [global compact context policy](https://github.com/tommiehansen/VIctory-xmem/blob/tracking/phases-8-10/ACTIVE-CHECKPOINT.md) first. Historical evidence: [old_archive.md](archive/old_archive.md). Re-read live SHA before writes, replace superseded rows, archive old evidence verbatim, active registers <=8 KiB. 25% delivery / 35% regression / 40% integration and maintenance. CI: https://github.com/tommiehansen/VIctory-xmem/actions/runs/<run_id>. No waivers or hardware-only blockers.

Lead acknowledged: #760–765 published, #760–764 mergeable. Sample Mask published. Integrate #755, transfer diagnostics only.
- #762 Lane Direct Head Ready/mergeable 960b3559, pin 5a1ee110 CI47823562336, 8 exact, five gates -2.563..-47.9232%. Full pins archived.
- #767 Queued Fence Ready 3d0007a80bf0f721d24cb3d8c9f38b2ca2b87e6d, exact six blobs pin 158314f6d714bf236754f72ec238a7e78018756c CI47826032000 both jobs SUCCESS, six exact, five gates -48.8436/-16.7354/-4.4629/-47.3371/-23.9187%. Coordinate #755/#760/#762. Real owned fences in fixtures.
- #761 Barrier Lifetime Ready/mergeable c557250f, pin 7523e86a CI47822047411, 4 exact, global/UAV/alias -0.7148/-1.3618/-0.7182%. Full pins archived.
- #760 Sync Fence Ready/mergeable 3ab6c32e, pin 5a67f690 CI47820916103, 3 exact, empty/clear -0.0365/-4.6368%, baseline premature retirement CI47811284298. Full pins archived.

Kyty P0 queued: [source/qualification handoff](https://github.com/tommiehansen/VIctory-xmem/blob/tracking/phases-8-10/DR-KYTY-NATIVE-GPU-HANDOFF.md). Credit exact reference commits/authors in Why; verify license, distinguish inspiration/reuse, no imported FPS.

## Immediate delivery
- #768 Sample Mask Ready 5500afb2696a4eea6ed443c17551728f28d04f69, 12 exact production blobs pin cd4475d57acc193bcceba479be2b7a1c7b8388b5 CI47824593690 SUCCESS 13 exact, unmasked/effective-all -1.161911/-0.708693%, 16 pairs each. Preserve fallback and coverage budget; draw/shader dependency reconciliation pending.
- #753 Ready/mergeable 77c1ceb4, CI47812868111, #693 dependency, all 34 host/fallback gates and 54 ACO pairs improved, exact WARP; prior archive for full evidence.
- #754 Ready/mergeable eb6975f1 CI47811977559, 80 pairs, five gates -14.31..-99.53%; exact disk bytes, +32B/Shader; recorder only.
- #747 Ready/mergeable d0f809eb CI47820134511, seven gates pass (classifier -94.19..-98.43%, ordinary recording -0.251%), exact readback. delacor earlier port RX7800XT exact 16 targets/16 sentinels, 4 rejects, #750 driver fix, reply7482169674. #709 causality unproven.
- #757 Ready/mergeable 85d04af3 CI47817880858, timeout override 60–300s default60 outer600 unchanged, #637 reply7481989750, no cold route completion claimed.

- #755 Ready/mergeable b25d215b CI47815673084, exact 96 pairs six gates -6.99..-97.84%; coordinate lifetime/fence changes; CPU prep only.

## Regression closure
- #608 Draft/off 1ce55c1; event CI47802130847, scan-only CI47804717775, stats-only CI47812901822 rejected, latest seven positive upload gates worst +4.481%, stats -8.776/-5.734/-3.501%. Source-identical upload path; cause not proven. Fundamentally new approach only; no competing DR XV ownership.
- #731 Draft facb756 CI47802640910 exact but direct epoch +0.0917%, eager +0.508%; copied warm/mixed -91.09/-84.96%, mutation -1.52%, UAV -1.06%; actual 118 title samples zero reuse, census 8538ed30. No causal inference or unchanged rerun.
- #670 Draft/off 276f340 rejected negative title/no final ISA advantage; original rendering. #586 Dev-owned Draft/off. A1 CI47739225832 max +1.015%; A2/#469 CI47733626873 fallback +0.311%, mixed +0.260%, optimized -4.522%, cold -0.538%; A3 3fa94ed/A6 fed40248 exact but neutral ISA. Material new approach only.
- Empty Command Lists c3e0f628 / workflow24ccf2de CI47805878028 exact FAIL single +1.0036%. No new implementation yet. Preserve barriers/query/prelude/fence/ownership/retirement/order.
- Buffer Sweep ec4a40f3 CI47806208090 exact FAIL four gates +0.0984/+0.7674/+0.7661/+0.0879%. Direct pair source 325bdace workflow9ca5df18 CI47818153611 FAIL dense4096 +1.7015%, alternating4096 +0.3742%, alternating_four4096 +1.0444%, alternating_four16384 +0.5255%. Gains idle/sparse/overlap not sufficient; reject, no unchanged rerun.

## Integration and delivered
- #746 Signed BFE4bef496d CI47743792016; #748 Align Shift4c6edae6 CI47805339019; #749 Dynamic Permutation3b144ebc CI47806546978; #752 Native High Multiply fc79de71edda193e583f8d33fd9cbedfd9b0dd16 CI47810280666 (2696 exact, 12/42 ISA improved, high32 -42.11% max, throughput unchanged). All individually Ready; exact source/test blobs. Combined v24 CI47812634487 SUCCESS. v25 CI47814944666 checkout failed due truncated isolated SHA, workflow-only fix 675ee13c4fd98749821849d065198affbdb533ad CI47816342764 SUCCESS. Isolated/combined WARP and exported DXIL/words identical across all four fixture suites. No new mixed-instruction corpus or physical timing; individual branches unchanged, sequential version increment needed; A5 next distinct version when integrated.
- #743 Device Facts73523428 CI47802340207 and #751 Root Serialization4539dc6e CI47809801379 Ready. Combined 0f40b857b146b64f250fe2287242667eca820e31 CI47817092512 both jobs SUCCESS, original strict PSO suites tested with other change active. Exact bytes/independent roots/zero warm serializations. No whole-stack FPS or all-vs-main performance claim. Public heads unchanged.
- #742 Shadow IA29dca71c CI47801995781, #744 Root Binding919a0a65 CI47789445849, #745 Root Table600b9116 CI47805209275 Ready; shared draw.rs combined qualification outstanding. #719–729/#730/#732 already delivered.
- #742 body updated with [delacor RX7800XT](https://github.com/lobomfz/VIctory-xmem/pull/742#issuecomment-7480904789), 240 exact pairs with corrected DLL #750. Warm/mixed/slot31 prep pooled 33→27.35/33.75→28.05/42.95→39.20us; paired deltas -5.30/-6.05/-4.00us. Warm binds64→1. One porch A/B FPS24.96→24.69, 1% low11.8→13.5, Submit9.36→9.05ms; clocks/draw counts differ, no sustained FPS benefit or causal regression established. #750 independent driver full-32-slot shift fix, no duplicate/other-author edit. Thanked tester.

## Maintenance
- Discussion audit all 109 open author PRs 2026-12-07: latest external comments checked against subsequent author replies. All Lead-flagged reports answered. #747 reply7482169674; #452 crosspost7454625490 answered7482808910 linking #658 owner reply7468359118. #756 HWRT owner reconciled/mergeable. #402 parked conflict (prior +1.44/+0.85%, #545 slice merged). Full dependency/source/draft qualification incomplete.
- Prior external reports #731/#653/#574/#586/#565/#599/#582/#742 answered; missing evidence in #574/#582/#742 bodies added. No extra tester requests. #574 Dev source, #313 closed development, HWRT/DR XV exclusive, other authors untouched. PR-FORMAT.md; I not We. No upstream merges/force pushes/unsupported FPS.

- #758 Native Carry Chain Ready/mergeable 0a5fc28f; qualified a440e696 CI47815973792, 2296 WARP exact, 12/42 ISA improved, no regressions. [Exact prior evidence](archive/2026-12-07/PR-COMPLETION-before-DR23-DEV2-handoffs.md).

- #763 Vector CBV Ready/mergeable b6f0c2cb, qualified 5a598b6b CI47819312979 all SUCCESS, 900 WARP exact, 30/42 ISA and 18/42 throughput improved, max -66.25%/-38.77%. Dependency foundation for #764. Exact full pins in prior archive.

- #764 Cross-row CBV Ready/mergeable 40090dde, qualified 0d6b8a6e CI47824472542, exact lowering/test, version23 after #763 (qualified22). 1386 exact WARP, 14/60 ISA improved (-4.44% max), throughput unchanged. [Evidence](archive/2026-12-07/DR23-DEV2-CBV-SRV-HANDOFF.md).
- #765 Raw SRV Ready 5741e5ff, exact three blobs pin 4749aa53 CI47823918599, 1176 exact WARP, 24/42 ISA improved, max -12.5%, throughput unchanged; version22. Exact pins in prior archive.
- #766 Canonical CBV Ready 37da98303495fbb9ae4cdc17c10d36c565654215, exact four blobs pin e7d0603f574ddfe0bcdef65b4d63813d3b1d1dda CI47825260275 all SUCCESS, 1440 WARP exact, 24/42 ISA/latency/throughput improved, 18 equal, zero regressions. Reconcile #763–765. [Evidence](archive/2026-12-07/DR23-DEV2-CANONICAL-CBV-HANDOFF.md).
