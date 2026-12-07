# DR XXXVII — Dev2 delivery register (2026-12-07)
Owner allocation 45/35/10/10. Policy: strict exact/regression gates; no FPS inference, no upstream merge. Lead and PR ACK isolated normalized A/B; PR review/publication exclusive. Prior DR36 evidence archived; no pins replaced by failed experiments.

| Candidate | Commit | CI | Gate and delivery status |
|---|---|---|---|
| Multi-draw padded | 3f515d56 | 47864412503 | 1/8 backend, 2/4 State; no delivery |
| Packed | 9f0e4e34 | 47864896719 | Windows/Linux success; 0/8 backend, 1/4 State, record -52.46% |
| CPU metadata | 4e255868 | 47867712825 | 0/8 backend, 2/4 State, record -48.68% |
| Duplicate preflight eliminated | bcc9c184 | 47867803470 | 1/8 backend, 3/4 State, record -58.81% |
| Transactional table | 6ccf28c3 | 47868453828 | 2/8 backend, 2/4 State, record -56.86% |
| O(count) no-op drew eliminated | 671ac416 | 47868906771 | 2/8 backend, 2/4 State, record -54.68% |
| Three-arm phase isolation | a269796967bcf8162e604788090e3b55ca687d0a | 47870193237 | Both jobs complete; 1/8 backend, 3/4 State; no delivery |
| CPU grouped/padded original GPU calls | 765d537aaed18c29af2f9bc885fe2973dc4ed525 | 47873992704 | Both jobs SUCCESS; grouped backend1/8, State2/4; native backend0/8, State1/4; no delivery |
| Replication actual binding | 68584f56 / 7f9636ee | 47865862878/47867927107 | Linux pass; WARP private ir::build E0603; superseded by public spill::build |
| Replication native/fallback | 68584f56 / 7f9636ee | 47865862997/47867926961 | Native63/63 then62/63; generic fallback15/42 then16/42; strict not closed |
| Replication translated guest | fea1519a4859a25a1972e7115e400f52c5ee1b09 | 47870017108/47870017078 | Both WARP/Linux and 3 Lavapipe jobs complete; guest2/3 (512 regression), native Lavapipe63/63, bypass27/27, generic fallback11/42 |
| Replication early bounds/same resource rejection | 205ce9913401964cc1c28753bf2635540eccaa82 | 47870408607/47870408676 | All 5 jobs completed; guest3/3, WARP native cold3/3, warm6/6, WARP original1/3; Lavapipe native63/63, bypass27/27, generic fallback11/42. Production activation and regression blocker remains; no delivery |
| #769 controlled queue backlog | 00a099103782eafa7a26ac9a167ea2a4656fb23d | 47873170374 | WARP success; 49920 additional exact across depths2,8; p99 unresolved; PR pin untouched/Draft |
| Normalized A split reciprocal | 70884a31dbf1f4b0cd95c8770548a84536456738 | 47872728712 | 262138 CPU /137736 WARP exact; AMD 72/78 strict, SNORM2 failed6/6; superseded by width-one guard |
| Normalized A width-one fallback | 65203b38feea463349bd73e8b1c54f43dc02e799 | 47876097774 | Original denominator-one lowering; all13 pairs/gates preserved; CI pending |
| Normalized B SSA corpus census | e0189e0216549bccdc96b3ce8642587e557f9696 | 47875367842 | Read-only example positive/negative fixture test PASS; corpus absent; no production rewrite or speculative activation |

## Multi-draw evidence
Existing exact 1769472 backend +221184 State pixels preserved in completed variants. 47870193237 job146807280060: 2654208 backend +221184 State exact. Native active State total -5.936291/-5.670336/-0.763887%, recording -32.583418/-42.228571/-52.261882%; count3 fallback total +0.577718%, record -4.083333%. Same signature object/PSO, six balanced orders; 192 matched triples.
| kind,count | packed-single minus padded-single clamp/draw us | packed-multi minus packed-single clamp/draw us |
|---|---:|---:|
|0,8|-1.200/-1.050|+1.200/-1.900|
|0,16|-1.700/+5.950|-0.200/+11.950|
|0,24|-4.650/-29.550|-1.000/+6.900|
|0,32|+2.700/+4.450|+2.400/-13.100|
|1,8|+0.650/-13.450|+0.950/+5.900|
|1,16|-0.150/-0.950|+4.600/+3.550|
|1,24|+1.400/+2.450|-13.150/+24.450|
|1,32|-5.400/-17.400|+1.150/-6.250|
Both layout and ExecuteIndirect costs vary; identical packed clamp arms also vary, so no single proven cause. New record-only mode preserves original padded GPU tables, commands and argument addresses while coalescing CPU preflight. 4 arms, all 24 permutations, separate exact State; native opt-in stays 1; record opt-in =record; default unchanged. Not equivalent to native command elimination. Preserve negative gates.

