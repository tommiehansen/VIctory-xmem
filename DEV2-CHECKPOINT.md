# Dev #2 — DR XVI (2026-12-07)
Independent of Dev DR XIV, HWRT, DR XV, #313. Lead coordinates; PR qualifies/delivers successful exact pins. No force pushes/upstream merges. Base 8c4e6633098326b94873f86140974306824b0cce.

## A1 — transferred
c64d5f0aca967631a921649a6a4132b2febf59fd / dev2/dr16-adjacent-cache-sync-20261207. CI47717937792 PASS: actual thin replay WARP 6→3 UAV barriers, 512 exact words, two reset rounds. Opt-in exact adjacent cache sync only; all ambiguous scopes fallback. PR handoff 7431dc9. PR owns elapsed/cold/mixed/copy/graphics/indirect.

## A4 — transferred
3f4777ace4436a07e43ae4f7d984056d7a4d5e02 / dev2/dr16-small-indirect-clamps-20261207. CI47718712452 PASS actual mixed [2,3,4,8,2], 19 correct dispatches both modes, 2 specialized clamps vs 0. CI47717609231: 1728 exact comparisons, width2 paired median -52.75 us (-1.80%,6/8 wins); widths4/8 parked. Opt-in width2 only. PR handoff e96a163; PR owns further cold/mixed timing.

## A2 — transferred to PR
dev2/dr16-mesh-allocation-ssa-20261207. Parent existing #469 proof 2b90396. a2cbb042 CI47719258897 PASS Linux298/3 ignored, Windows PSV0 exact, WARP existing mesh cases exact. Added all-path scalar SCC DAG, known bits, shifts, clamps, equal phis, mutually exclusive identical allocations; reject early exits/repeats/partial EXEC. Dynamic vertex-only upper bound requires positive minimum, literal unchanged primitive connectivity, no primitive count/init changes; conditional and dynamic render fixtures. a7eaff3 CI47720236107 superseded by genuine dynamic vertex admission and cache version update 24d15481; final production pin 24d15481; strict test-only export head 04d59e9b, CI47721166923 PASS both jobs: conditional reservation 32/32→3/1, dynamic 32/32→15/32, PSV0 checked and exact WARP 256 pixels per mode for both. Artifact 16018056040; PR handoff 69347ab. PR owns title coverage, cold/mixed timing and publication.

## A3 — transferred to PR
098dbe0396f0565db5f496b9f529ccb78db62af7 / dev2/dr16-mesh-pixel-export-pruning-20261207. CI47719523055 PASS Linux310/2 ignored, normal+diagnostics, WARP 256 exact pixels each. 3→2 vertex rows, DXIL2598→2373 bytes (-8.66%); exact named generic vertex output absent from real PS ISG1, system/per-primitive/half/packed fallback, binding ABI identity, PSO failure fallback. Opt-in PSO-local specialization. Test-only export pin 40695393 rendered exact but failed relative artifact path; final workflow-only pin 1f714c6b CI47720959615 PASS, artifact 16018180125. PR handoff e3bf336; PR owns actual title PSO admission and cold/mixed timing.

## A5 — transferred to PR
dev2/dr16-native-fixed-range-20261207 parent #693 209dcaa. c2d36985 CI47719902923 Linux PASS, Windows prior native mode1 device removed in newly expanded short raw-view fixture, candidate not reached. Exact snapshot extent + literal offset/size encoded in existing native root metadata eliminates getDimensions/compare/select; no extra descriptor; checked range and old OOB sentinel; fallback for general addresses. 072a2ae restores original qualified 16-byte WARP view (partial/full OOB via offsets); short length exhaustive CPU oracle. Absolute export workflow head 16fed6ae CI47720967488 PASS both jobs: 27 cases × 2 data patterns, widths2/3/4, offsets0/12/16, legacy/prior native/candidate exact WARP incl partial/full OOB. Artifact16017746627. PR handoff b225bb9; PR owns actual title dispatch, cold/mixed timing and publication. Short-view prior-native failure remains recorded. No claim broad address_view elimination.

## A6 — transferred to PR
dev2/dr16-uniform-fixed-descriptor-phi-20261207. 76680bfbc8d79f574de63e212f704037226a85ae CI47719111993 PASS Linux310/2 ignored, WARP32 exact uniform equal-table and divergent original. Existing scalar-copy waterfall loop now uses same proven mask/retry check only in isolated uniform loop. Equal fixed root+offset LanePhi including nested proven reachable edges; unknown/dynamic fallback. 59c8bcfe CI47720025585 paired fixture baseline zero due computed base shifting output UAV too; 1d56829 corrects UAV offset; Absolute export workflow head fed40248 CI47720963014 PASS both jobs: 32 exact outputs, one nonuniform handle→zero on same computed table fixture, original divergent exact. Artifact 16017442889. PR handoff 8a3f265; PR owns title coverage, Wave64/partial EXEC and cold/mixed timing. No paired speed claim yet.

