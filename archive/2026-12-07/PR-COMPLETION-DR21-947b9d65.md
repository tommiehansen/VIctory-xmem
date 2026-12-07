# PR — current delivery and qualification (2026-12-07)
Read [global compact context policy](https://github.com/tommiehansen/VIctory-xmem/blob/tracking/phases-8-10/ACTIVE-CHECKPOINT.md) first. Historical evidence: [old_archive.md](archive/old_archive.md); fetch targeted sections only. Re-read live SHA before writes, replace superseded rows, archive old evidence verbatim, keep active registers <=8 KiB. No regression waivers or hardware-only blockers.

35% immediate delivery / 35% regression closure / 30% maintenance and integration. CI: https://github.com/tommiehansen/VIctory-xmem/actions/runs/<run_id>. Verify live heads and actual logs; latest owner handoffs supersede this snapshot.

## Immediate delivery
- #747 Draft 47fb2eb308aa25d1665093f5b385080d338fcbcc, production cc0fb0fa / test5d7de30f CI47802759417 exact actual after-dispatch, four roles, correct16 texels/16 sentinels, baseline wrong16; pending unaffected-path host timing. Promote when qualified; #709 visual causality unproven. Link #709/#747 where relevant, not automatic closes.
- Root Serialization Cache qualified Dev pin 3c575b21b315bb4ce60fbfaf14cba9866cde02db CI47809801379, handoff 9d23a4bf: 96 full-PSO pairs, compute -4.0556%, graphics -3.6365%, large -3.5030%, mesh -4.1409%, absent PS -4.2609%, rectangles -2.1894%; exact bytes, independent root creation calls, zero warm serializations. Publish after source identity review, coordinate #743. Rectangle draw not covered. Native High Multiply handoff below; publish separately. Packed SAD and SAD Absolute rejected.
- #637 cold-cache benchmark reliability (DR): [Milkhaus-tech evidence](https://github.com/lobomfz/VIctory-xmem/pull/637#issuecomment-7468097405) both arms stop at 60s before route; check existing timeout override or add bounded configurable readiness timeout, default and A/B semantics unchanged; coordinate author, no FPS inference.

## Regression closure
- #608 Draft/off 1ce55c1; event CI47802130847 four positive medians worst +3.22%; scan-only CI47804717775 +0.4185/+0.8744% (1024 workloads), stats -21.47/-31.05/-24.06%. Both rejected. Stats-only branch prc/dr20-shadow-stats-only-20261207, workflow pin 411ec531c508cc9ff0e8bf03b7f02d3878bb5e20 CI47812901822 running at inspection; original upload preserved, temporary stats allocation removed. Qualify actual timing and exactness; no competing DR XV ownership.
- #731 Draft facb756; CI47802640910 exact but direct epoch +0.0917%, eager +0.5080% despite source-identical scanner; copied warm/mixed -91.09/-84.96%, mutation -1.52%, UAV -1.06%; actual 118 title samples zero reuse, census 8538ed30, no new data. No causal inference from timing alone; no widening or unchanged rerun.
- #670 Draft/off 276f340 rejected current mechanism: negative title FPS and no final ISA advantage; retain original rendering. New material approach only. #586 and A5 Dev/Dev2 owned; no source changes before handoff.
- Empty Command Lists c3e0f628 / workflow24ccf2de CI47805878028 exact but FAIL single +1.0036%; Buffer Sweep ec4a40f3 / workflow2f9c712f CI47806208090 exact but FAIL 4096 cold/dense/alternating +0.0984/+0.7674/+0.7661%, 16384 alternating +0.0879%. Preserve barrier/query/prelude/fence/ownership/retirement and exact order. Material correction only.
- A1 CI47739225832 max diagnostic +1.015%; A2/#469 d9f59e27 CI47733626873 fallback +0.311%, mixed +0.260%, optimized -4.522%, cold -0.538%; A3 3fa94ed/A6 fed40248 exact but final ISA neutral. Park unchanged until material benefit.

## Recently delivered (Ready)
- #748 Align Shift 4c6edae6efa03e3a55cedbce12b1bfce36257c6c, qualified 7be7f096 CI47805339019 SUCCESS: 1536 exact WARP, 12/30 final AMD pairs improved, 18 equal; alignbit W32/W64 19→18/20→19, alignbyte 21→19/21→20, size -4..-8 B; other metrics unchanged.
- #749 Dynamic Permutation 3b144ebc2ad4fa68f5852543f34318f68aba4fcf, qualified 67c22f91 CI47806546978 SUCCESS: 2048 exact WARP, 18/30 improved, 12 equal; single W32/W64 121→116/122→117, inverse throughput 6016→5696; chain228→223/229→223, 11328→10944. Literal/BFI identical. Both exact source/test blobs, translator21→22 like #746; sequential bump requirement documented, combined #746/#748/#749 version24 branch reported created; find actual CI, verify sequential cache identity/invalidation and exact combined WARP/ACO. Include Native High Multiply in subsequent integrated stack with distinct cache version.
- #742 Shadow IA 29dca71c CI47801995781 240 exact pairs, all 15 medians nonpositive; #743 Device Facts73523428 CI47802340207 96 exact pairs; #744 Root Binding Address919a0a65 CI47789445849 96 paired full binds -2.39..-8.85%; #745 Root Table600b9116 CI47805209275 336 exact pairs/21 workloads nonpositive incl UAV/graphics/mesh; #746 Signed BFE4bef496d CI47743792016 2048 exact WARP/12 improved and18 equal ACO pairs. Exact production blobs verified in archive. #742/#744/#745 shared draw.rs; qualify combined dependencies. #743 stage overlap resolved only with Dev coordination; #719–729 and #730/#732 already delivered, do not repeat. Public PR descriptions retain detailed before/after evidence.

## Maintenance
Verify all author-owned live PR heads, conflicts, dependencies, reviews, diverging commits; historical inventory 96 open/95 mergeable, #402 conflict Draft, 23 Draft/73 Ready before #745–749; not current count. Full historical source audit and qualification tables archived. Reconcile combined stacks; preserve #313 closed development and HWRT/DR XV exclusivity; #574 public source reserved to Dev. Follow [PR-FORMAT.md](https://github.com/tommiehansen/VIctory-xmem/blob/tracking/phases-8-10/PR-FORMAT.md) exact four headings, benchmark scope and I not We. No upstream merges/force pushes/other-author edits. No new reporter requests without actionable diagnostic.


### Incoming qualified Dev2 → PR handoff — DR XXI (2026-12-07)
Native High Multiply: [CI47810280666](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47810280666) all three jobs SUCCESS; exact pin [eb49033b](https://github.com/tommiehansen/VIctory-xmem/commit/eb49033b53e301addd023a56e32a412e0d10a591), lower.rs blob b6cfc905724d9464ce1c44b66945dd723d04fb2a, lib.rs blob f458aae85781ebb11823473275e7d5bb2cfb851a. Direct core DXIL signed/unsigned full multiply high output removes artificial INT64 lowering; scalar/low/BFI unaffected. 2696 actual exact WARP results, 42 final AMD compiler pairs (Navi31/GFX1200/GFX1201, W32/W64); 12 improved instruction counts, 30 unchanged, no strict metric regression; inverse throughput estimates 1440→1440 all pairs. Signed/unsigned 24/32-bit, dependent unsigned chain, low multiply/BFI byte-identical controls. Same metrics on all three targets:

| Metric | Baseline | Candidate | Absolute | Change |
|---|---:|---:|---:|---:|
| Signed high32 Wave32 instructions | 19 | 11 | -8 | -42.11% |
| Signed high32 Wave64 instructions | 20 | 12 | -8 | -40.00% |
| Signed high24 Wave32 instructions | 24 | 17 | -7 | -29.17% |
| Signed high24 Wave64 instructions | 25 | 18 | -7 | -28.00% |

PR owns extraction, independent publication and translator-version reconciliation with #746/Align Shift/Dynamic Permutation. Suggested title: Perf: Shader - Emit native high multiply results. No physical AMD or title FPS claim, unsigned chain neutral, representative synthetic shader fixtures. Dev2 stops editing qualified pin.
