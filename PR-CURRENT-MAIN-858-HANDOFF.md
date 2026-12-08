# PR #1 — Dev2 conflict remediation

Current upstream main 12b7860fdc93180db8d6e084815f3744bb2b7e57; [PR audit](https://github.com/tommiehansen/VIctory-xmem/blob/tracking/pr-completion/MAIN-ADVANCE-12B7860F-PR-AUDIT.md). #858 has a merge conflict. Reconcile only the qualified sample coverage correction against current main, preserve new direct V#/T# ABI, cache mode, lowering and fallback behavior; fresh exact correctness and relevant independent timing on the new runtime/compiler. No duplicate external scope, force push, upstream merge or unqualified publication. Hand off qualified exact source to PR #1. #663/#601 remain held per Lead. Existing DEV2-BATCH13-STATUS.md exceeds 16KiB; preserve historical evidence and compact before additional updates.
## Current qualification checkpoint
- Production pin 90b4e483a64cd683b3fd75444a6688d912113d6a, exact current main 12b7860f, eight files; zero behind. Do not promote historical source.
- Fixture 09e00ed8571e1e8d80880c86080c678e7e422c91: 392 direct/replay, 60 uniform, 392 indirect/replay, 240 translated and three refusal checks observed before selector test selection failure. Corrected Windows exporter [48156287636](https://github.com/tommiehansen/VIctory-xmem/actions/runs/48156287636) uses unique exact name from candidate binary; final status pending.
- New test-only native fixture [8534aa3e](https://github.com/tommiehansen/VIctory-xmem/commit/8534aa3eef3085ff69b67cd9149426b3fde075df) requires explicit physical AMD RX 9060 XT on all three production draw tests and native translated-shader case when DEV2_858_NATIVE is set. WARP remains default for the translated case. Not yet compiled or executed. Next: verify SDK/DXC input identity and compile native fixture, then qualify physical exactness and independent timing on the approved current runtime. No upstream writes.
- #601 cache declaration and required executable checks prepared privately, not queued ahead of #858. Reuse exact already-approved exporter; verify actual source cache hit/miss and dependency receipts before interpretation. No candidate performance or activation claim.

## Current P0 continuation
- Live upstream main remains 12b7860f; #858 still open/conflicting on its historical head. Reconciled production pin 90b4e483 stays unchanged. All 187 open upstream PRs paginated (100+87+0); no additional sample-coverage title/body claimant identified. Do not duplicate external work.
- Corrected [Windows run 48156287636](https://github.com/tommiehansen/VIctory-xmem/actions/runs/48156287636) fully PASS: 844 render/replay, 240 translated, three unsupported refusal controls, actual selector test draw::record_hash_tests::quad_mask_classifies_whole_zero_and_partial_quads, diagnostics check. 83 compiler cache hits / 44 misses (65.35%). Not physical evidence or new paired timing.
- New test-only revision [b9042e3e](https://github.com/tommiehansen/VIctory-xmem/commit/b9042e3e224907a9e313b50becdd6aeadba7dba9) retains production pin, explicit AMD hardware identity, and exports five source-keyed compiled DXIL fixtures for exact native replay; nine fixture uses. No SDK executable redistribution. Fresh [Windows producer 48158985224](https://github.com/tommiehansen/VIctory-xmem/actions/runs/48158985224) active, cache restoration passed. Physical current-runtime harness prepared privately but NOT queued; requires successful producer and exact approved manifest. Native tests use separate processes to preserve static cache isolation; shared pinned D3D12 runtime and persistent Wine server, exact source and fixture hashes, explicit AMD adapter, all original sample counts. No timing claims from correctness-only run.
- User reiterates: #858 and all assigned merge-conflict remediation before other work; ALG-S5 newly assigned but deferred with other ALG work. No unrelated queue admission. Remaining gates: native correctness, relevant independent CPU timing/no regression, then sole PR #1 handoff. No upstream writes.

## Qualification admitted
- [WARP producer 48158985224](https://github.com/tommiehansen/VIctory-xmem/actions/runs/48158985224) PASS: 1,084 exact cases plus three refusal controls, selector and diagnostics compile; all five source-keyed DXIL inputs exported, nine fixture uses, 65.35% compiler cache hits. Exact producer/source manifest and artifact approved for physical RX 9060 XT correctness; request queued on current patched runtime, no performance claim yet.
- [Independent selector A/B and A/A 48161240623](https://github.com/tommiehansen/VIctory-xmem/actions/runs/48161240623) started: exact current base 12b7860f versus production candidate 90b4e483; actual State::quad_pipeline, original nine workloads and eight AB/AA blocks, exact pointer oracle. Prior timing numbers remain historical. Both gates must complete before PR #1 promotion. No upstream writes.

## Physical correctness — PASS
Current-main native run 48160932501 completed: technical/correctness PASS, 844 direct/uniform/indirect render/replay, 240 independently translated cases, three unsupported refusal controls, all nine DXIL fixture uses, all five source-keyed shaders verified; explicit AMD RX 9060 XT adapter in all four test paths. Physical hardware Ryzen 5 7500F / RX 9060 XT 16 GB / 32GB DDR5-6400 / Bazzite / patched RADV Mesa26.3.1 compiler 5906d27644569075, current vkd3d. Image cache reused (260ms build), exact source cache miss 1873ms, 17.142s workload. No GPU timing claim, performance not requested in native run. Independent current-main selector A/B and A/A 48161240623 remains the final pending gate. Production pin unchanged 90b4e483; sole PR #1 promotion only after remaining gate. User permits other work during CI.

## FINAL current-main qualification — PASS / ready for PR #1 replacement
Live main 12b7860fdc93180db8d6e084815f3744bb2b7e57; exact shipping commit 90b4e483a64cd683b3fd75444a6688d912113d6a (one commit ahead, zero behind; eight scoped files), separate test fixture b9042e3e. WARP and physical RX9060 XT each 1084/1084 exact +3/3 refusals; independent [CPU controls 48161240623](https://github.com/tommiehansen/VIctory-xmem/actions/runs/48161240623) SUCCESS, B9_WHOLE_STRICT_PASS True, all 72/72 paired wins; max |A/A median| 3.01%, cache 77.05%. Actual production selector timings (ns/op pooled medians; paired deltas):

| Samples / path | Before | After | Paired time delta |
|---|---:|---:|---:|
| 1x no mask | 2.106775 | 1.119975 | -48.38% |
| 1x cached whole | 2.634750 | 1.704388 | -35.30% |
| 1x reclassify | 4.539488 | 2.758413 | -39.19% |
| 4x no mask | 2.155925 | 1.195250 | -44.90% |
| 4x cached whole | 2.651288 | 1.729100 | -34.82% |
| 4x reclassify | 4.551913 | 2.760300 | -38.80% |
| 8x no mask | 2.094075 | 1.148900 | -45.55% |
| 8x cached whole | 2.640650 | 1.704138 | -35.53% |
| 8x reclassify | 4.546300 | 2.751450 | -39.51% |

**Dev2 qualification complete. PR #1: immediately deliver replacement of conflicting #858 using exact fresh pin above; verify live main, scoped source, actual GitHub mergeability and old-to-new mapping, preserve historical ref. User reiterates resolve all conflicts. No force-push, old-history merge or duplicate active publication. No GPU performance or title FPS claim; CPU timing on hosted Windows is not RX9060 XT timing. Physical correctness on Ryzen 5 7500F / RX9060 XT 16GB / 32GB DDR5-6400 / Bazzite / patched Mesa26.3.1 current vkd3d.**
