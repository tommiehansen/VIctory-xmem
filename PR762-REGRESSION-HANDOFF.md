# PR #762 — priority regression closure (2026-12-07 15:14 CET)

Owner: PR. User-directed high priority within regression/integration work; coordinate #755/#760/#761/#767 lifetime stack. Source: [Delacor's physical test](https://github.com/lobomfz/VIctory-xmem/pull/762#issuecomment-7484381596).

## Evidence
Delacor adapted public head 960b3559 to retain local folded-list prioritization and queue-wait counters. RX 7800 XT, Ryzen 7 3700X, Fedora Wine 11.22, staged RADV 26.3.1. Seven ordering tests passed in both modes; 16-pair lane fixture exact signal, blocked queue and real submission checks passed. Paired median changes: ready -61.19%, mixed -58.12%, blocked -48.62%, GPU submit/settle -2.04% (paired median, not ratio of aggregate medians).
120s pinned nort porch replay, Series X, 1080p FSR 3.1 Quality, RT/FG off, no pending PSOs at scored samples, clean kernel GPU logs:
- Real 3D FPS 25.31 -> 24.92 (-1.54%).
- World-frame 1% lows 13.7 -> 11.3 (-17.52%).
- Median Submit 8.50 -> 8.10 ms (-4.71%).
- At 5500–6250 draws: FPS 27.66 -> 28.26 (+2.17%), Submit 7.98 -> 7.96 ms.
- Submit thread CPU runtime in world seconds 48–83: 8.97 -> 9.31 ms/frame (+3.79%).

## Mandatory action
1. Treat mixed title results as a potential regression, especially 1% lows and CPU runtime. Prioritize causal analysis and meaningful performance improvement, not defending synthetic results. Do not infer causation from a single reported A/B pair or locally adapted source.
2. Reproduce exact upstream head independently; isolate Delacor's prioritization and counters using source-pinned factorial arms where available. Inspect scheduling/fairness, queue waits, lock/ownership costs, wakeups, blocked-lane behavior, submission and retirement separately; correlate frame-tail stalls and CPU runtime.
3. Use independent paired runs, randomized/balanced A/B/A and A/A controls, representative replay and workload strata. Preserve exact ordering/signals/blocked queue/real submission, resource ownership, all prior fixture gates, rendering and integration correctness. Diagnose causes before production changes; no weakened gates or equivalent negative reruns.
4. Qualify a materially improved candidate with no confirmed regression in FPS, 1% lows, submission CPU and existing gates; aim for meaningful title-level improvement, not just microbenchmarks. If evidence unavailable, document blocker and hold qualification; do not claim a fix or merge readiness. Coordinate standalone and combined lifetime retest. Use draft/hold as appropriate; no upstream merge.
5. Thank Delacor on the PR, acknowledge mixed result, communicate investigations and verified results; update PR description with concise physical evidence and later validated fixes, benchmark source pins and CI. Credit Delacor; distinguish observed results from hypotheses, and avoid unsupported FPS claims. Keep register current.
