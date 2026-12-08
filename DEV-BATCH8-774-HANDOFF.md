# Dev #774 — PASS, PR #1 handoff

Historical #774 https://github.com/lobomfz/VIctory-xmem/pull/774
Base f31bd1a5dbca386a3a3bb755f040b56abc4d49ac, verified live 2026-12-08.
Source branch dev/batch8-774-stencil-layout-20261208; production pin 89496ce37026471ad5e6816651282713a2a3eec9; independent benchmark pin 665bed64d446ee178e0fca91805155e5c38aa765.
Extract only production changes to crates/victory-gpu/src/host.rs and resource.rs, including current resource eviction reference check b.buffer. Omit test-only legacy arm, benchmark helpers and workflow from published production patch; keep relevant exact regression tests. No other depth twin optimization or HWRT. Verify live base and production identities before publication.

Initial https://github.com/tommiehansen/VIctory-xmem/actions/runs/47995858025 normal/diagnostics and exact D24S8/D32 readback pass; strict timing failed unchanged D32 no-twin control (+1.06%, A/A +1.33%). User authorized stronger controlled requalification.
Independent exact-main vs candidate Windows/WARP https://github.com/tommiehansen/VIctory-xmem/actions/runs/47997192605 job 147243331196, technical success and PASS. 16 ABBA/BAAB process blocks, eight samples each, exact clear/copy/readback per arm. Paired median elapsed percentage:

| Workload | Wall | CPU copy recording |
|---|---:|---:|
| D24S8 twin | -1.723264% | -13.838040% |
| D32 twin | -0.417049% | -1.650456% |
| D32 no twin | -0.041538% | unchanged (zero copy recording) |

All strict gates pass; no A/A subtraction. A/A median absolute wall 1.55/2.31/2.13%; recording 3.28/7.28%. No established regression. Relevant performance is CPU recording of actual stencil copy; unchanged GPU commands, states and copy order. No physical GPU speed claim or gameplay measurement; physical timing not required for immutable CPU footprint metadata. Reuse exact logs for before/after absolute times. If PR source materially changes, requalify. PR #1 sole publication owner.
