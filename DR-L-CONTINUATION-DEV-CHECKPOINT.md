# Dev — batch 2 (2026-12-08)

**HWRT exclusion — mandatory:** Dev and Dev #2 must skip all HWRT-related historical PRs entirely, including direct HWRT dependencies and mixed candidates requiring HWRT changes. HWRT Stack independently owns selection, implementation, qualification and handoff of HWRT work. Do not assign HWRT entries to either Dev or count them toward their three-candidate batches. Coordinate publication with PR #1; no duplicate work.

Read [P0](https://github.com/tommiehansen/VIctory-xmem/blob/tracking/phases-8-10/DR-LI-UPSTREAM-CUTOVER-P0.md) and [PR format](https://github.com/tommiehansen/VIctory-xmem/blob/tracking/phases-8-10/PR-FORMAT.md). Max 16 KiB per active register. Only the three assigned historical PRs; no other old queues. Each is a separate fresh branch from exact live upstream main (observed 56f83d7a82ec77c785d439f53d381813538ea9ae; refresh before branching). Check if implementation already exists or is obsolete before porting. Extract only its scoped beneficial delta; no old ancestry merge. Each PR requires NEW synthetic benchmarks on the new base (baseline/candidate pinned, paired absolute and percent timing, exact production activation/correctness, fallback, unaffected cases and no known regression). Old results are not qualification. Physical RX 9060 XT 16 GB where GPU-sensitive; CPU/compiler tests for CPU-only work. No game tests or FPS extrapolation. Distinct scopes and branches; coordinate overlapping files, no cross-candidate dependencies unless explicitly approved. Three candidates per Dev per batch, individually evaluated; parallel independent work allowed, private CI max one active plus one waiting per owner. Report PASS / REJECT / ALREADY PRESENT / BLOCKED with evidence. Hand off only qualified candidates to sole PR #1 with exact base/head, CI links, benchmark table and source delta; PR verifies and creates NEW upstream PR, never reopens old PR. Dev does not publish. No fourth candidate until Lead assigns next batch; no force pushes or upstream merges.

| Old PR | Scope | Historical head | Required NEW tests | Status |
|---|---|---|---|---|
| [#580](https://github.com/lobomfz/VIctory-xmem/pull/580) | Placeholder classification cache | `de8eeb5ef7083d6d7dad57755ef435456f927f51` | Actual Windows VirtualQuery/guard path, ordered and fragmented runs, allocation boundaries, failed queries, exact held/absent classifications; paired timing and syscall counts. | PASS; handed off to PR #1 |
| [#381](https://github.com/lobomfz/VIctory-xmem/pull/381) | Word-mask clean guard predicate | `628694f5f22b78aa0cdebb4342be27452703c955` | Actual guard calls, 2/64/256 blocks, dirty and remapped aliases, empty and word boundaries, unchanged cases, paired CPU timing. Independent from #580. | initial exact PASS; 256 remap confirmation pending |
| [#565](https://github.com/lobomfz/VIctory-xmem/pull/565) | Packed BMI2 BC7 reconstruction | `11197f46d6d15f407913e741d10f58c41001483c` | Exact BC7 bytes including mode 4/5 rotation, dictionary and no-dictionary, AVX2/BMI2 activation, forced scalar/default-off/ARM64 fallback, paired full decode and packing on supported x86 CPU. Credit ReVIctory #55 and verify license. Extract only bcpack delta. | Windows and ARM64 PASS; private CPU pending |

#580 and #381 share watch.rs; keep separate candidate branches and coordinate PR publication/requalification if either merges first. #565 historical PR diff includes unrelated ancestry: never import it; only extract scoped BC7 source and tests, no HWRT. Do not retry #795. Dev #2 remains on its own batch 1.

## Dev batch 1 — complete
- #703 PASS: CPU preparation -45.94..-61.43%, CI [47956040385](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47956040385), source 3e136910; handed off.
- #715 PASS: CPU Shadow::take -19.98..-50.70%, CI [47956049091](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47956049091), source bd3e6b44; handed off.
- #795 REJECT: 59/96 physical timing gates; GPU -13.33..-43.01% but recording/total regressions; Windows correctness CI [47955133750](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47955133750) success. No publication or equivalent retry.
- Lead verified all three Windows jobs successful and [PR queue](https://github.com/tommiehansen/VIctory-xmem/blob/tracking/pr-completion/PR-COMPLETION.md) contains both passes. PR final publication review pending. [Frozen detailed Dev batch 1 evidence](https://github.com/tommiehansen/VIctory-xmem/blob/0e00f400ba54946757438fd691753dbc47b02e95/DR-L-CONTINUATION-DEV-CHECKPOINT.md).

## Batch 2 fresh-base extraction and qualification
Base `56f83d7a82ec77c785d439f53d381813538ea9ae`, no old ancestry. Historical scope absent from base. #580/#381 independent watch.rs branches.
| PR | Source | Qualification head | Windows/native CI |
|---|---|---|---|
| #580 | `3320de53665295bd5a1770e1c861438e91b8db2e` | `63e1214199bdab4e34fc1a287d309c427982bd11` | [47959530036](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47959530036) |
| #381 | `2700917efb9a32dd7a313b57f0a5b04ab747a923` | `8bd17e9d1fc552fd3490618e673ec5733f127db7` | [47959588791](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47959588791) |
| #565 | `92b0e1345896a4397e09c1afa5ee805a432849d8` | `edcab042beacaae5fdb0d6c6698fab83f5f5a6cf` | [47959896313](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47959896313) |
#580 actual protect_mapped baseline/candidate, real ordered 512-block, fragmented 48 windows, singleton, ordinary reservation, mixed private replacement, exact absent/held/protected/clean sets, actual query counts, failed query bound, 80 paired samples plus A/A. #381 original clean 2/64/256 guard calls (96 arms) and additional dirty/remap timing (96 pairs plus A/A), word/empty boundaries. #565 only bcpack.rs and bcpack/bc7_fast.rs (original module blob 49a99314bc8add410c45cc223879a1d128c50761). Attribution SovietBearz0r, [ReVIctory #55](https://github.com/ReTerryDavis/ReVIctory/pull/55), exact 09478adbb0557afeee874a2a79c42b79e7805f42; LICENSE at both pinned refs identical GPLv3 blob f288702d2fa16d3cdf0035b15a9fcbc552cd88e7. Current upstream has scalar lane/reconstruction, no prior AVX2 lanes; only packed reconstruction extracted, conservative AVX2/SSE4.1/SSSE3/BMI2 admission, opt-in and forced-scalar/default/ARM fallback. 96 ABBA/BAAB BC7 blocks across 12 pack/full decode cases with both dictionary modes and 285 controls, exact unchanged BC1 timing/A/A. Native CPU/Windows/ARM64 checks pending. No handoff yet. No upstream writes.

## #565 completed hosted evidence
Windows 55 passed/0 failed/9 ignored both default and enabled; ARM64 52/0/8 both modes. Actual public dispatch default/packed/scalar on x86 0/1/0, ARM64 0/0/0, all exact including truncated-stream result. All 96 ABBA/BAAB blocks won (384 timed arms); all 12 target workload medians negative.
| Windows CPU | Records | Dictionary mode | Before ms | After ms | Paired delta |
|---|---:|---|---:|---:|---:|
| Pack | 72960 | false | 14.852 | 2.978 | -80.21% |
| Pack | 72960 | true | 14.791 | 2.894 | -80.43% |
| Decode | 16384 | false | 9.651 | 6.874 | -28.81% |
| Decode | 16384 | true | 9.444 | 6.818 | -27.77% |
Pack range -79.76..-80.43%; decode -27.77..-29.87%. Unaffected BC1 paired +0.097%, A/A median absolute 4.322%. Actual current-main scalar lane decoder unchanged, not prior SIMD baseline. Source format audit [47960360640](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47960360640) succeeded after rustfmt; exact formatted blob c6148b7bae081c097405c90f399ecf6a276acc41 matches CI diff. Optional formatting-only source `3761ef0cc5532545b02f09bb414ba66aa49e28e6`, clean branch dev/batch2-565-delivery-20261208; timed source remains 92b0e134. Private CPU outstanding. All three source commits exactly one ahead/zero behind tested base, no old ancestry. No handoff yet.

## #580 final PASS / handoff
Windows 47959530036 success, debug/release split/private boundary and failed query exact; normal HLE and diagnostics checks. 80 actual protect_mapped paired samples, exact absent/held/protected/clean sets. Pooled median us, paired percentage and query counts:
- Ordered 512: 170.300→12.700 (-92.43%), 512→1 calls, 16/16 wins.
- Fragmented 180 blocks/48 reservations: 94.250→61.600 (-33.96%), 180→48, 16/16.
- Ordinary 64: 18.750→3.450 (-81.55%), 64→1, 16/16.
- Mixed 25/private replacement: 13.650→6.400 (-53.67%), 24→2, 15/16.
- Singleton 1.550→1.500 (paired 0.00%), 1→1; no known regression.
Artifact batch2-580-evidence. Handoff recorded in PR #1 register commit 4bbd0b45dca7863f385482ec302e957c9e37f062. Live main still 56f83d7a; no upstream publication by Dev.
## #381 initial evidence, remap confirmation pending
Windows 47959588791 success: 96 clean arms exact; 24/24 paired blocks won. 2 blocks 42.285→40.894 ns (-3.26%), 64 blocks 72.327→41.626 ns (-42.21%), 256 blocks 167.078→45.654 ns (-72.49%). Boundary/empty and dirty/alias/remap oracles passed. 96 paired dirty/remap tests: dirty 2/64/256 -0.146%, -2.842%, -9.466%; remap +0.159%, -0.255%, +0.584%. 256 remap A/A median absolute variation 0.452%, so positive median not waived. Independent test-only head ba6c691c6acec4f568617ce5a93e8e6752d003c3, [CI 47960915250](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47960915250), 64 ABBA/BAAB and A/A blocks actual 256-remap guard (32 calls per arm) to confirm. Production unchanged. No handoff yet. #565 private CPU still queued; Windows/ARM64 and format audit completed. No HWRT or #795 retry.
