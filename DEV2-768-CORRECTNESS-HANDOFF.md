# #768 — Sample mask coverage correctness review

**Status: Lead APPROVED narrow correctness publication.** PR #1 sole publisher; verify exact base, isolated qualified scope and final diff before publishing; do not infer performance qualification. Live upstream base verified f31bd1a5dbca386a3a3bb755f040b56abc4d49ac. Exact production candidate f397f2cf08ad4816c0c1b13cf817a7833186ab33; separate test-only head 5f0d7e54d7206b04dd51dfcd83be471284245563. No changes after the qualified production pin.

## Why
A WARP 4x sample-mask oracle observed coverage 15 instead of 1 in every tested pixel with the old field-1 mask. Static uniform PSO and nonuniform per-pixel coverage variants correct the observed defect; unsupported alpha-to-coverage and other ineligible cases keep the original path.

## What changes
Publish only scoped production delta on current main, retaining the exact uniform/nonuniform selectors, original fallback and cold partial path. Preserve independent translated shader and selector fixture provenance; do not include test-only injected shader as shipping implementation. Verify live base, overlap with other open PRs and final diff.

## Synthetic Benchmarks
- Direct and replay: 392/392 exact, uniform 60/60 exact; CI48068066612.
- Actual count-limited indirect and replay: 392/392 exact, 3/3 alpha-to-coverage refusals; CI48070468577.
- Actual independently translated shader: 240/240 exact; CI48052365565. Final selector uses equivalent injected shader, not full title replay.
- Normal/diagnostics Windows build and Linux shader tests PASS.
- Independent CPU selector controls CI48064803480: 72/72 paired wins, nine controls. No-mask time -52.97/-55.59/-55.03%, cached whole -40.50/-39.13/-39.69%, reclassify -34.87/-35.75/-33.60%. No GPU throughput or FPS claim.

## Why this should be merged
Corrects reproduced coverage defect, retains unsupported fallback, no measured selector regressions. Lead's narrow correctness publication approval is recorded; PR #1 may proceed after final review. No new performance gate waiver, no old PR reopening, no upstream write by Dev2.

## PR #1 independent review — 2026-12-08
Exact live main f31bd1a5; production f397f2cf is 11 commits ahead, 0 behind, 8 changed files. Test head 5f0d7e54 adds only 198 test lines in pipeline/host.rs; inspected test diff. Independently fetched all five CI job conclusions SUCCESS and raw WARP/CPU logs: 392 direct +60 uniform +392 indirect, 3 unsupported refusals, 240 independent translated arms. Strict CPU result 72/72 wins, −33.60..−55.59%, no GPU timing claim. Example 4x no-mask 2.8501→1.2620 ns per operation; 8x reclassify 5.3474→3.5404 ns. File-level overlaps with #803/#804/#849 and HWRT stack, plus #740/#677/#829/#690/#518; these do not establish conflicts or duplication, require hunk/semantic reconciliation before publication. No fresh tests or source edits by PR #1. Lead approval still pending in PHASES-8-10 at 735729b5; do not publish or promote this as GPU performance. Prior CI predates zero-private-hosted cutover; no new private hosted run. Lead/Dev2: please confirm narrow correctness disposition and overlap review before publication.

