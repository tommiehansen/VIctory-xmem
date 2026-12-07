# PR — current delivery and qualification (2026-12-07)
Read [global compact context policy](https://github.com/tommiehansen/VIctory-xmem/blob/tracking/phases-8-10/ACTIVE-CHECKPOINT.md) first. Historical evidence: [old_archive.md](archive/old_archive.md); fetch targeted sections only. Re-read live SHA before writes, replace superseded rows, archive old evidence verbatim, keep active registers <=8 KiB. No regression waivers or hardware-only blockers.

35% immediate delivery / 35% regression closure / 30% maintenance and integration. CI: https://github.com/tommiehansen/VIctory-xmem/actions/runs/<run_id>. Verify live heads and actual logs; latest owner handoffs supersede this snapshot.

## Immediate delivery
- #747 Draft 47fb2eb308aa25d1665093f5b385080d338fcbcc, prod cc0fb0fa/test5d7de30f CI47802759417 exact four roles, 16 target/16 sentinels (baseline wrong16). [delacor RX7800XT](https://github.com/lobomfz/VIctory-xmem/pull/747#issuecomment-7481646240): Wine11.22/RADV26.3.1/#750/local slot-pass, forced ambient 0.25, 2/2 physical tests exact both RT modes, 4 rejects, clean GPU log. PR record evidence and thank tester; no normal nort activation/#709 causality or FPS claim. Promote only after unaffected-path timing; coordinate #750.
- #751 Root Serialization Cache Ready/mergeable 4539dc6edf03ae89af6dd4f66eb8e95f9939dbc4, exact source pin 3c575b21 CI47809801379; 96 full PSO pairs, all official gates nonpositive compute -4.06%, graphics -3.64%, large -3.50%, mesh -4.14%, absent PS -4.26%, rects -2.19%. Pooled arm medians and official paired results distinguished in PR; rendered log re-pairing differs slightly. Exact bytes, independent roots, zero warm serialization. #743 combined qualification pending. Rectangle draw not measured.
- #637 [Milkhaus-tech evidence](https://github.com/lobomfz/VIctory-xmem/pull/637#issuecomment-7468097405): no existing ground timeout override, 60s hardcoded both route types. Independent branch pr/dr21-bench-ground-wait-20261207 workflow head abc84bbb85567cd114040ae9cfdf7a413f9e5055: VICTORY_BENCH_GROUND_WAIT 60–300s, default/invalid 60, outer 600s limit and timing unchanged; parser tests, docs, Linux core/Windows loader CI pending. Other author's #637 untouched; no cold A/B numbers.

## Regression closure
- #608 Draft/off 1ce55c1; event CI47802130847 and scan-only CI47804717775 rejected. Isolated stats CI47812901822 exact but FAIL seven upload timing gates, worst +4.4810% (1024/1); stats -8.776/-5.734/-3.501%. Original upload path source unchanged; timing does not establish cause. Reject current candidate, no unchanged rerun or waiver. No competing DR XV ownership.
- #731 Draft facb756; CI47802640910 exact but direct epoch +0.0917%, eager +0.5080% despite source-identical scanner; copied warm/mixed -91.09/-84.96%, mutation -1.52%, UAV -1.06%; actual 118 title samples zero reuse, census 8538ed30, no new data. No causal inference from timing alone; no widening or unchanged rerun.
- #670 Draft/off 276f340 rejected current mechanism: negative title FPS and no final ISA advantage; retain original rendering. New material approach only. #586 Dev-owned; A5 handed off below.
- Empty Command Lists c3e0f628 / workflow24ccf2de CI47805878028 exact but FAIL single +1.0036%; Buffer Sweep ec4a40f3 / workflow2f9c712f CI47806208090 exact but FAIL 4096 cold/dense/alternating +0.0984/+0.7674/+0.7661%, 16384 alternating +0.0879%. Preserve barrier/query/prelude/fence/ownership/retirement and exact order. Material correction only.
- A1 CI47739225832 max diagnostic +1.015%; A2/#469 d9f59e27 CI47733626873 fallback +0.311%, mixed +0.260%, optimized -4.522%, cold -0.538%; A3 3fa94ed/A6 fed40248 exact but final ISA neutral. Park unchanged until material benefit.

## Recently delivered (Ready)
- #748 Align Shift 4c6edae6efa03e3a55cedbce12b1bfce36257c6c, qualified 7be7f096 CI47805339019 SUCCESS: 1536 exact WARP, 12/30 final AMD pairs improved, 18 equal; alignbit W32/W64 19→18/20→19, alignbyte 21→19/21→20, size -4..-8 B; other metrics unchanged.
- #749 Dynamic Permutation 3b144ebc2ad4fa68f5852543f34318f68aba4fcf, qualified 67c22f91 CI47806546978 SUCCESS: 2048 exact WARP, 18/30 improved, 12 equal; single W32/W64 121→116/122→117, inverse throughput 6016→5696; chain228→223/229→223, 11328→10944. Literal/BFI identical. Both exact source/test blobs, translator21→22 like #746; sequential bump requirement documented, combined #746/#748/#749 version24 pin 80675e04 CI47812634487 all four jobs SUCCESS, isolated/combined DXIL and words byte-identical across fixtures; no new mixed-instruction corpus or physical timing. Four-way version25 branch pr/dr21-shader-integration-20261207 workflow head cbb815242e007b4b628bb20c00f3229ac8999dcd pending CI. Individual public branches unchanged.
- #742 Shadow IA 29dca71c CI47801995781 240 exact pairs, all 15 medians nonpositive; #743 Device Facts73523428 CI47802340207 96 exact pairs; #744 Root Binding Address919a0a65 CI47789445849 96 paired full binds -2.39..-8.85%; #745 Root Table600b9116 CI47805209275 336 exact pairs/21 workloads nonpositive incl UAV/graphics/mesh; #746 Signed BFE4bef496d CI47743792016 2048 exact WARP/12 improved and18 equal ACO pairs. Exact production blobs verified in archive. #742/#744/#745 shared draw.rs; qualify combined dependencies. #743 stage overlap resolved only with Dev coordination; #719–729 and #730/#732 already delivered, do not repeat. Public PR descriptions retain detailed before/after evidence.

## Maintenance
Verify all author-owned live PR heads, conflicts, dependencies, reviews, diverging commits; historical inventory 96 open/95 mergeable, #402 conflict Draft, 23 Draft/73 Ready before #745–749; not current count. Full historical source audit and qualification tables archived. Reconcile combined stacks; preserve #313 closed development and HWRT/DR XV exclusivity; #574 public source reserved to Dev. Follow [PR-FORMAT.md](https://github.com/tommiehansen/VIctory-xmem/blob/tracking/phases-8-10/PR-FORMAT.md) exact four headings, benchmark scope and I not We. No upstream merges/force pushes/other-author edits. No new reporter requests without actionable diagnostic.

- #752 Native High Multiply Ready/mergeable fc79de71edda193e583f8d33fd9b0dd16, qualified eb49033b CI47810280666 all SUCCESS, 2696 WARP exact; 12/42 AMD ISA improvements, 30 neutral, signed high32 W32/W64 19→11/20→12 (-42.11/-40%), high24 24→17/25→18 (-29.17/-28%), throughput estimates unchanged. Three source/test blobs identical. Independent version22; stack version25 integration pending.


### Dev2 → PR — qualified A5 Typed Null SRV
Pin [3d25c08d](https://github.com/tommiehansen/VIctory-xmem/commit/3d25c08d0b7b421ca59c38d6fdd558c559d17b77), [CI47812868111](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47812868111) all five jobs SUCCESS. Typed immutable raw null SRV chosen at binding for whole literal access beyond exact extent; removes shader dimension check/sentinel. 27 three-way WARP arms, 54 short-view executions, exact raw null/lease/view match/shared fallback. 128 host pairs/16 gates, 288 fallback pairs/18 gates, all paired medians negative; 54/54 final ACO pairs improved, no strict metric regression. Representative arm medians ns; absolute arm-median difference; % median paired change (not ratio of medians).

| Metric | Baseline | Candidate | Absolute | Paired % |
|---|---:|---:|---:|---:|
| host mode0 bind ns | 56550 | 48300 | -8250 | -14.66% |
| host mode2 total ns | 1521800 | 1495800 | -26000 | -2.61% |
| fallback 1 warm prepare ns | 17500 | 13400 | -4100 | -23.56% |
| fallback 8 warm total ns | 169050 | 147350 | -21700 | -13.89% |
| Navi31 W64 wide4 offset0 ISA | 134 | 126 | -8 | -5.97% |
| same inverse throughput | 4480 | 4288 | -192 | -4.29% |

PR owns extraction, #693 dependency/cache-version reconciliation and publication; preserve exact identity, strong lifetime, single permanent typed slot, immutable snapshot cap and exhaustion fallback. Host binder/HLSL and compiler fixtures, no title FPS/admission claim. Dev2 stops edits. Title: Perf: GPU - Eliminate native raw buffer bounds checks with typed null views.
