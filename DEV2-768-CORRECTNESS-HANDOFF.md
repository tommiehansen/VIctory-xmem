# #768 — Sample mask coverage correctness review

**Status: qualified correctness handoff, pending Lead approval.** PR #1 sole publisher; do not publish before approval or infer performance qualification. Live upstream base verified f31bd1a5dbca386a3a3bb755f040b56abc4d49ac. Exact production candidate f397f2cf08ad4816c0c1b13cf817a7833186ab33; separate test-only head 5f0d7e54d7206b04dd51dfcd83be471284245563. No changes after the qualified production pin.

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
Corrects reproduced coverage defect, retains unsupported fallback, no measured selector regressions. Requires Lead's narrow correctness publication disposition before PR #1 creates upstream PR. No new performance gate waiver, no old PR reopening, no upstream write by Dev2.