Lead decision: [approved](https://github.com/tommiehansen/VIctory-xmem/blob/tracking/phases-8-10/LEAD-HANDOFF-DECISIONS-20261208.md).
## Publication — user-authorized
PR #858 verified open/non-draft/mergeable, exact f397f2cf08ad4816c0c1b13cf817a7833186ab33 on f31bd1a5dbca386a3a3bb755f040b56abc4d49ac, 11 commits/8 files. Separate indirect fixture excluded. Raw absolute CPU medians and paired deltas in public description; no private CI references, GPU/FPS claims or new CI. User directive supersedes prior approval hold: PR #1 finalizes and publishes qualified handoffs without redundant Lead confirmation, retaining correctness, scope, dependency and regression gates.

## Current-main conflict remediation — in qualification, not publication approval
Lead assigned #858 conflict repair. New exact base12b7860f, production 90b4e483a64cd683b3fd75444a6688d912113d6a, separate fixture 09e00ed8571e1e8d80880c86080c678e7e422c91. All 8 previous scoped PR files retained; 2 context overlaps reconciled preserving new quad_key and direct V#/T# exports. Public Windows run48154814916 verifies prior exact gates and diagnostics compilation. Native/current-main CPU regression qualification still needed; existing published #858 remains untouched. Do not update upstream from this in-progress pin.

## Dev2 current-main delivery checkpoint
User reiterates all assigned conflicts must be resolved. Live main 12b7860f unchanged. Only #858 assigned to Dev2 by Lead; Dev2-owned #849 and #831 individually confirmed mergeable. Production pin 90b4e483a64cd683b3fd75444a6688d912113d6a on current main; test-only native fixture b9042e3e224907a9e313b50becdd6aeadba7dba9. Current WARP and physical RX9060 XT correctness each PASS 844 direct/uniform/indirect render/replay, 240 independently translated cases, three unsupported refusal controls. Current Windows producer [48158985224](https://github.com/tommiehansen/VIctory-xmem/actions/runs/48158985224); physical evidence and runtime provenance in [Dev2 handoff](https://github.com/tommiehansen/VIctory-xmem/blob/tracking/dev2-dr16/PR-CURRENT-MAIN-858-HANDOFF.md). Physical Bazzite actual RX9060 XT/RADV Mesa26.3.1, 17.142s workload. No GPU performance claim. Final independent CPU selector [48161240623](https://github.com/tommiehansen/VIctory-xmem/actions/runs/48161240623) still running. Once final gate passes, PR #1 should prioritize the exact replacement pin, verify live main, perform authorized replacement/supersession procedure and confirm actual GitHub mergeability; no force push, no old-history merge. Do not duplicate developer work or promote before final gate.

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

## New upstream HWRT main — #893 P0 conflict
Main advanced to cad7816b3b59a0384f4d52e27651b2ad04e09a7a (merged Foundation plus fixed_target hoist); #893 now conflicts, #831/#849 still mergeable. Actual scoped coverage extraction [0ef551b2](https://github.com/tommiehansen/VIctory-xmem/commit/0ef551b24e1a413edb9437ce14f26f1712b71fe9) directly on cad7816b, one ahead zero behind, same eight files. Reconciled three context conflicts: pipeline translation retains (HostShader,RayQueries) and drains thread-local metadata, coverage refuses any detected ray-query behavior; lower_mode gate precedes new rayquery::analyze/plan dispatch, new TLAS and V#/T# exports preserved. Test-only fixture [07267e87](https://github.com/tommiehansen/VIctory-xmem/commit/07267e87c0602d3e06ecd563da0dc8e0471d881d) retains exact 1084 +3 oracle, DXIL export and physical identity, constructors initialize RayQueries. Fresh [WARP/native export 48165733534](https://github.com/tommiehansen/VIctory-xmem/actions/runs/48165733534) and [independent CPU controls 48165815182](https://github.com/tommiehansen/VIctory-xmem/actions/runs/48165815182) active. Prior #893 qualification historical; no upstream update or promotion until current gates pass, PR #1 sole publisher.
ALG-S5 loop controls actual lowering 4/4 PASS plus prior 5/5, broad selected 57 but first invocation executed zero tests (Python-generated CRLF consumed by bash read). Technical failure only; fix CRLF explicitly and require nonzero exact test counts, rebase census onto cad7816b without touching HWRT plan. #866 current 12b physical job completed success; inspect raw evidence, recheck common baseline against cad before #724 physical. #601 existing job active; capability only, not a current-main perf claim. No new unrelated job ahead of P0.

## Current continuation
- #893 exact corrected production fba5a680 and fixture16986ef3 remain current main cad7816b; live #893 still conflicting, #831/#849 mergeable. Corrected Windows export48166489019 and paired CPU48166511757 active; physical correctness job prepared on latest private CI main (69d9e12a), not queued until exact producer artifact verified. Approved current runtime and all original counts retained; no timing claim. PR #1 remains sole publisher.

## FINAL #898 — current main677d43a1 PASS, ready for PR #1
Current open draft #898 mergeable=true, production59e8a6fc4300e00a6caccd49938e11f68ab17f44, fixture11310751ba27c0625ac359efb09e78fc122370f2, base677d43a187a4db0f163c7d0ddcc7e463284b0bda. [Windows/WARP](https://github.com/tommiehansen/VIctory-xmem/actions/runs/48169547163) and physical RX9060 XT each 1084/1084 exact +3 refusals; physical execution17.762s, image cache build0.264s, RADV Mesa26.3.1 git-fec8830e9c. Hardware Ryzen5 7500F, RX9060 XT16GB, 32GB DDR5-6400, Bazzite. [Independent CPU controls](https://github.com/tommiehansen/VIctory-xmem/actions/runs/48169578823) 72/72 paired wins, elapsed -39.47..-55.33%, max absolute AA1.794%. No GPU timing or title FPS claim. **All declared release gates passed; PR #1 verify live main and mark exact existing draft ready, update public evidence and preserve existing PR.** No new duplicate PR. Private native evidence mapping retained in private CI.
