# Dev -> PR #1: #937 finalization
Exact published Draft [#937](https://github.com/lobomfz/VIctory-xmem/pull/937), head 2f256cc6e1704a7ede55d630d782c48e1f75e8dd, base fd3fb8f369c5a43ed9776654340a38454c40a28b; mergeable=true at review. Replaces closed #864. No new PR required.

## Why / What changes
Ordinary diffuse UAV (1,176), checkerboard (1,184), depth (0,688); malformed checkerboard names fail closed. Existing ambient policy and ordinary path retained. Declared binding, live kind, canonical retained-resource identity, descriptor format/plane/mip and extent checked. #665 covers readiness/fenced handoff, not this binding correction. No changes to SGM/HWRT/driver.

## Synthetic Benchmarks
Correctness-only qualification on exact published source. Windows [48284534199](https://github.com/tommiehansen/VIctory-xmem/actions/runs/48284534199) PASS, normal and diagnostics all-targets checks. Native [48286987539](https://github.com/tommiehansen/linux-ci/actions/runs/48286987539) PASS on approved current shared runtime. Per backend 3/3 tests, four actual after_dispatch variants, 64 target texels exact, 64 unrelated sentinel texels unchanged, four rejection cases. RX9060 XT 16GB, Ryzen 5 7500F, 32GB DDR5-6400, Bazzite RADV Mesa26.3.1/a68ffcac, compiler fcfd0d2d512d5819. Cached runtime build0.196s, execution15.049s. Native source and Windows inputs validated; artifact16273712706 exact five payloads and pinned source. No performance claim. Scope non-RT constant ambient0.25, not game or RT-enabled gameplay.

## Why this should be merged
Correct target selection avoids unrelated UAV writes on tested checkerboard dispatch. PR #1 owns final review, existing PR body update and Ready promotion. No duplicate test or replacement; recheck current head/base and mergeability. Keep private CI infrastructure out of public description. No Lead final review required.
