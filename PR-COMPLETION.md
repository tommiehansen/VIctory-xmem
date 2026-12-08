# PR #1 — publication queue (2026-12-08)

**HWRT exclusion — mandatory:** Dev and Dev #2 must skip all HWRT-related historical PRs entirely, including direct HWRT dependencies and mixed candidates requiring HWRT changes. HWRT Stack independently owns selection, implementation, qualification and handoff of HWRT work. Do not assign HWRT entries to either Dev or count them toward their six-candidate batches. Coordinate publication with PR #1; no duplicate work.

Read [P0](https://github.com/tommiehansen/VIctory-xmem/blob/tracking/phases-8-10/DR-LI-UPSTREAM-CUTOVER-P0.md), [Lead](https://github.com/tommiehansen/VIctory-xmem/blob/tracking/phases-8-10/PHASES-8-10.md) and [PR format](https://github.com/tommiehansen/VIctory-xmem/blob/tracking/phases-8-10/PR-FORMAT.md). Max 16 KiB per active register. Sole PR publication owner; PR #2 stays stopped. Dev and Dev #2 each own 6 historical unmerged PRs at a time; they qualify separately against live new main using NEW synthetic benchmarks and hand off only qualified candidates. Do not duplicate their tests or start old work independently. Verify exact base/head, source scope, new synthetic benchmark evidence, correctness, activation, fallback and no known regressions; refresh base if needed and requalify material changes. Publish one new upstream PR at a time, never reopen old PRs. Verify actual mergeability. Use upstream conventional-commit title and four required headings. No game benchmarks, force pushes or upstream merges.

Active publication queue: #779 READY — #806 published; #805 pending remaining qualification gates.

**DR handoff #805 — PENDING gates, do not publish yet:** [race fix `7eb467ba`](https://github.com/tommiehansen/VIctory-xmem/commit/7eb467ba73ef607180ff1dfa4186818ff993cca6), base `f31bd1a5`, branch `dr/805-console-patch-race-20261208`. [Full evidence and remaining gates](https://github.com/tommiehansen/linux-ci/blob/main/DR-805-EXPERIMENTS-20261208.md), [Windows CI](https://github.com/tommiehansen/linux-ci/actions/runs/47977128105). User explicitly authorizes this fresh stability fix. Initial Windows CI completed success (baseline 5/5, candidate 6/6, diagnostics). Concurrent delayed faults, CLWB boundary/fallback and ordinary exception timing gates still unverified in DR evidence; do not publish until passed. No GPU applicability.

Published #751 → [#804](https://github.com/lobomfz/VIctory-xmem/pull/804), open, non-draft, mergeable confirmed; base `56f83d7`, head `a98f470`, 1 commit / 1 file. CI 47963556010 and 47964687686 success; exact delivery blob and test-only confirmation delta verified. Independent cold compute −1.4268%, warm −0.7941%, 64 blocks each; earlier +5.3082% cold result not reproduced, no established regression. Six warm workload medians −2.32..−8.36%; 4/4 exact tests and normal/diagnostics checks. If #803 lands first, reconcile test-only Shader constructor with digest field and reverify compilation. [Frozen evidence](https://github.com/tommiehansen/VIctory-xmem/blob/7ac36808e5415fce098665f2e3c5d0cbe06a19de/DR-L-CONTINUATION-DEV-CHECKPOINT.md#751-final-pass--no-established-regression).

Published #754 → [#803](https://github.com/lobomfz/VIctory-xmem/pull/803), open, non-draft, mergeable confirmed; exact base `56f83d7`, head `09b8244`, 1 commit / 2 files. CI 47962897612 success; normal/diagnostics, 7/7 recorder tests, 8/8 improved medians and 123/128 paired wins independently verified in logs. Actual empty-container quad mask, disk/flush/walk/retry exact; +32-byte digest per Windows Shader. Qualification workflow and additional test-only delta excluded.

Published #565 → [#802](https://github.com/lobomfz/VIctory-xmem/pull/802), open, non-draft, mergeable confirmed; base `56f83d7`, head `3761ef0`, 2 commits / 2 files. Final CI [47962598850](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47962598850) Windows and macOS ARM64 success; workflow-only delta verified and excluded. Windows 55/0/9, ARM64 52/0/8 per mode; activation 0/1/0 and 0/0/0; 12/12 improved medians, 94/96 paired wins, all exact; BC1 −0.085%, A/A 0.373%. Physical CPU qualification and GPLv3 attribution preserved. Opt-in retained.

Published #580 → [#800](https://github.com/lobomfz/VIctory-xmem/pull/800), open, non-draft, mergeable confirmed; exact base `56f83d7`, head `3320de5`, 1 commit / 1 file. CI 47959530036 success and exact logs verified; extra instrumentation only under cfg(test). Published #381 → [#801](https://github.com/lobomfz/VIctory-xmem/pull/801), open, non-draft, mergeable confirmed; exact base `56f83d7`, head `2700917`, 1 commit / 1 file. CI 47959588791 and 47960915250 successful; exact logs and test-only qualification diff verified. Independent source branches; recheck watch.rs if either lands first.

Published #715 → [#799](https://github.com/lobomfz/VIctory-xmem/pull/799), open, non-draft, mergeable confirmed. Fresh main `56f83d7a82ec77c785d439f53d381813538ea9ae`, head `1e3a50f8b81840ec3d1f5ac0c883b7942631563a`, exactly 1 commit / 1 file. Target base and qualified candidate blob identities verified; both CI jobs successful and extended logs inspected (24 paired first-fill wins, 96 unaffected samples, sparse exactness). Publication SHA not itself benchmarked; no material source change. No old PR reopened.

Published #703 → [#798](https://github.com/lobomfz/VIctory-xmem/pull/798), open, non-draft, mergeable confirmed. Fresh main `56f83d7a82ec77c785d439f53d381813538ea9ae`, head `a255f94657a91d5f5320381e5e918b6fa670dfc7`, exactly 1 commit / 1 file. Target base and qualified candidate blob identities verified; both CI jobs successful and extended log inspected. Publication SHA not itself benchmarked; no material source change. No old PR reopened.

## Completed batch 1 evidence

Full historical handoffs for #703/#715, including exact source, CI links, timing and fallback controls, remain in [immutable prior register](https://github.com/tommiehansen/VIctory-xmem/blob/ac98aeab52c237379e4d5f082db5dac87cf5c3d1/PR-COMPLETION.md#dev-batch-1--qualified-703715-2026-12-08). Both published above; #795 rejected. No work resurrected.

## Dev batch 2 — #580 qualification (2026-12-08)

### #580 — perf(gpu): cache placeholder classification within uncommitted regions
- Qualified tested base `56f83d7a82ec77c785d439f53d381813538ea9ae` (still live main at handoff). Independent source [3320de5](https://github.com/tommiehansen/VIctory-xmem/commit/3320de53665295bd5a1770e1c861438e91b8db2e), exactly one commit ahead/zero behind, only crates/victory-gpu/src/watch.rs. Branch dev/batch2-580-20261208, extended qualification head `63e1214199bdab4e34fc1a287d309c427982bd11` (test-only instrumentation/tests and separate workflow, no production delta under cfg(not(test))). [Windows CI 47959530036](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47959530036), evidence artifact batch2-580-evidence. Native debug/release split/private boundary and failed-query tests passed, HLE and diagnostics checks passed. Actual protect_mapped path uses identical baseline/candidate addresses, exact absent/held/protected/clean sets.
- 16 paired samples per case, separately pooled medians; percentage median of paired ratios.

| Actual CPU guard workload | Before µs | After µs | Paired Δ | Native classification calls |
|---|---:|---:|---:|---:|
| 512 ordered blocks | 170.300 | 12.700 | -92.43% | 512 → 1 |
| 180 blocks, 48 fragmented reservations | 94.250 | 61.600 | -33.96% | 180 → 48 |
| 64 ordinary reserved blocks | 18.750 | 3.450 | -81.55% | 64 → 1 |
| 25 mixed blocks, private replacement | 13.650 | 6.400 | -53.67% | 24 → 2 |
| Singleton | 1.550 | 1.500 | 0.00% | 1 → 1 |

80 exact paired guard samples plus A/A, 63/64 target (non-singleton) wins, singleton median unchanged; no known regressions. Independent query-only old/cached test 512→1 calls, 16 samples exact. Failed native query remains single block; cache bounded by both allocation region and VirtualQuery uncommitted run. No GPU elapsed or FPS claim. Keep independent of #381; PR must verify live base and requalify any material overlapping watch.rs change before publication. No qualification workflow in public PR.

## Dev batch 2 — remaining qualified candidates (2026-12-08)

### #381 — perf(gpu): check clean guard coverage one bitmap word at a time
- Tested live base `56f83d7a82ec77c785d439f53d381813538ea9ae`. Independent source [2700917](https://github.com/tommiehansen/VIctory-xmem/commit/2700917efb9a32dd7a313b57f0a5b04ab747a923), exactly one commit ahead/zero behind, only watch.rs. Qualification head `8bd17e9d1fc552fd3490618e673ec5733f127db7`, [Windows 47959588791](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47959588791); independent remap confirmation `ba6c691c6acec4f568617ce5a93e8e6752d003c3`, [47960915250](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47960915250). Both completed success. Artifacts batch2-381-evidence and batch2-381-confirm. Qualification changes test-only; production predicate unchanged. No qualification workflows in publication.
- Actual guard path, 2048 calls per arm, 96 exact ABBA/BAAB arms. Same SeqCst word loads; empty/missing-piece/word boundaries, dirty last block and remapped alias exact. Normal/diagnostics check passed.

| Clean blocks | Before ns/call | After ns/call | Paired delta | Wins |
|---|---:|---:|---:|---:|
| 2 | 42.285 | 40.894 | -3.26% | 8/8 |
| 64 | 72.327 | 41.626 | -42.21% | 8/8 |
| 256 | 167.078 | 45.654 | -72.49% | 8/8 |

Dirty 2/64/256 paired deltas -0.146%, -2.842%, -9.466%. Remap +0.159%, -0.255%, +0.584%; initial 256-remap positive exceeded A/A median abs 0.452%, so independently confirmed with 64 fresh ABBA/BAAB blocks (32 actual guard calls per arm, plus matched A/A blocks). Confirmed baseline 370965.625 ns, candidate 370932.813 ns, paired median -0.0935%, A/A median abs 0.5590%, 36/64 wins; first/second halves -0.0524%/-0.1036%, ABBA/BAAB -0.2630%/+0.1339%. Exact all arms, no established remap regression. Initial positive disclosed, not erased. Independent from #580 despite shared watch.rs; recheck overlapping changes and requalify material changes if either lands first. CPU-only, no FPS claim.

### #565 — perf(formats): reconstruct BC7 with packed BMI2 indices
- Tested live base `56f83d7a82ec77c785d439f53d381813538ea9ae`; source [92b0e13](https://github.com/tommiehansen/VIctory-xmem/commit/92b0e1345896a4397e09c1afa5ee805a432849d8), exactly one commit ahead/zero behind, only bcpack.rs and bcpack/bc7_fast.rs. Formatted delivery [3761ef0](https://github.com/tommiehansen/VIctory-xmem/commit/3761ef0cc5532545b02f09bb414ba66aa49e28e6) on dev/batch2-565-delivery-20261208; formatting only, blob matches completed rustfmt audit [47960360640](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47960360640). Timed source 92b0e13, not formatting SHA. Windows/ARM64 [47959896313](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47959896313) head edcab042beacaae5fdb0d6c6698fab83f5f5a6cf (workflow only difference).
- Attribution mandatory: SovietBearz0r [ReVIctory #55](https://github.com/ReTerryDavis/ReVIctory/pull/55), 09478adbb0557afeee874a2a79c42b79e7805f42; identical GPLv3 LICENSE blob f288702d2fa16d3cdf0035b15a9fcbc552cd88e7 at pinned refs. Preserve original module attribution and XMEM mode 4/5 rotation. Only BC7 packing delta; current scalar lane decoder unchanged, no historical AVX2 lane implementation imported. Opt-in VICTORY_BCPACK_FAST_BC7=1, conservative AVX2/SSE4.1/SSSE3/BMI2 gate, forced scalar precedence, ARM64 fallback. Windows default/packed/scalar dispatch 0/1/0, ARM64 0/0/0, exact bytes and truncated-stream behavior. Windows 55/0/9 and ARM64 52/0/8 pass/fail/ignored in both modes. Physical Ryzen 5 7500F CPU corroborates: 384 exact arms, 96/96 block wins, 12/12 workload gates, 16 unaffected pairs, 3 exact activation modes. Private CI mapping/evidence in private linux-ci worklog; do not expose private runner IDs/links/artifacts in upstream PR.

| Physical CPU | Records | Dictionary mode | Before ms | After ms | Paired delta |
|---|---:|---|---:|---:|---:|
| Pack | 72960 | false | 9.561 | 2.086 | -78.17% |
| Pack | 72960 | true | 7.729 | 1.693 | -78.24% |
| Decode | 16384 | false | 4.989 | 3.632 | -27.54% |
| Decode | 16384 | true | 4.998 | 3.647 | -26.58% |

Physical pack range -77.25..-78.79%; decode -22.70..-30.83%. Unaffected BC1 paired +1.11894%, A/A median abs 1.14931%, declared control PASS. Windows 96/96 block wins, pack -79.76..-80.43%, decode -27.77..-29.87%; 72960 pack dictionary true 14.791→2.894 ms, 16384 decode true 9.444→6.818 ms. Windows BC1 +0.097%, A/A 4.322%. All 285 shipped controls, both dictionary modes, history and dictionary-reference exactness, unused-code rejection. CPU benchmarks against new scalar main, not prior SIMD baseline, no GPU/FPS inference. No known established regression, retain opt-in. PR verifies current base, source scope, mergeability and final formatting/build before sequential publication. 

### #754 — perf(pipeline): reuse immutable shader digest in recorder (Dev batch 3 PASS)
Tested current base `56f83d7a82ec77c785d439f53d381813538ea9ae`; [source 09b8244](https://github.com/tommiehansen/VIctory-xmem/commit/09b8244aff828bfa04c4cd5f5509513f85205604), 1 commit / pipeline.rs and pipeline/known.rs only. [Windows CI 47962897612](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47962897612) head d24da4724ce4ee3d31ddcd400f1e890db5b5be62 (test-only and workflow changes); normal/diagnostics and 7/7 exact recorder tests PASS. 128 fresh pairs, all eight median gates passed. Warm 64 B 67.30→52.00 µs (-22.92%), 4 KiB 408.80→52.15 (-87.27%), 64 KiB 2674.20→60.05 (-97.76%), 1 MiB 41814.60→199.20 (-99.52%), repeated 64 KiB -59.52%; cold -17.93..-37.84%. Actual quad-mask empty-container digest, flush/walk/disk/retry exact; +32-byte digest payload per Windows Shader. [Complete frozen handoff table and caveats](https://github.com/tommiehansen/VIctory-xmem/blob/88e834569745297711fbd7dd632da852b5ab5050/DR-L-CONTINUATION-DEV-CHECKPOINT.md#754-final-qualification-pass). Preserve pending publication order; append #754, exclude CI workflow. Reverify live base and scope; CPU-only, no FPS claim.

## Issue #806 — compatibility fix, published (user-authorized)
[Issue #806](https://github.com/lobomfz/VIctory-xmem/issues/806): explicit built-in render scale crashes Series S at frame 0; unset boots per reporter. README and resolution.rs document this override for Series X, but run.rs lacked a profile guard. Source [780bad4a](https://github.com/tommiehansen/VIctory-xmem/commit/780bad4a0f101eb394fb8b50d91b72b2c10ff31c), fresh base f31bd1a5dbca386a3a3bb755f040b56abc4d49ac, one commit/two files. Before resolution patching and host initialization, ignore nonempty VICTORY_RENDER_SCALE on Series S for current process, use existing menu attention warning, retain saved config, leave Series X and other resolution/FSR switches unchanged. Tests cover unset/empty/whitespace, valid and invalid explicit values on both profiles. run.conf.default clarifies restriction. Test-only head 66cac6877f765046ff36ec58d53f37454355c09b; [Windows CI 47977271918](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47977271918) completed success; 4/4 Series S and 6/6 resolution-loader tests, normal/diagnostics checks passed. Exact live base and workflow-only CI delta verified. Published [#808](https://github.com/lobomfz/VIctory-xmem/pull/808), open, non-draft, mergeable confirmed, 1 commit / 2 files. No GPU timing required for this startup configuration guard; no gameplay or assets. Reporter confirmation needed to establish crash resolution; don't claim reproduced or fixed in title. This is a conservative compatibility fallback, not support for custom Series S scale. Do not close issue prematurely. No old PR reopening, no upstream writes from general chat.

## Dev Batch 5 — #779 qualified, READY FOR PR
Base f31bd1a5dbca386a3a3bb755f040b56abc4d49ac, source c7950fcb31dc7046d0c92ae5dd58d6afc67f0a12, qualification head 07a266e115fa9b45cc0fcb55b7feb2f34f3db89e, branch dev/batch5-779-query-20261208. [CI 47978453834](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47978453834) success, exact actual thin guest ABI, mixed overlap/bounds/sentinel/submission visibility, native occlusion interleaved with fallback exact. Adjacent batching restricted to null heap to preserve current native query implementation; direct per-range batching only after native resolve handling. 256 paired blocks x8 actual submissions, all eight record and total gates pass, A/A total medians -4.51..+3.03%. Prior singleton +0.57% total not reproduced with higher precision. CPU recording / WARP elapsed, no hardware or FPS claim. Per submission pooled record/total medians (µs), paired record/total reduction (%):

| Kind/count | Record before→after | Total before→after | Paired reduction record/total |
|---|---:|---:|---:|
| Occlusion/1 | 51.61→48.31 | 191.43→186.06 | 4.14/3.35 |
| Occlusion/8 | 57.58→49.20 | 198.71→190.04 | 14.33/4.95 |
| Occlusion/64 | 128.84→63.03 | 276.50→213.08 | 50.49/24.56 |
| Occlusion/256 | 392.33→120.66 | 572.82→299.62 | 69.67/47.89 |
| Binary/1 | 49.42→47.34 | 185.16→182.71 | 3.80/3.08 |
| Binary/8 | 57.46→49.37 | 193.61→185.84 | 12.34/3.04 |
| Binary/64 | 129.98→63.56 | 279.06→209.44 | 51.68/23.76 |
| Binary/256 | 389.68→121.55 | 567.93→299.34 | 68.92/46.88 |

Extract scoped host.rs/list.rs/list/thin.rs source; retain relevant tests as appropriate, exclude workflow. Query.rs qualification delta test-only. Verify live base, normal/diagnostics and delivery source equivalence before publication. PR sole publisher.
