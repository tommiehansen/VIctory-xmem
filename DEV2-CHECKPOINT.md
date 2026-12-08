# Dev #2 — batch 1 qualification checkpoint (2026-12-08)

Authority: [Lead register](https://github.com/tommiehansen/VIctory-xmem/blob/tracking/phases-8-10/PHASES-8-10.md), [P0](https://github.com/tommiehansen/VIctory-xmem/blob/tracking/phases-8-10/DR-LI-UPSTREAM-CUTOVER-P0.md), [PR format](https://github.com/tommiehansen/VIctory-xmem/blob/tracking/phases-8-10/PR-FORMAT.md). Only #351/#352/#646. Do not reopen old PRs or publish upstream. Max 16 KiB register; one active plus one waiting test request per owner. All required new correctness/activation/fallback/ISA/register/spill/performance gates before handoff to PR #1. Physical synthetic timing for #351/#352; actual shader preparation for #646. No old results as qualification.

## Fresh source

Initial exact new upstream baseline `b2c61bcc49fdd8c687300132c1274f8cd0d06b9e`. Upstream advanced to `56f83d7a82ec77c785d439f53d381813538ea9ae`: three descendant commits, no affected shader production files changed. #352 moved to that baseline. Reverify live main and production/test dependency equivalence before handoff; no old ancestry merge.

| Old PR | Independent branch / exact head | Disposition |
|---|---|---|
| #351 | [dev2/batch1-351-vector-guest-loads](https://github.com/tommiehansen/VIctory-xmem/tree/dev2/batch1-351-vector-guest-loads) `75de4cab2b6b8227e8a95d87647392c22331ef85` | Fresh exact, ISA and physical GPU passed; preparation pending |
| #352 | [dev2/batch1-352-wide-smem-56f83d7](https://github.com/tommiehansen/VIctory-xmem/tree/dev2/batch1-352-wide-smem-56f83d7) `d88117e506600b7868b97a885d22436bc2d51239` | Fresh exact, activation and ISA passed; physical and preparation required |
| #646 | [dev2/batch1-646-bounded-vgpr](https://github.com/tommiehansen/VIctory-xmem/tree/dev2/batch1-646-bounded-vgpr) `b9d286b9c742edf889c549bdaa45c61731446cb7` | Fresh CPU/Windows timing and correctness passed; final ISA and unaffected controls queued |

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

## Continuation audit — 2026-12-08
- Live upstream main remains `56f83d7a82ec77c785d439f53d381813538ea9ae`. Verified Git tree identity for the entire victory-shader crate (`550c85e8befab14febdacc52cd080661b24bb0c1`), shader_cache.rs, Cargo.toml, Cargo.lock and all patch files between b2c61bcc and 56f83d7a. GPU queue/bench changes are outside the measured shader fixtures; full-tree equivalence is not claimed. #351/#646 each have one scoped commit atop b2c61bcc; #352 has two atop 56f83d7a. No old-main ancestry imported.
- [#351 physical run 47958273642](https://github.com/tommiehansen/linux-ci/actions/runs/47958273642): Windows export passed; local execution in progress at audit. [#352 ISA run 47958644094](https://github.com/tommiehansen/linux-ci/actions/runs/47958644094): corrected Windows export passed; local queued. First #352 attempt 47957967975 failed unresolved test-hook import, not a measured performance regression; corrected export verified. Both private queue slots occupied; do not dispatch a third request.
- Confirmed prepared immutable job branches `prepared/dev2-batch1-646-final-001`, `prepared/dev2-batch1-351-preparation-001`, `prepared/dev2-batch1-352-physical-001` exist in linux-ci. Their declared strict gates remain intact. Dispatch only after capacity permits, with #646 final preferred when a slot opens. No candidate handoff or upstream publication yet.

## Physical #351 qualification / #646 submission
- [47958273642](https://github.com/tommiehansen/linux-ci/actions/runs/47958273642) completed: technical, correctness and performance all passed. Actual physical RADV RX 9060 XT 16 GB; 30/30 exact base/disabled/enabled readbacks, 240 counterbalanced paired blocks, 10/10 timing gates, 222/240 paired wins. Baseline/candidate absolute medians (ns), paired delta: shifted W32 1981.325→1976.330 (-0.106%), W64 1984.920→1979.845 (-0.228%); multiply W32 1985.700→1978.360 (-0.299%), W64 1985.780→1978.830 (-0.343%); stride_cross W32 1985.155→1980.235 (-0.224%), W64 1984.300→1978.905 (-0.236%); page_cross W32 2867.735→2475.160 (-13.682%), W64 2882.735→2489.140 (-13.633%); missing W32 2900.155→2079.765 (-28.268%), W64 2913.675→2088.830 (-28.291%). All flag-off paired controls within ±0.162%. Tiny dispatch-limited gains not generalized; page-cross/missing show material gains. Preparation gates still required before handoff.
- #352 ISA [47958644094](https://github.com/tommiehansen/linux-ci/actions/runs/47958644094) local stage started; final verdict pending.
- #646 final request [47962020060](https://github.com/tommiehansen/linux-ci/actions/runs/47962020060) verified queued at immutable queue commit `12308bb12c0b8b80d2e777b84402999af06e0dc3`, from latest linux-ci main `b6d5876498a7acd2b7f275c3b991b9993e6ce04e`; unchanged prepared job tree `355fc2fab3793d5afe74cdd8df23a4e09486fb60`. One active plus one waiting. Next free slot: #351 preparation, then #352 physical if ISA gates pass. No handoff yet.

## #352 ISA passed / #351 exact-main preparation
- #352 [47958644094](https://github.com/tommiehansen/linux-ci/actions/runs/47958644094) completed with technical, correctness, performance passed. 144 ACO compiles, 48/48 gates, all 24 optimized and 24 fallback case-target-wave groups passed. Aggregate instructions 5891→4155 (-29.47% including fallback); aligned16 1075→427 (-60.28%), missing16 1091→439 (-59.76%), aligned8 and last8 each 573→355 (-38.05%); four fallback shapes unchanged. All measured SGPR/VGPR allocations, spills, LDS, scratch unchanged. Still requires physical and preparation tests, prepared job exists.
- #351 exact current main refresh: branch [dev2/batch1-351-vector-56f83d7](https://github.com/tommiehansen/VIctory-xmem/tree/dev2/batch1-351-vector-56f83d7), head `8dedca43c3e2dc1a2a7356293b30a7fb051f1bae` directly atop `56f83d7a82ec77c785d439f53d381813538ea9ae`. Same three changed source blobs as tested 75de4cab, all three corresponding baseline blobs identical. Compare confirms 1 ahead/0 behind and unchanged scoped diff. Prior ISA/physical evidence is for old head with identical shader inputs, not a new physical run. New exact-main preparation request [47962526061](https://github.com/tommiehansen/linux-ci/actions/runs/47962526061) queued, immutable queue commit abf420cd33feb782c6da5a23c349d8578bb20263. Same original prepared job except updated pinned base/head in source.json, windows.ps1 and run.sh. #646 47962020060 in progress. Both slots occupied; #352 physical next. No upstream submission or handoff.

## Preparation fixture correction / #646 exact-main refresh
- #351 exact-main preparation CI [47962526061](https://github.com/tommiehansen/linux-ci/actions/runs/47962526061) failed Windows fixture compilation (E0599, duplicate .expect on already-unwrapped Lowered at fallback test); no measured regression. Removed only redundant unwrap, preserved fallback byte/handle assertion, 15 exact and 144 timing blocks. Corrected immutable request [47963023035](https://github.com/tommiehansen/linux-ci/actions/runs/47963023035) in progress, queue commit 861393ecffe9ab6c2831d70edef2ea894fb741a0, job tree 909af706564838ae19cf15bf231e117acb5a842b. Production candidate unchanged at 8dedca43.
- #646 exact-main refresh branch [dev2/batch1-646-bounded-vgpr-56f83d7](https://github.com/tommiehansen/VIctory-xmem/tree/dev2/batch1-646-bounded-vgpr-56f83d7), head `c07b9d708b45e5eba088518fcadb07765d80cddf`, exactly one commit ahead / zero behind 56f83d7. All five candidate source blobs identical to b9d286b9; four modified baseline blobs identical and new relative.rs remains the sole added file. Existing running final job uses prior pinned equivalent shader tree, not this new head. Preserve source evidence mapping; no claim of rerun on new head. #646 Windows export still in progress at audit. #352 physical fixture reviewed (48 exact native arms, 384 pairs, 192 preparation blocks, 60 min workload budget); pending slot, no threshold change.