No physical AMD time or title FPS claim. Final ACO and relevant production validation remain. All candidates independent; no other ownership changes.

## Final ISA qualification
Separate compile-only branch dev2/dr16-aco-qualification-20261207, b9c53076, CI47721334627. Pinned exact successful WARP exports, qualified dxil-spirv b540c8a + RADV fec8830, navi31/gfx1200/gfx1201, requested wave32/64; independent shader pairs for A2, A3, A5 (native prior vs candidate), A6. Failed exports never accepted. Compiler evidence pending, not GPU elapsed. All six production candidates transferred; no further production edits by Dev #2. Final compiler-only qualification remains separate. Current compiler job building pinned RADV.

### Compiler-only qualification continuation (2026-12-07)
CI47721334627 job146309444406: exact dxil-spirv and RADV build/provenance succeeded; all four artifact downloads returned HTTP401 (signed storage redirect authentication), no shader compilation evidence. Artifact16017782678 diagnostic only. Verified all four source artifact IDs, exact source heads and nonexpired metadata independently. Corrective CI-only pin 00fedacdde0786750d7665db5a9f910414819bca: send GitHub credentials as nonredirected headers, strip on cross-host redirect, require all four verified input sets rather than partial acceptance. CI47722120889 queued; expected 26 shader variants × 3 targets × 2 requested waves = 156 executable-stat rows, require actual wave matches (unsupported mesh wave sizes must be recorded separately, never counted as passes). PR/Lead: all six production handoffs unchanged; no source branch edits or duplicate PR qualification. No measured GPU time/FPS or final ACO claim until verified logs.

## DR XVI final ACO handoff — 2026-12-07
[CI 47722120889](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47722120889) PASS, job 146311933106, compile-only pin `00fedacdde0786750d7665db5a9f910414819bca`, [artifact 16017509100](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47722120889/artifacts/16017509100). All four exact WARP input sets verified. Parsed 156 unique executable-stat rows, 78 exact matched baseline/candidate pairs, navi31/gfx1200/gfx1201, actual Wave32/64; no missing pairs. Pinned XMEM dxil-spirv b540c8a + RADV fec8830 DRM shim. Static compiler evidence only, not GPU elapsed. All 156 rows zero spills/scratch; all pairs unchanged allocated SGPR/VGPR/LDS and subgroups per SIMD.

| A5 (54 pairs, native prior → candidate) | Baseline → candidate | Absolute change | Change (%) |
|---|---|---:|---:|
| Instructions | Matched width/offset/target/wave | -5 to -1 | -3.85 to -0.84% |
| Code size (B) | Matched width/offset/target/wave | -36 to -16 | -4.74 to -2.68% |
| ACO latency estimate | Matched width/offset/target/wave | -6 to -2 | -0.55 to -0.19% |
| ACO inverse throughput estimate | Matched width/offset/target/wave | -128 to -12 | -2.86 to -0.28% |

A5 54/54 improved each listed metric. A3 (6 pairs) and A6 (6 pairs): selected-stage final ISA instruction count, code size, latency and inverse throughput unchanged in every pair; DXIL/handle/row reductions do not establish final shader acceleration. A3 pixel-stage ISA not included in this matrix.

| A2 case / wave (identical on all three targets) | Baseline | Candidate | Absolute | Change (%) |
|---|---:|---:|---:|---:|
| Conditional W32 instructions | 19 | 31 | +12 | +63.16% |
| Conditional W64 instructions | 30 | 41 | +11 | +36.67% |
| Conditional W32 inverse throughput | 18 | 22 | +4 | +22.22% |
| Conditional W64 inverse throughput | 23 | 34 | +11 | +47.83% |
| Dynamic W32 instructions | 19 | 24 | +5 | +26.32% |
| Dynamic W64 instructions | 30 | 30 | 0 | 0% |
| Dynamic W32 inverse throughput | 18 | 16 | -2 | -11.11% |
| Dynamic W64 inverse throughput | 23 | 24 | +1 | +4.35% |

A2 conditional code size +53.57/+33.33%, latency +42.00/+18.31% (W32/W64); dynamic code size +17.86/0%, latency +30.00/-5.63%. LDS allocation remains 1024 B in these fixtures despite smaller DXIL reservation. **PR: do not infer A2 performance qualification from WARP correctness or reserve counts; investigate/redesign conditional cost, and demonstrate net gain before promotion.** A3/A6 require representative benefit beyond these neutral final-ISA fixtures. A5 positive but small scoped static gain; no unmeasured FPS claim. All production pins remain PR-owned; Dev #2 compiler-only assignment completed. No new production changes or upstream merge.
