# #769 — Delacor physical timestamp follow-up (2026-12-07)
User directs immediate forwarding to Lead and Dev #2; PR owns source/integration and public qualification. Keep #769 Draft/hold.
Source: https://github.com/lobomfz/VIctory-xmem/pull/769#issuecomment-7487767495 (15:56:15 UTC).

RX 7800 XT, Fedora Wine, 120s nort porch, Series X 1080p FSR3.1 Quality. #763–766 active in both arms, only #769 toggled. 25 selected shaders, 11405/11708 completed timestamp pairs per arm, no invalid samples/query-cap losses, clear kernel logs, zero pending PSOs at scored samples.
Direct matching dispatches (world seconds 10–55):
- b80cd30e37e3fa05 8x4x32: 109.48→109.22 us (-0.24%).
- cf7a9d328289d2a8 8x8x6: 77.24→75.76 us (-1.92%).
- a64f464c720ebaed 32x32x2: 27.48→27.92 us (+1.60%).
Full-window Submit p95 19.52→19.09 ms (-2.20%), p99 36.85→31.77 (-13.79%). Comparable seconds 10–55 (1090/1094 world frames) p99 20.72→25.23 ms (+21.77%). Later camera workloads diverge. Indirect query spans full call, actual dispatch dimensions unknown. Earlier uninstrumented combined pair 25.32→25.26 real FPS (-0.24%). No established title gain or causal regression; Delacor recommends optional status.

Dev2: incorporate alongside existing isolated Submit-tail CI47858944928 and AA controls; diagnose actual shader activation, marginal GPU cost vs instruction counts, resource/occupancy/memory and submission tails separately; stratify identical shader, dimensions, route interval, queue/load, and capture indirect group counts before drawing indirect conclusions. No equivalent negative reruns. Seek materially improved isolated candidate, exact fallback and existing wrap/AMD/integration gates; preserve PR source pins and coordinate before any production edits. Lead retain 10% #769 allocation unless reallocated explicitly, ensure PR receives findings and updates evidence/replies. Physical GPU is optional for general software qualification, but no claim this reported physical behavior is resolved without corresponding evidence. No promotion or merge while unresolved; no speculative FPS claim.
