# HWRT current-main reconciliation — 2026-12-07
Upstream exact main b76b876d72e983e3dd43fec41704d6baf24dfe7d; old base 8c4e6633098326b94873f86140974306824b0cce. 37 commits, 22 files. Private integration a2be8e107b7435b8632142f7c97bebc293091fe1 includes all upstream changes; qualified source-only PR candidates below each retain original public head as first parent, main as second parent. Every compare against original head contains exactly the same 22 upstream paths; no HWRT-specific code files replaced. Shared shader lower blob 847780183acbbe113ea6bf2bd0f7467fd0bcd711 reconciles cascade flag through ray-query and software fallback. Host and docs variants applied individually, exact patch contexts. No force pushes, no upstream merges.

| PR | Original public head | Private source-only candidate |
|---|---|---|
| #691 | cc2c7fd3a65d69f25dbfef71908c493e299fcd16 | 5f3cc3fc07c323d6da09b72cce02f98a3709e799 |
| #429 | 8afe8afa07f1965c52bfe3fef7e5b9a91442a120 | 99b5117d248f91f90ff60ec25e9e783fd54f7271 |
| #452 | 515fc8c26faaa0eadf1eae44315d0cb92000bf9f | cfff205c3dfe698858239c83365dafda366a36bb |
| #602 | 76bdb8db49ceedbf94498aabf4c3572dac92f752 | 2f85f819b133f5cb1e7c1e5384abe1a822d57611 |
| #595 | 7c0d123490ea53a0d79f5c96563165bc79f09b37 | 10e2234c66d4cb11be396583fc49032fc491e0af |
| #633 | dc54a90cb2baa3d5d95766ca30d742dba7cb6fde | 54fbf33360cb8c848df43dde8710a7827293ab77 |
| #634 | 6f66a7fcae4bd74585477a00cc7ab700a90e6971 | 4e37320d42c9a25d73fd6e68633ad3988e738a92 |
| #713 | 35df57d42311ccc45997ebbb60230ce16353a997 | 8fb91b12d72941ed1f48ab5f4dbf178f14411a72 |
| #714 | 75104b9d601963c3576554dc4291ec433b9439f3 | 8afb14f01c276f71c70bcd058cc9a0299e6a3077 |
| #756 | 9edf6b104b5a13386aa91f3123bf7e25d6cc5644 | a0f8f57d70da40e33c38eedfef07440a69fc804f |

Candidate refs hwrt/reconcile-<PR>-b76b876d. Audit branch hwrt/reconcile-audit-b76b876d, workflow-only commit 77bf5ad1323c2b05376403ce73cb8360f7fcf600; 10 independent Windows jobs, max parallel 3; exact source checkout, workspace all-targets, scoped exact tests, relevant original timing gates with completeness checks. #691/#429 source reconciliation correctness only, existing timing evidence remains scoped to original source; do not claim new timing result for these. Other eight have paired timing gates, positive A/B FAIL, A/A reported separately. Audit CI47905233870 failed 10/10 at workspace all-targets before scoped tests, common upstream E0603. Exact workflow pin 77bf5ad1. Inspect each job independently; only publish qualified head via fast-forward after checking live public pin and main. Preserve dependency order; if upstream moves, re-evaluate. No public modifications yet.

Integrated CI registered after delay: 47902712702 (8758df4e), 47903436272 (eb373173 strict gates), 47904092400 (a2be8e10 current main, strict gates plus all-targets and shader suite). CI47902712702 success, CI47903436272 failure, CI47904092400 failure (common bench error, one shader test, timing gates). Do not trigger equivalent extra integrated runs. Current regressions remain unresolved until measured. 

## Common blocker handoff to Lead/PR
[Exact failure evidence](archive/2026-12-07/HWRT-CI47904092400.md). Upstream main unchanged b76b876d. guard_runs.rs invokes private ir::build; both files byte-identical upstream and integrated. Isolated upstream candidate e4026468abe03a819c21e51eed57449e1090a44c exposes existing function with doc-hidden visibility only; CI47908100190 completed: workspace all-targets PASSED; exact descriptor WARP test FAILED on clean upstream before HWRT integration (compute_pipeline E_INVALIDARG at waterfall_tests.rs:128). Confirms independent upstream blocker; see [completed evidence](archive/2026-12-07/HWRT-CI47905597316.md). Shared shader ownership coordination required before publishing common fix. Do not retry ten jobs until common blocker qualified; no public changes, no gate relaxation. Refit parser must check actual 8/24 counts where applicable.
