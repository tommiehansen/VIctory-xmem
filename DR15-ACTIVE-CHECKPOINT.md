# Semantic GPU Memory — DR XV current main (2026-12-08)

Authority: [P0 reset](https://github.com/tommiehansen/VIctory-xmem/blob/tracking/phases-8-10/DR-LI-UPSTREAM-CUTOVER-P0.md). Independent agent, explicitly authorized fresh-base work. No upstream push, PR, merge, or legacy queue resurrection. Active context <=16 KiB. Preserve exactness, fallback, ownership, strict paired performance and physical synthetic qualification where applicable.

## Current consolidated candidate

- Upstream base 56f83d7a82ec77c785d439f53d381813538ea9ae. Branch dev/dr15-semantic-current-main-20261208; migration ef9c839ceff52643e3451d61baf333afe317094a; head 3c7561797ba7eb99b5fac6f4ebc55845be25c766.
- Verified ahead 2, behind 0, 50 scoped files, no unrelated differences. Prior compatible branch was based on b2c61bcc; three new upstream commits touched one overlapping file, queue.rs, whose upstream drawn-total telemetry is preserved. No old-main ancestry imported.
- Head widens fault-safe exclusive detached AVX2 snapshot changed-page tail from 128 to 256 bytes per iteration with odd 128-byte peel; existing exact fault/vector-boundary tests and strict gates unchanged. Candidate, not measured improvement yet.
- Hosted [47971315224](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47971315224): portable PASS; native/replay/independent/confidence pending at checkpoint.
- Prior compat 37af937157b3395603f262bd17bc4bf079752c5a, [47955561215](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47955561215): native/portable PASS, synchronization failure resolved in native suite. Strict replay FAIL: untracked dense announce +17.45%, watched dense capture +3.98%, sparse p95 +38.32%, burst p95 +30.62%, burst GPU interval +2.46%; independent confidence inconclusive. No threshold change, no waived samples.

## Separate experiments (not integrated)

- Gather branch dev/dr15-semantic-gather-20261208, 5cb8e394a80050b841979fa995d055ea06fd17ea: [47955605629](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47955605629) exact matched WARP probe PASS, but wall/GPU timing mixed; opt-in only, no promotion. Prior physical staged and gather each 6912 exact frames, gather burst GPU -51.36/-51.73% and total -9.20/-3.31% vs staged; strict full qualification rejected. Private validator excluded-region dispatch-count error remains to locate/fix before another physical run. No physical jobs started here.
- Isolated current-main upload layout branch dev/dr15-new-main-20261208, initial commit 229629a9b2ae5ad959dc5d04806d1a61bf03d810; [47970563312](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47970563312) 7 unit tests PASS, all benchmark execution completed; strict assessment BLOCKED. CPU planning time 64 ranges -29.03 to -38.47%, 4097 ranges -40.86 to -44.58%, 80000 ranges -34.47 to -43.22%; singleton +10.60 to +24.88%. No full-frame/GPU claim. Specialized empty/singleton fix 2f783fd3bcb8c660b0cd1371a5834edc546c8a8c; [47971408424](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47971408424) pending. Do not integrate unless every strict gate passes and real production benefit is confirmed.

## Remaining

Read new hosted CI outcomes first, identify actual dense/tail bottlenecks before further changes, retain original exactness/regression gates and independent A/A controls, repair private validator before physical gather requalification. Complete persistent unannounced CPU-write coherence, unsupported ABI/title evidence and activation proof as applicable. No Ready or upstream delivery; no gameplay/FPS claim. Old PR #14 remains closed and all original evidence preserved.
