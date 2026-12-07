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

## Final ISA qualification history
Compile-only branch dev2/dr16-aco-qualification-20261207. b9c53076 CI47721334627: compiler build/provenance PASS, four artifact downloads HTTP401; no ISA evidence, diagnostic artifact16017782678. Corrected pin 00fedacd: nonredirected GitHub auth on signed storage redirects, require all four exact inputs. CI47722120889 PASS below. No production edits or duplicate PR qualification.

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

## Post-handoff audit and regression repair
[DEV2-AUDIT-20261207.md](DEV2-AUDIT-20261207.md) is the detailed audit/negative evidence. A3 3fa94ed CI47723077012 PASS, A5 f64eba7 CI47723117735 PASS; A4 bf96eb8 CI47723292320 exact PASS but paired total +4.03% mixed, permanently rejected. #565 8ae5ca88 CI47724692748 PASS 12/12 reconstruction workload medians improve, optional PR handoff; full decode/older CPUs unmeasured.
A2 **superseding** 1e63bf77555f45224c3b36bf593081a570dc9e18 on dev2/audit-a2-no-extra-guards-20261207: CI47727366646 Linux/Windows PASS, 3 exact pixel pairs, two previous negative cases byte-identical fallback. ACO CI47727410152 PASS 36 rows/18 pairs, 12 equal fallback pairs, six whole-pass improved, no checked static regression. W32/64 instructions 52→19/56→30, inverse throughput 152→18/40→23, unchanged allocation/spills/occupancy. PR handoff 6b9e80c; never promote broad 24d15481. Existing #469 scope preserved. A1 e1c2873d CI47727291969 and A5 8a4e36e5 CI47727638869 separate repair experiments pending. User strict no-regression directive; no delivery until accepted timing, no other-owner branch changes.

## Current continuation — DR XVIII and regression gates
A1 superseding e1c2873d CI47727291969 PASS, all three mixed paired medians improve -0.65/-2.33/-1.15%; PR handoff 552fcaf6. A5 8a4e36e5 correctness PASS, performance gate FAIL (mixed/alternating bind +23.61/+24.76%), rejected. A5 one-root test-only oracle c8e35237 CI47728970404 queued. DR XVIII coordination verified, no new scheduler/DR XVII/DR XV/HWRT ownership. Independent bounded sampler-table hoist 6850b8f8 CI47728807017 running; actual exact/fallback and 128 paired workload blocks, no positive median allowed. See audit for details. Keep all other owners' production branches unchanged.

## Latest continuation (2026-12-07)
No new owner-routed assignments. Sampler CI47728807017 correctness PASS/timing FAIL: singleton paired +1.67/+0.63%, larger tables -10.08 to -16.26%. Repair 99bcc1baa2f8902e8355ca3e47c3281a2197ea69 (zero-offset already-resolved heap reuse), CI47729537661 queued; no handoff until strict gate accepted. A5 CI47728970404 still running; null substitution test-only, synthetic metadata/manual descriptor table, actual translated descriptor consumer equivalence unproven. See audit. A1/A2 superseding handoffs remain PR-owned; A3/A6 PR qualification; A4 #722 untouched.

## Latest strict regression gate (2026-12-07)
Sampler-table 99bcc1baa2f8902e8355ca3e47c3281a2197ea69 CI47729537661 SUCCESS; 8/8 paired medians improved (-2.16 to -15.92%), 121/128 paired wins, normal/diagnostics and actual WARP heap oracle PASS. Explicit HANDOFF TO PR in PR-COMPLETION 5c5b78f and permanent ledger 194c925; stop editing exact pin. PR verifies nonzero singleton/mixed fallback, actual sampled texture output and representative timing; no FPS claim.
A5 c8e35237 CI47728970404 exact readback PASS, elapsed acceptance NOT met: warm/mixed/alternating bind -1.02/+0.85/-2.33%, total +0.21/-1.61/-1.33%. Retain original native #693 path, reject both proposed variants for delivery. One-root production redesign would need prove identical complete literal access for every consumer of the same (slot, word), preserve snapshot/generation/lease identity across PSOs, and avoid additional root/descriptor/cache costs; no such proof or elapsed qualification yet. No A5 source/public edits or new assignment. Other-owner branches untouched.

## Dev #2 — A5 one-root minimum lease redesign (2026-12-07)
New isolated branch dev2/audit-a5-one-root-publish-20261207 from #693 pin 209dcaa04452c0e0a7569bad2d8a72f448e071bf. Production redesign encodes minimum whole literal read end in existing native SRV metadata; exactly one root word, unchanged descriptor count. Restrict to compute, stride1 SRV, one direct wide consumer and no second fixed/dynamic producer aliasing table place; compiler proof checks emitted literal extent, otherwise retain prior shader path. Pipeline rejects conflicting root kinds for a location, cache hash version advanced. Exact validated snapshot retains original record/generation/resource; len=0 is reserved null publication marker in existing recording-local lease key (original snapshot rejects zero). Null vs real key distinct; no extra registry/cache/activation flag or concurrent mutable table admission. Actual translated 27-way WARP execution, byte-identical shared-consumer fallback, real heap/lease identity, 48 paired HLSL/native binder+publication runs, strict bind and total elapsed gate. CI47731826527 at 648668a2d52d627972ce96f4b502bb0c10d43386 queued. The paired binder test injects prevalidated records and uses HLSL/manual descriptor table; not real title UM admission or physical AMD timing. No promotion or handoff pending evidence.

### A5 continued material host-work elimination
Permanent null variant 5c961a6604fe14b0fe4445251ae0d27bb3b5aa49 CI47732350166 queued. Only if canonical heap has a raw-twin half, explicitly initialize last raw slot (outside all base and allocatable twin ranges) before Canon publication. Entire proven OOB access revalidates exact original record/view and binds permanent raw-null index; no per-list key lookup/allocation/lease for GPU-unused resource. If no twin or validation fails, original per-lease null path remains, no new descriptor allocation for permanent slot. Separate child branch dev2/audit-a5-borrowed-key-20261207 head 77d61bc11aee61986d5fea86559dc4c6a1f531d7 further removes singleton temporary key Vec on existing cache hits: exact key entry stored on stack, borrowed slice lookup against existing Vec-key map, allocate only on miss. Original/multiple-resource path remains prior semantics, no new cache/flag. Actual timing fixture now SM6.6 directly indexed HLSL consumes production-bound index (no manual SRV binding); real heap/leases, synthetic prevalidated record input, actual GPU readback, 48 paired arms, strict bind+total medians. Original 648668a2 Linux PASS, Windows running. No handoff until exact and timing gates pass; no physical FPS claim.
