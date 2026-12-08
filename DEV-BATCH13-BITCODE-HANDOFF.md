# Dev Batch 13 — 454f72e + 526d816 PASS

Issue [#847](https://github.com/lobomfz/VIctory-xmem/issues/847). PR #1 sole publisher. Current upstream main verified f31bd1a5dbca386a3a3bb755f040b56abc4d49ac, exact independent candidate [7157578d](https://github.com/tommiehansen/VIctory-xmem/commit/7157578d21b8f4425f626d0296fc14e1f43765d4), one production commit/file: crates/victory-shader/src/emit/bitcode/opt.rs. Restore allocation/hash optimization and dependent expression trail assertions together. Preserve current FIXED load classification, flag and test, raw SRV region isolation, operand exact matching, collision chain deletion, tracked clear/growth, nonraw region-agnostic removal and debug invalid trail assertions. No stale ancestry, workflow, runtime or ABI changes. Suggested title: perf(shader): reduce bitcode optimization allocations and hashing.

## Synthetic Benchmarks
Physical CPU AMD Ryzen 5 7500F, RX 9060 XT 16 GB (not used for CPU timing), 32 GB DDR5-6400, Bazzite Linux container Ubuntu 26.04, Rust 1.98.1. Independent pinned A/B processes, eight ABBA/BAAB blocks per workload, matched A/A. Paired median elapsed changes:
| Workload | Median time delta | Paired blocks |
|---|---:|---:|
| Bitcode all passes | -52.97% | 8/8 nonregressing |
| Bitcode reuse | -64.15% | 8/8 |
| Bitcode fold/facts | -31.02% | 8/8 |
| Full synthetic GFX10 arithmetic lowering | -18.64% | 8/8 |
| Full synthetic GFX10 branching lowering | -12.08% | 8/8 |
| Full synthetic GFX10 small programs | -9.20% | 8/8 |

Physical CPU evidence: optimizer job147555279224 run48088463277 and full lowering run48090082664, raw paired logs, source blobs and compiler metadata. Both CI correctness/execution/performance PASS. 64 byte-identical complete probe outputs in each job, independently compiled debug/release baseline 299/299 passed, candidate 302/300 passed, original 2 ignored; two negative debug should-panic invalid trail checks pass. Added collision/LIFO/region/growth tests, original FIXED test exact. Full lowering covers IR, structural analysis, resources, IO and DXIL emission, synthetic compute bodies only, not game/title corpus. Do not expose private CI repository identifiers or private infrastructure details in upstream PR; reproduce aggregate results and public-safe methodology.

Public [WARP run48091837414](https://github.com/tommiehansen/VIctory-xmem/actions/runs/48091837414/job/147567258674): success, both independently compiled base/candidate execute five selected exact shader tests plus actual WARP device proof per arm (12/12 total). Microsoft Basic Render Driver verified; no physical GPU claim. Branch join, signed/unsigned bitfield extraction, scalar64, quad masks and global subdword raw loads. Eight raw-load variants per WARP arm = 384 lane results per arm; duplicate hardware request actually resolves to same software adapter, not independent hardware. No skipped selected tests. Earlier exporter failed fixture's unconditional wave32 assertion before selected tests, corrected to report capability; exact execution retained. Not blanket Windows test-suite PASS.

No GPU elapsed/FPS claim. Actual CPU translation reduction qualifies as compiler work. PR #1 recheck live main, exact scoped diff and regression gates, use four required headings and original provenance. Do not reopen old PRs or publish private CI links.