## Replication evidence
Latest WARP job146808018038: 24393312 backend and3610640 translated guest words exact. Guest groups256/257/512 total -19.019559/-17.893182/-10.770316%, GPU -35.2/-36.45/-36.1us. Native cold total -19.682834/-16.649377/-34.054820%; warm6/6. WARP Original total +6.324823%/GPU +1.350us, second GPU +0.500us (total -5.056629%); third pass. Previous fea1519a guest512 +6.259409%/+41.7us, native cold2/3; preserve. Latest Lavapipe three blocks native63/63 and bypass27/27; generic fallback11/42; 250015734 exact words. These are distinct gates; no waiver. WARP translated guest and recorder are fixture evidence, not actual State activation. Same-resource mirror rejection mandatory; um::place_for may use shared giant mirror; physical nonoverlap alone insufficient for D3D12 CopyBufferRegion same-resource alias. No unsafe copy or competing registry. DR XV immutable lease requested DR35 (generation/invalidation/producer fence/ownership); no retained dependency for cold path. Fill/Copy prior accepted179d2418 remains PR-owned.

## #769 evidence
CI47873170374 job146817831367 exact24960 words per depth0/2/8; prior5600 preserved, total80480 distinct test observations (depth0 repeated, don't double count); 384 groups per depth. Controlled GPU-side fence gates 2 or 8 independently submitted 64KiB lists, resources held through target fence. Submit medians almost identical (within0.1us), p99 baseline->candidate:
| case,batch | depth0 | depth2 | depth8 |
|---|---:|---:|---:|
|4,19|93.1->54.3|18.0->27.9|29.2->25.0|
|4,128|85.8->97.7|54.1->77.5|68.9->61.6|
|7,19|55.5->56.8|19.3->19.6|18.2->26.4|
|7,128|109.5->99.3|71.9->70.4|60.3->55.9|
Residual tail not resolved; physical match +21.77% unchanged. PR advisory only. Preserve c741a00220bdf09548b0feee7d3427ba16fe89b8, CI47832040511/47834282577/47842192693. No production pin edits.

## Normalized A/B
PR ACK in PR-COMPLETION.md; A separate dev2/dr37-exact-normalized-split-20261207. Exact formula, no fast math flags, existing SNORM endpoints preserved; cache key opt-in marker only, default identity unchanged. WARP actual guest typed loads and exact oracle: 137736 codes; CPU262138; additional D16 controls. CI47872728712 compile job146820413067 failed strict: 78 pairs, 72 pass incl6 unchanged UINT, 66 improved; avg ISA -38.3843% over72, best -74.7126%, inverse throughput -63.1148%. Only case7 SNORM2 fails all6 target/wave pairs: instructions25->32 (navi31 wave32), 26->33 others; code size+28..32 bytes, latency+16..17, inverse throughput+1..2. Correction65203b38 keeps original denominator-one path; same 13 pairs/78 metrics, case7 fallback exact and unchanged final ISA required; no speculative activation. CI47876097774 pending. Credit Giesen and Brisebarre/Muller per Lead. B dev2/dr37-normalized-roundtrip-census-20261207, read-only actual container/IR parser, same-block unmodified UNORM SSA chain, same EXEC, literal width scale, reports load/mul consumer counts. Not production proof; no actual captures in 448-file base tree or 23 pages of artifact names examined. Synthetic fixture tests PASS CI47875367842 job146825489076; actual corpus blocker, no speculative lowering. PR retains all review/publication.

## Final grouped evidence CI47873992704
Both Windows/Linux success. WARP job146820682497: 3538944 draw exact +221184 State per mode (3981312 total). Grouped strict1/8 (nonindexed32); worst total+12.649165%, GPU+21.050us, clamp+4.300us. Grouped State count8/16/32 recording -29.705882/-40/-49.315068%, total +4.970061/-5.677482/-0.572661%; count3 exact unchanged recording, total+4.511988%. Native backend0/8, State1/4. Even identical padded GPU shape regresses timing: variability/other causal factors not resolved. No delivery; do not rerun equivalent candidate or promote by cherry-picking. Preserve all earlier negative and positive results.
