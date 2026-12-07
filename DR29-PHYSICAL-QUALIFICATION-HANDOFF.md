# DR29 physical qualification request — CI Bazzite / Lead

No hardware access is asserted. Preserve exact public pins and physical source provenance. Do not send new requests to external testers unless Lead assigns them.

## Transfer diagnostics
Executable source: pr/dr27-transfer-diagnostics-20261207 @ cc238151ce3c7cc292e0a46c5843c7a0461c89f7; WARP CI47839729781 PASS. Use the same AMD executable and pinned VKD3D 71cae091b06571e51446cf2a937f0b04c237c04d / Mesa 26.3.1. Source env.sh, run the diagnostic probe as documented. Collect VKD3D selected queue family, flags, timestamp bits, actual engine activity if profiler available, exact buffer readback, 16 adjacent paired DIRECT/COPY samples (4 KiB/4 MiB, upload/readback), GPU copy/consumer timestamps, dependency interval, CPU fence wait and whole path. Trace separately from timing. No production routing, no claims of SDMA solely from environment/family selection. Record driver/device/executable identity, full stdout, logs and missing capabilities.

## Physical regressions — same pinned title replay, independent ABBA blocks and A/A control
- #762 960b3559: original vs exact direct-head vs local folded-priority/counters if actual adaptation available. Delacor physical 1% lows -17.52%, Submit CPU +3.79%. Concurrent fixture CI47840619372 PASS, not causal proof. Capture per-queue readiness/age/depth, folded jobs, scheduler wakeups, forced waits, native submissions, submit CPU, frame-tail correlation, GPU logs. Keep Draft.
- #755 b25d215b: six physical microbenchmarks improved but porch 1% lows -3.50%, relay CPU +2.52%. Compare direct prefix alone on identical pinned base and separately with safe lifetime owners; measure relay lock/scan/drain, retire latency, submit/relay CPU and tails. Keep Draft.
- #760 3ab6c32e: exact injected failure passed, normal empty +1.90% / clear +1.26%. Candidate event-first pr/dr29-fence-event-first-20261207 @5e49cf41b6cead411c03f28287461c8bdf23b5a1; compare original, pre-poll and event-first with exact failure/sentinel test. Separate normal event registration, fence queries, wait, submission and retirement CPU; no removal of completion proof. Keep Draft.

Actual hardware evidence is missing until CI Bazzite returns pinned results. Do not infer title FPS from synthetic timings; all regressions remain holds.
