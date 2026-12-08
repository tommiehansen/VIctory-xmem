# Dev #2 — batch 1 qualification checkpoint (2026-12-08)

Authority: [Lead register](https://github.com/tommiehansen/VIctory-xmem/blob/tracking/phases-8-10/PHASES-8-10.md), [P0](https://github.com/tommiehansen/VIctory-xmem/blob/tracking/phases-8-10/DR-LI-UPSTREAM-CUTOVER-P0.md), [PR format](https://github.com/tommiehansen/VIctory-xmem/blob/tracking/phases-8-10/PR-FORMAT.md). Only #351/#352/#646. Do not reopen old PRs or publish upstream. Max 16 KiB register; one active plus one waiting test request per owner. All required new correctness/activation/fallback/ISA/register/spill/performance gates before handoff to PR #1. Physical synthetic timing for #351/#352; actual shader preparation for #646. No old results as qualification.

## Fresh source

Initial exact new upstream baseline `b2c61bcc49fdd8c687300132c1274f8cd0d06b9e`. Upstream advanced to `56f83d7a82ec77c785d439f53d381813538ea9ae`: three descendant commits, no affected shader production files changed. #352 moved to that baseline. Reverify live main and production/test dependency equivalence before handoff; no old ancestry merge.

| Old PR | Independent branch / exact head | Disposition |
|---|---|---|
| #351 | [dev2/batch1-351-vector-guest-loads](https://github.com/tommiehansen/VIctory-xmem/tree/dev2/batch1-351-vector-guest-loads) `75de4cab2b6b8227e8a95d87647392c22331ef85` | Fresh exact, ISA and physical GPU passed; preparation pending |
| #352 | [dev2/batch1-352-wide-smem-56f83d7](https://github.com/tommiehansen/VIctory-xmem/tree/dev2/batch1-352-wide-smem-56f83d7) `d88117e506600b7868b97a885d22436bc2d51239` | Fresh exact, activation and ISA passed; physical and preparation in progress |
| #646 | [dev2/batch1-646-bounded-vgpr](https://github.com/tommiehansen/VIctory-xmem/tree/dev2/batch1-646-bounded-vgpr) `b9d286b9c742edf889c549bdaa45c61731446cb7` | REJECT: final fallback timing 6/8; correctness and ISA pass |

- #351: new main bitcode.rs has older single-constant low-bit proof, not mask propagation for both operands and multiplication. Extract known-bit proof, scoped tests, cache version. Leave clustering admission and scalar fallback unchanged. Three changed files.
- #352: new main memory_smem does independent four-word address/view. Port one-page reuse to address_plus/memory_view API; preserve fault note count and diagnostic fallback. First fresh test attempt failed compilation, missing uniform-load test hook in new main. Correct test-only hook and baseline fixture; restore historical masked constant shift-count proof only for wide SMEM, not vector path. No measured regression from first failed run. Original fork candidate retained.
- #646: new main ir.rs uses rename and allocation-returning effects, not rename_with_order/effects_into. Port relative proof to current interfaces; preserve original default-off fallback and cache separation, literal narrowing pre-SSA, conservative remaining proof. Attribution preserved.

## New results (not historical evidence)

### #351
90 AMD ACO compiles, 30 independent baseline/disabled/enabled triplets across Navi31/GFX1200/GFX1201 Wave32/64. All 30 instruction wins, no disabled differences in measured metrics; instruction totals 3179 -> 1607 (-49.45%), inverse throughput totals 6468 -> 3948 (-38.96%). Allocated SGPRs/VGPRs unchanged in every pair, zero spill/scratch/LDS. 15 actual exact WARP execution cases, 2400 independently checked output words; all five cases activate (4 handles -> 1 or 2), explicit scalar-base fallback unit test passes. Physical native translated shader execution and timestamp job completed; see final physical evidence below. It uses exact independent CPU output/fault arrays, reflected descriptor ABI, pinned translator, actual RADV, 24 counterbalanced six-arm blocks per shape/wave. No gameplay or FPS claim. Final preparation-regression fixture prepared but not dispatched: 144 paired blocks across five activated workloads plus scalar-base fallback, actual IR/lower, strict DXIL validation and PSO creation; scalar fallback requires byte-identical DXIL and handle count, all 12 timing groups require nonpositive median delta. Preserve existing independent baseline evidence. No final preparation-regression result yet.

### #352
Corrected fresh Windows export and exact execution passed 24/24 (eight cases x base/disabled/enabled). Handles aligned x8 2->1, x16 4->1, end-page x8 2->1, missing x16 4->1; cross8/cross16/cross-missing/shifted fallback unchanged. Side-effect/resource/fault oracle exact. Fresh 144 ACO compiles and strict register/ISA/fallback gates queued; no final result yet. Physical translated shader timing still required. Separate physical and actual shader-preparation fixtures prepared, not submitted: eight workloads at both host wave widths, 384 counterbalanced physical timing blocks and 192 paired Windows translation/strict DXIL/PSO preparation blocks. Exact fallback code uses A/A noise control. Validate physical harness result before dispatch.

### #646
Fresh Linux full suite 299 baseline passed / 307 candidate passed, no failures. 48 paired IR build blocks; 140 exact supported Wave64 WARP arms and 128 full-preparation exact comparison arms; production compile passed. All 14 timing groups passed.

| Workload | Median before (us) | Median after (us) | Paired reduction |
|---|---:|---:|---:|
| Linux Wave32 1 site | 17.624 | 16.710 | 1.60% |
| Linux Wave32 16 sites | 107.853 | 104.690 | 2.82% |
| Linux Wave32 64 sites | 401.626 | 389.186 | 3.08% |
| Linux Wave64 1 site | 17.032 | 16.281 | 4.29% |
| Linux Wave64 16 sites | 103.580 | 97.271 | 3.44% |
| Linux Wave64 64 sites | 326.089 | 320.034 | 2.44% |
| Windows translation Wave32 phi | 1176.925 | 1059.425 | 12.33% |
| Windows translation Wave32 literal | 917.225 | 832.650 | 9.35% |
| Windows translation Wave64 phi | 1194.075 | 918.925 | 22.78% |
| Windows translation Wave64 literal | 886.000 | 834.375 | 8.23% |
| Windows full prep Wave32 phi | 2838.900 | 2180.225 | 23.30% |
| Windows full prep Wave32 literal | 2082.925 | 1921.550 | 7.09% |
| Windows full prep Wave64 phi | 2580.925 | 1992.050 | 21.94% |
| Windows full prep Wave64 literal | 1937.875 | 1861.300 | 4.07% |

Timing within candidate flag off/on. Independent exact base tree full suite passes; final independent baseline byte equivalence and ACO/register/spill gates remain. Final test fixtures prepared (now dispatched, see final submission below): 24 exports (phi/literal/unknown/unaffected x guest wave x base/disabled/enabled), 72 AMD compiles, physical native Wave32/64 exact output, 192 paired IR/lower prep blocks including unaffected controls. Do not count prepared tests as passed.

## Next
Process both outstanding runs' actual logs/verdicts first. One active plus one waiting limit. Submit prepared #646 final request when capacity permits; #352 physical timing after native harness verified. If physical or compiler results regress, diagnose before retrying; retain negative evidence. All candidates still NOT qualified; no handoff, upstream publication, merge, or reopen. Never treat green technical CI with not_requested or rejected qualification as PASS.

## Physical #351 qualification / #646 submission
- [47958273642](https://github.com/tommiehansen/linux-ci/actions/runs/47958273642) completed: technical, correctness and performance all passed. Actual physical RADV RX 9060 XT 16 GB; 30/30 exact base/disabled/enabled readbacks, 240 counterbalanced paired blocks, 10/10 timing gates, 222/240 paired wins. Baseline/candidate absolute medians (ns), paired delta: shifted W32 1981.325→1976.330 (-0.106%), W64 1984.920→1979.845 (-0.228%); multiply W32 1985.700→1978.360 (-0.299%), W64 1985.780→1978.830 (-0.343%); stride_cross W32 1985.155→1980.235 (-0.224%), W64 1984.300→1978.905 (-0.236%); page_cross W32 2867.735→2475.160 (-13.682%), W64 2882.735→2489.140 (-13.633%); missing W32 2900.155→2079.765 (-28.268%), W64 2913.675→2088.830 (-28.291%). All flag-off paired controls within ±0.162%. Tiny dispatch-limited gains not generalized; page-cross/missing show material gains. Preparation gates still required before handoff.
- #352 ISA [47958644094](https://github.com/tommiehansen/linux-ci/actions/runs/47958644094) local stage started; final verdict pending.
- #646 final request [47962020060](https://github.com/tommiehansen/linux-ci/actions/runs/47962020060) verified queued at immutable queue commit `12308bb12c0b8b80d2e777b84402999af06e0dc3`, from latest linux-ci main `b6d5876498a7acd2b7f275c3b991b9993e6ce04e`; unchanged prepared job tree `355fc2fab3793d5afe74cdd8df23a4e09486fb60`. One active plus one waiting. Next free slot: #351 preparation, then #352 physical if ISA gates pass. No handoff yet.

## #352 ISA passed / #351 exact-main preparation
- #352 [47958644094](https://github.com/tommiehansen/linux-ci/actions/runs/47958644094) completed with technical, correctness, performance passed. 144 ACO compiles, 48/48 gates, all 24 optimized and 24 fallback case-target-wave groups passed. Aggregate instructions 5891→4155 (-29.47% including fallback); aligned16 1075→427 (-60.28%), missing16 1091→439 (-59.76%), aligned8 and last8 each 573→355 (-38.05%); four fallback shapes unchanged. All measured SGPR/VGPR allocations, spills, LDS, scratch unchanged. Still requires physical and preparation tests, prepared job exists.
- #351 exact current main refresh: branch [dev2/batch1-351-vector-56f83d7](https://github.com/tommiehansen/VIctory-xmem/tree/dev2/batch1-351-vector-56f83d7), head `8dedca43c3e2dc1a2a7356293b30a7fb051f1bae` directly atop `56f83d7a82ec77c785d439f53d381813538ea9ae`. Same three changed source blobs as tested 75de4cab, all three corresponding baseline blobs identical. Compare confirms 1 ahead/0 behind and unchanged scoped diff. Prior ISA/physical evidence is for old head with identical shader inputs, not a new physical run. New exact-main preparation request [47962526061](https://github.com/tommiehansen/linux-ci/actions/runs/47962526061) queued, immutable queue commit abf420cd33feb782c6da5a23c349d8578bb20263. Same original prepared job except updated pinned base/head in source.json, windows.ps1 and run.sh. #646 47962020060 in progress. Both slots occupied; #352 physical next. No upstream submission or handoff.

## Batch final dispositions and outstanding runs
- #646 REJECT (no handoff): [47962020060](https://github.com/tommiehansen/linux-ci/actions/runs/47962020060) technical/correctness passed; performance explicitly rejected. 72 ACO compiles, 24/24 ISA/register/spill groups unchanged; 24 exact native arms and byte-identical fallback/disabled DXIL. Final paired IR/lower prep 6/8 gates: W32 phi -22.227%, literal -8.964%, unknown +0.995139%, unaffected -0.053%; W64 phi -23.838%, literal -10.745%, unknown +0.223499%, unaffected -1.085%. Unknown M0 triggers full SSA def/proof setup despite ultimately refusing optimization; causal overhead plausible, not proven by profiler. No further speculative optimization or gate relaxation in historical qualification. Retain all source/negative evidence; exact-main equivalent head c07b9d70. No FPS claim.
- Earlier #351 fixture failures 47962526061, 47963023035 and 47964139445 are preserved in Git history; no production regression proven by those failed fixtures.
- #352 final physical/preparation request 47964009218, pinned f21be999; see terminal verdict below.


## Latest CI continuation
- #351 fixture 47964139445 failed: separated waits did not prevent clustering after IR construction. Replaced with descending-offset fallback in 47965609581, retaining all original gates; full old results in checkpoint Git history.

- #352 Windows prep log 147133255443: 192 paired blocks, activated translation/total deltas aligned8 -6.638/-5.919%, aligned16 -14.478/-14.528%, last8 -6.605/-7.252%, missing16 -13.296/-15.087%. Fallback cross8 -0.829/+0.021%, cross16 +1.181/+0.506%, cross_missing8 +0.797/+0.122%, shift_uniform -1.206/+0.356%; strict preparation gate predicts 10/16 pass (6 positive metrics). Final verdict pending local physical execution. Do not waive. #351 47965609581 still Windows export. Main unchanged.

- Source audit #352: `memory_smem` calls `smem_low_bits_of(lo,8)` for enabled wide loads, even when the proof refuses a page-crossing range. This adds bounded compiler work; timing causality not established. Preparation `shift_uniform` varies unrelated `TEST_UNIFORM_GUEST_LOADS` off/on (wide cluster disabled in both), so its positive total delta is not attributable to the wide change alone. Keep original failed metrics; if Lead authorizes a follow-up, isolate cluster flag, add independent A/A controls and retain strict gates including actual fallback timing. No production modification or speculative retry before terminal verdict; both jobs still active.

## #351 final preparation evidence and structural preflight
- Windows export [47965609581](https://github.com/tommiehansen/linux-ci/actions/runs/47965609581) passed, 144 paired blocks, descending fallback byte-identical DXIL, four handles and 160-word exact oracle. Paired translation/total deltas shifted -20.225/-18.499%, multiply -25.102/-19.093%, stride_cross -12.867/-11.429%, page_cross -12.438/-10.394%, missing -23.409/-20.390%, descending fallback +0.044179/-0.175406%. Strict gate predicts 11/12, not PASS; causality/noise not resolved. Local gate job queued behind #352 physical run. Main unchanged. No handoff.
- Isolated follow-up source [5406d762](https://github.com/tommiehansen/VIctory-xmem/commit/5406d762951a11f242acbf72e28bba889646a25c), branch dev2/batch1-351-structural-preflight, 1 file +20/-6 over 8dedca43. Defers known-bit proof until a structurally admissible second load; a proven combined span necessarily includes first load. Adds exact descending vector fallback test. Not compiled or benchmarked, no production qualification or private request dispatched. Preserve original evidence; independently verify full correctness, exact emitted code, ISA, all paired gates and current-main baseline before any handoff. Coordinate fresh optimized CI with Bazzite owner; no infrastructure changes here.

- Hosted-only requalification of 5406d762 started: [47968212319](https://github.com/tommiehansen/linux-ci/actions/runs/47968212319), private repo hosted branch `hosted/dev2-batch1-351-structural-preflight-001`, immutable job commit e88eb13d9cca8b09fa0a03d4a80b2c3cc2c1a3bf. Windows-latest, no Bazzite slot, repeats 15 exact arms, 144 preparation pairs, fallback byte/handle assertion and strict 12 gates; compares all 15 exported DXIL binaries against exact-main prior export artifact from 47965609581 (not itself the original physical benchmark). Technical CI outcome separate from performance verdict. Recheck physical evidence applicability if parity passes; no claim of new GPU timing. #352 remains running, old #351 local gate queued. No upstream writes or handoff.

## #352 terminal REJECT — physical and preparation
- [47964009218](https://github.com/tommiehansen/linux-ci/actions/runs/47964009218): technical/execution/correctness passed, performance rejected. All 48 exact native arms and 384 pairs completed, GPU 14/16 gates, preparation 10/16. Paired GPU deltas W32/W64: aligned8 +0.05148/+0.05903%, aligned16 -4.04791/-4.05475%, last8 -4.30967/-4.26129%, missing16 -12.43254/-12.19875%. All 8 fallback GPU groups byte-identical and within declared A/A limit. Preparation 6 positive metrics as recorded above. Runtime 1533 s (25m33s), job predated efficiency guidance; no repeat Bazzite request. Preserve source d88117e and raw results. No waiver, no handoff, no equivalent speculative retry. Lead: batch 2/3 terminal, 2 REJECT, #351 isolated hosted requalification remains pending. Earlier #351 local gate queued; hosted 47968212319 running. Original physical #351 artifact windows-input 16123310505 retained; compare its binaries with new export before relying on physical evidence transfer. No upstream writes.
