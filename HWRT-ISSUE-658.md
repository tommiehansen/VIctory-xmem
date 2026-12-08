# HWRT Stack — fresh-base consolidation (2026-12-08)

Read [P0 reset](DR-LI-UPSTREAM-CUTOVER-P0.md) and [PR format](PR-FORMAT.md). User explicitly authorizes independent HWRT consolidation and sequential testing of historical PRs, **no upstream publication**. All old PRs stay closed; retain history. Exclusive scope, coordinate future delivery with sole PR #1. Max 16 KiB, no old queue resurrection.

## Delivery structure (target <=4 new PRs, qualification first)

| Proposed conventional title | Historical own PRs | Scope |
|---|---|---|
| feat(hwrt): consolidate native ray tracing foundation | #691 plus necessary original stages 2–7 | Shader lift and host structures; only once parity/runtime activation proven |
| perf(hwrt): bound and reuse acceleration structure memory | #429, #452, #713, #714 | Exact invalidation/remap snapshots, bounded upload ownership and lean free lifetime |
| perf(hwrt): accelerate geometry preparation and refits | #595, #602, #756 | Exact Quant24, layout and meshlet decoding |
| perf(hwrt): batch independent build and sanitation work | #633, #634 | Scratch and compacted-size batching; sanitation ONLY if regression-free |

Each historical feature is tested independently before grouping; rerun cumulative exact correctness, ownership, fallback, unaffected-path and paired performance gates against prior consolidated group. Groups may shrink if rejected/already present, never import an unqualified optimization. No gameplay/assets/FPS extrapolation. #342/#468 remain other-author upstream PRs; no edits; original LOCKhart07 handover/source credit plus dyshay attribution. Historical unmerged #223/#224/#225/#242 are additional older experiments in draw/waits, lazy residency, card kernels and heat hints: source-equivalence/safety review before any extraction. Coordinate mixed residency with Semantic GPU Memory. No automatic import. Historical merged #218/#219/#227/#240/#309 outside unmerged program.

## Current fresh source pins

Exact live upstream b2c61bcc49fdd8c687300132c1274f8cd0d06b9e. No old history merged, one-parent commits. Fork only.
- #691 isolated: hwrt/reset-691-rayquery-b2c61bcc, a8c64e9e955ff66f8b2b05f916d8e14b7f872387, tree 7f40c37b76fb3aed3024edd0e5041f1e6a6b5903. Exact 14 changed blobs verified vs prior reconciliation; none of those base paths changed since cutover. 
- Common Foundation: hwrt/reset-foundation-b2c61bcc, c7c61b1b6ffc5475079d1ae5cbc38c155dfebd8e, tree 8e3ec4f7f86d1dcd64f22e6e11de4272fe4841e2, child of #691. 34 total files vs exact main. Shared host layer verified between independent #429/#756 historical reconciliations; only common blobs, original unoptimized hwrt.rs from stage-7 621120b747ee8f38096460686184a9b060baea63 blob e2a5330bd8caf4209bfb759198e74667a1f0d012; retain improved #691 rayquery. No #429 freed.rs, no #756 decoder. Exact 63-line HWRT config insertion into current run.conf.default preserving all new upstream defaults. Not qualified yet; original foundation full native correctness/physical proof outstanding.
- #429 isolated: hwrt/reset-429-invalidation-b2c61bcc, ff217fed2b1b5beb4d97a9a4c2b1bdb55d059397, tree 3cea66f999d73cb242f48275abf50b4bb42c84c5, child of common foundation. Exactly three feature files, same original 175 additions/70 deletions in hwrt.rs, 1316 new freed.rs lines and xmem.rs one-line wrapper. No unrelated optimization.

## Current qualification

#691 CPU analysis: separate independently compiled release baseline 299 passed/2 ignored, candidate 307 passed/4 ignored, zero failures. Native Ryzen 5 7500F; 12/12 paired analysis medians nonpositive (-99.321%..-4.001%) in complete raw evidence; first run debug cache alias invalidated that debug evidence, second run validator used wrong Linux module namespace (technical error, not candidate regression). Corrected isolated rerun completed: technical/correctness/performance PASS, baseline 299 and candidate 307 release shader tests, four exact Linux rayquery test identities, 12/12 paired analysis medians improved (-99.311%..-4.449%). Separate revision-specific target dirs; exact tests and strict gates unchanged. CPU analysis gate passed, not final runtime qualification. Scope is translation analysis, NOT physical ray traversal or full host activation. All private CI IDs and raw provenance recorded only privately. #429 native Standard fixture (exact source and pinned original fixture, 18 native tests, 8 ABBA/BAAB, 13 affected timing gates and three identical gate controls) submitted; full production Windows/D3D12 lifetime qualification still required. One active plus one waiting at most.

Future PR format: English, lowercase conventional title, headings exactly Why / What changes / Synthetic Benchmarks / Why this should be merged, then details; absolute before/after, paired %, units, hardware and measured scope; source attribution with reference, no private runner metadata, no upstream game template compliance claim. Keep user publication hold until explicit release.

Next: process actual private CI conclusions, then finish #429 and individually #452/#714/#713/#602/#595/#756/#633/#634 and older experimental source audit. Keep historical #634 physical regression negative evidence; do not combine rejected fusion with qualified wave work. Full foundation WARP correctness and physical native representative testing before any consolidation acceptance.

## #429 fresh qualification result
Native CPU Standard completed on ff217fed: 18/18 native tests, 7680 samples, 16 stable digests; 10/13 changed-workload gates passed. Paired medians: invalidation 2.8429395 to 0.158689 ms (-94.447%); dense middle -99.796%; dense -99.760%; sparse -79.086%. Rejected: iteration +1.539%, scattered churn +0.289%, phased churn +0.121%. All three unchanged gate controls nonpositive (-1.409%..-0.105%). No gate relaxation; no publication or consolidation acceptance. Diagnose and resolve before accepting #429. Full production qualification outstanding.

## #429 regression correction (current upstream 56f83d7a)

Main advanced to 56f83d7a82ec77c785d439f53d381813538ea9ae. Re-extracted 34-file common foundation as da04bcd2fa5154f16f801b3c6b84ec31261ca9b5 (single parent current main), preserving upstream queue benchmark counter and exact HWRT reporting insertion. Original three-file #429 delta control 8b2bfa274d5401de6b62a1c3f391bbd56e0b7e02. Regression candidate 64e5045ddff8cafa134d588d12fbe3bddfe57760, fork branch hwrt/reset-429-regression-56f83d7a. Incremental diff only freed.rs (+75/-18).
- Prior iteration positive all 8 blocks (+0.630..+2.141%); dispersed/phased churn uses identical flat table type after sampling, very small mixed-sign deltas. Do not waive. Try existing seeded integer hash in indexed dispersed registries (ordinary off-path and overflow tables unchanged); internal iterator traversal on nonempty partitions. One additional exact composite-key mutation/removal/range/visit test. Hypotheses, not yet proven.
- Private qualification submitted: 4 ABBA/BAAB series each 8 blocks, 30,720 samples, 16 exact digests; original 18 and candidate 19 native tests. Same 13 strict original gates, additional 13 against previous disabled binary, report incremental/disabled comparisons and unchanged gate controls. Separate builds; no production lifetime/D3D12 qualification claim. Retain all negative results; reject any demonstrated regression before consolidation. No upstream writes.
