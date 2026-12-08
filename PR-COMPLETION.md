# PR #1 — publication queue (2026-12-08)

**HWRT exclusion — mandatory:** Dev and Dev #2 must skip all HWRT-related historical PRs entirely, including direct HWRT dependencies and mixed candidates requiring HWRT changes. HWRT Stack independently owns selection, implementation, qualification and handoff of HWRT work. Do not assign HWRT entries to either Dev or count them toward their three-candidate batches. Coordinate publication with PR #1; no duplicate work.

Read [P0](https://github.com/tommiehansen/VIctory-xmem/blob/tracking/phases-8-10/DR-LI-UPSTREAM-CUTOVER-P0.md), [Lead](https://github.com/tommiehansen/VIctory-xmem/blob/tracking/phases-8-10/PHASES-8-10.md) and [PR format](https://github.com/tommiehansen/VIctory-xmem/blob/tracking/phases-8-10/PR-FORMAT.md). Max 16 KiB per active register. Sole PR publication owner; PR #2 stays stopped. Dev and Dev #2 each own 3 historical unmerged PRs at a time; they qualify separately against live new main using NEW synthetic benchmarks and hand off only qualified candidates. Do not duplicate their tests or start old work independently. Verify exact base/head, source scope, new synthetic benchmark evidence, correctness, activation, fallback and no known regressions; refresh base if needed and requalify material changes. Publish one new upstream PR at a time, never reopen old PRs. Verify actual mergeability. Use upstream conventional-commit title and four required headings. No game benchmarks, force pushes or upstream merges.

Active publication queue: #580 (Dev qualified; PR verification pending).

Published #715 → [#799](https://github.com/lobomfz/VIctory-xmem/pull/799), open, non-draft, mergeable confirmed. Fresh main `56f83d7a82ec77c785d439f53d381813538ea9ae`, head `1e3a50f8b81840ec3d1f5ac0c883b7942631563a`, exactly 1 commit / 1 file. Target base and qualified candidate blob identities verified; both CI jobs successful and extended logs inspected (24 paired first-fill wins, 96 unaffected samples, sparse exactness). Publication SHA not itself benchmarked; no material source change. No old PR reopened.

Published #703 → [#798](https://github.com/lobomfz/VIctory-xmem/pull/798), open, non-draft, mergeable confirmed. Fresh main `56f83d7a82ec77c785d439f53d381813538ea9ae`, head `a255f94657a91d5f5320381e5e918b6fa670dfc7`, exactly 1 commit / 1 file. Target base and qualified candidate blob identities verified; both CI jobs successful and extended log inspected. Publication SHA not itself benchmarked; no material source change. No old PR reopened.

## Dev batch 1 — qualified #703/#715 (2026-12-08)

Sequential handoff to PR #1: #703, then #715 (independent). Both use tested base `b2c61bcc49fdd8c687300132c1274f8cd0d06b9e`. Live upstream now `56f83d7a82ec77c785d439f53d381813538ea9ae`: three commits, benchmark reporting/docs/loader/script changes and queue draw-count observation; target production files, host.rs and Cargo.lock byte-identical. No material overlap with measured host methods. PR must refresh base and verify mergeability, requalify material changes; do not claim new SHA was tested. Do not import qualification workflows. No physical GPU timing required for these CPU-only optimizations.

### #703 — perf(gpu): avoid redundant CPU snapshots for placed scratch uploads
- Source: [3e136910](https://github.com/tommiehansen/VIctory-xmem/commit/3e136910baca942dc5d444141442abe96664bf04), single fresh-base commit, only crates/victory-gpu/src/host/place.rs.
- Extended test head `df599be5763faf559bdaf2a0cdaa43c0c6ae2dce`, branch `dev/batch1-703-20261208`; [initial CI 47955053757](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47955053757), [extended CI 47956040385](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47956040385), artifact batch1-703-evidence. Actual production method identical across both.
- Direct copy into owned scratch only for GPU-only/flight-blocked landing. Preserve title placement path, sparse zero-fill, return bytes, no-scratch and recording ownership. All exact tests and placement regression passed. Normal/diagnostics checks passed.

| CPU prepare | Baseline µs | Candidate µs | Paired delta | Wins |
|---|---:|---:|---:|---:|
| 64 KiB | 3.450 | 1.323 | -61.43% | 8/8 |
| 128 KiB | 12.882 | 6.972 | -45.94% | 8/8 |

Independent initial run: -59.90%, -37.93%, 16/16 wins. Extended fallback (16 pairs per arm) paired deltas -0.114%, +0.340%, -2.359%, +0.447% (64/128 KiB without/with scratch). Positive deltas smaller than corresponding A/A median absolute variation 3.048% and 1.721%; no established regression, not strict all-negative timing. All fallback bytes/returns exact.

### #715 — perf(gpu): eliminate intermediate transfers for initial shadow fills
- Source: [bd3e6b44](https://github.com/tommiehansen/VIctory-xmem/commit/bd3e6b4479a16e7ee0c01b664f70790e1aea2b2f), single fresh-base commit, only crates/victory-gpu/src/shadow.rs.
- Extended test head `a080d5ade76c5e4567d6432050df7873613dbf0d`, branch `dev/batch1-715-20261208`; [initial CI 47955060077](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47955060077), [extended CI 47956049091](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47956049091), artifact batch1-715-evidence. Production method identical across both.
- Direct initial unknown-page copy into held shadow; preserve current upstream word_runs, page/dirty publication order and known-write semantics. Exact sparse 196572 bytes, known GPU-store preservation, unchanged/mutated known and direct-copy arms; all checks passed.

| CPU Shadow::take | Baseline µs | Candidate µs | Paired delta | Wins |
|---|---:|---:|---:|---:|
| 128 KiB | 7.100 | 3.500 | -50.70% | 8/8 |
| 1 MiB | 63.000 | 49.450 | -19.98% | 8/8 |
| 8 MiB | 374.300 | 302.000 | -24.62% | 8/8 |

Independent initial run: -47.62%, -37.67%, -20.44%, 24/24 wins. Unaffected 6 arms ×16 pairs: -1.672%, -1.372%, -0.350%, +0.0068%, -0.431%, -0.518%; positive delta below corresponding A/A median absolute variation 2.046%. No established regression. All exact bytes and dirty ranges passed.

Both tables use separate sample medians, percentage median of paired ratios; no game/FPS or physical GPU speed claim. See [Dev checkpoint](https://github.com/tommiehansen/VIctory-xmem/blob/tracking/phases-8-10/DR-L-CONTINUATION-DEV-CHECKPOINT.md). #795 rejected and excluded from publication.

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
