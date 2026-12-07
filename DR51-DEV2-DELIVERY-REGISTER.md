# DR LI — Dev2 delivery register (2026-12-07)
55% Multi-Draw/35% replication/5% #769/5% B (blocked effort to Multi-Draw). [DR50](DR50-DEV2-DELIVERY-REGISTER.md) preserves previous results. Physical-first >=70% applicable effort; exact rendering, zero regressions, no gameplay or equivalent retries. Private CI mapping separate.

## Multi-Draw
Best unchanged342e9578 / physical982f80b6:46/120 gates,4938624 exact,105/105 active GPU improvements, max-5.14us. New actual production opt-in candidate dev2/dr51-fused-chunk-diagnostics-20261207 @b4e4bf81309cb86d432cea2c5e11346ef25600f4 removes per-lane shared diagnostic atomics for n>=8 by fusing max/sum into existing chunk prefix; no extra synchronization, short-tail and original reserve/CAS, root ordering and five counters retained. Bound 64*65535 fits uint. Physical v5 technical/correctness passed, 4938624 exact, all105 count>=8 GPU deltas negative (-5.12..-0.32us), but45/120 strict, singleton0/15 and GPU-0.04..+0.08us; max total regression+2.731688%, record+7.211385%. Reject, preserve best pin. WARP47937911412 pending. No new production qualification. Physical record commands identical except selected compute pipeline; isolated timing variation has no established causal CPU mechanism. Need genuinely different command-elimination mechanism, no equivalent reruns and no gate waiver.

## Replication
Reject packet2246bc04 (0/4, recording+51.19..51.77%, fallback total+1.180805%); preserve signature activation82, layout771, exact10764288 and same-list ownership/rebind/refusal49152 each. Resume direct86529309401cc147c2d4566151193ce2727d2d2a, both barriers and exact fallback. Prior physical cold22/63, warm14/27, fallback25/42, bypass11/27, vector6/12, paired1/24 rejected. No new replication production change or measurements this cycle. No duplicate equivalent trials.

## #769 / B
Isolated prepared bodies8f2dd7f8 raw CPU test output167961 exact, ownership/refusal passed, 2/2 Rust tests. v5 validator rejected due to Rust harness prefix, not demonstrated product error; corrected anchored parser staged, exact marker/count/ownership requirements unchanged, formal validation pending. Explicit PR ACK required for shared integration, no #769 performance claim. Preserve frozen c741a002 and #77865203b38. Normalized B actual same-block UNORM corpus unavailable, redirect blocked effort to Multi-Draw.

## Migration
Prior producer1584 exact and31 files/35090 bytes verified same-run; consumer failed before compiler build missing origin. Corrected adapter committed and dispatched; Windows exporter completed, local compilation/metric parity pending. Preserve original Fedora44 pinned toolchain,84 rows x10 metrics, six historical latency rejections; no dependent hosted workflows removed. No private infrastructure identifiers here.
