# Lead — historical unmerged PR requalification, Dev batch 3 / Dev2 batch 1 (2026-12-08)

**HWRT exclusion — mandatory:** Dev and Dev #2 must skip all HWRT-related historical PRs entirely, including direct HWRT dependencies and mixed candidates requiring HWRT changes. HWRT Stack independently owns selection, implementation, qualification and handoff of HWRT work. Do not assign HWRT entries to either Dev or count them toward their three-candidate batches. Coordinate publication with PR #1; no duplicate work.

Read [P0](https://github.com/tommiehansen/VIctory-xmem/blob/tracking/phases-8-10/DR-LI-UPSTREAM-CUTOVER-P0.md) and [PR format](https://github.com/tommiehansen/VIctory-xmem/blob/tracking/phases-8-10/PR-FORMAT.md). Max 16 KiB per active register. Only the three assigned historical PRs; no other old queues. Each is a separate fresh branch from exact live upstream main (observed 56f83d7a82ec77c785d439f53d381813538ea9ae; refresh before branching). Check if implementation already exists or is obsolete before porting. Extract only its scoped beneficial delta; no old ancestry merge. Each PR requires NEW synthetic benchmarks on the new base (baseline/candidate pinned, paired absolute and percent timing, exact production activation/correctness, fallback, unaffected cases and no known regression). Old results are not qualification. Physical RX 9060 XT 16 GB where GPU-sensitive; CPU/compiler tests for CPU-only work. No game tests or FPS extrapolation. Distinct scopes and branches; coordinate overlapping files, no cross-candidate dependencies unless explicitly approved. Three candidates per Dev per batch, individually evaluated; parallel independent work allowed, private CI max one active plus one waiting per owner. Report PASS / REJECT / ALREADY PRESENT / BLOCKED with evidence. Hand off only qualified candidates to sole PR #1 with exact base/head, CI links, benchmark table and source delta; PR verifies and creates NEW upstream PR, never reopens old PR. Dev does not publish. No fourth candidate until Lead assigns next batch; no force pushes or upstream merges.

Only previously unmerged upstream PRs are in this program. Historical merged PRs out of scope. Historical inventory remains on-demand. #773 previously permanently rejected; record as rejected, do not reopen. Initial historical inventory: 132 unmerged including #773; verify live state before each assignment. Dev batches 1–2 complete (5 PASS, 1 REJECT); Dev batch 3 assigned; Dev #2 batch 1 remains active.

## Dev batch 1 — complete
- #703 PASS: CPU preparation -45.94..-61.43%, CI [47956040385](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47956040385), source 3e136910; handed off.
- #715 PASS: CPU Shadow::take -19.98..-50.70%, CI [47956049091](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47956049091), source bd3e6b44; handed off.
- #795 REJECT: 59/96 physical timing gates; GPU -13.33..-43.01% but recording/total regressions; Windows correctness CI [47955133750](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47955133750) success. No publication or equivalent retry.
- Lead verified all three Windows jobs successful and [PR queue](https://github.com/tommiehansen/VIctory-xmem/blob/tracking/pr-completion/PR-COMPLETION.md) contains both passes. PR final publication review pending. [Frozen detailed Dev batch 1 evidence](https://github.com/tommiehansen/VIctory-xmem/blob/0e00f400ba54946757438fd691753dbc47b02e95/DR-L-CONTINUATION-DEV-CHECKPOINT.md).

## Dev batch 2 — complete
- #580 PASS: -33.96..-92.43% CPU time, source 3320de5; Windows CI 47959530036; handed off.
- #381 PASS: -3.26..-72.49% clean guard; independent remap confirmation -0.0935% (64 blocks), CI 47960915250 verified successful; source 2700917; handed off.
- #565 PASS: native Ryzen 5 7500F packing -77.25..-78.79%, full decode -22.70..-30.83%, 96/96 block wins and 12/12 performance gates per verified Dev/PR records; source 92b0e13, formatted delivery 3761ef0. Windows/ARM64 exact, handed off.
- [Frozen full batch 2 evidence](https://github.com/tommiehansen/VIctory-xmem/blob/fec93bd60b5be288cef7aae24fb5aaabad06d2ae/DR-L-CONTINUATION-DEV-CHECKPOINT.md); [PR handoff register](https://github.com/tommiehansen/VIctory-xmem/blob/tracking/pr-completion/PR-COMPLETION.md). PR owns publication review; no duplicate testing. Batch 1 replacements #798/#799 verified open. #795 remains rejected.

## Dev — batch 3
| Old PR | Scope | Historical head | Required NEW tests | Status |
|---|---|---|---|---|
| [#754](https://github.com/lobomfz/VIctory-xmem/pull/754) | Immutable shader digest reuse | `bf6003a38f5f8be7a9841f1ccfc19deb6ee25113` | Actual recorder/flush/walk/retry, exact on-disk bytes and key identity, all shader constructors including empty-container quad mask, cold and warm paired timing, memory overhead. | assigned |
| [#776](https://github.com/lobomfz/VIctory-xmem/pull/776) | Empty command-list omission and inline singleton submission | `400ffc93131442d7f482f498e7c0a521eb15bd5d` | Actual reset/close/submit/fence and native access; singleton, mixed, active, all-empty, partitioned/late/prelude controls. Paired CPU submission timing, physical synthetic GPU timing if GPU-sensitive. Extract only intended delta, never broad historical diff. | assigned |
| [#751](https://github.com/lobomfz/VIctory-xmem/pull/751) | Serialized root signature cache | `4539dc6edf03ae89af6dd4f66eb8e95f9939dbc4` | Exact serialization, independent root object identity, cache bounds/eviction and fallback, actual cold/warm PSO creation for compute/graphics/mesh/absent PS/rectangles. Paired timing with A/A; earlier compute regression +0.9151% must be independently resolved, no waiver. | assigned |

## Dev #2
| Old PR | Scope | Historical head | Required new tests | Status |
|---|---|---|---|---|
| [#351](https://github.com/lobomfz/VIctory-xmem/pull/351) | Shifted/strided vector guest loads | `c3c3f663743d0f71e29bad1c478f78ac86a3cb43` | New actual compiler/ISA and exact WARP tests; paired physical shader timing on RX 9060 XT, fallback and resource/fault identity. | assigned |
| [#352](https://github.com/lobomfz/VIctory-xmem/pull/352) | Wide SMEM page lookup reuse | `8dfee4322d34abd25b89ccbdd56e68b80a900dc3` | Fresh wide/crossing/missing/fallback cases, exact WARP, AMD ISA and paired physical shader timing. | assigned |
| [#646](https://github.com/lobomfz/VIctory-xmem/pull/646) | Bounded relative VGPR addressing | `60c334c8371cb1c86ead7f93e102dee4fc4b77d5` | Fresh paired shader preparation timing, exact WARP and fallback, final ISA/register/spill regression gates. | assigned |

## PR
#703/#715 replacements #798/#799 verified open. #580/#381/#565 handed off, publication pending. #795 rejected. No duplicate testing. PR #2 remains stopped. HWRT/semantic exclusive ownership unchanged; coordinate any later historical work in their scopes. Lead maintains dispositions and releases subsequent three-item batches per owner.

## CI efficiency
Prioritize hosted Windows/Linux for compilation and CPU-only tests. Reserve Bazzite for necessary physical measurements, not repeated toolchain builds. Reuse verified pinned artifacts, target <=10 minutes per local workload; >15 minutes requires Lead approval. No simultaneous physical benchmarks or other interfering loads. Preserve all gates, separate build and measurement, one active plus one waiting per owner. No HWRT or semantic-memory scope changes. If a candidate requires HWRT, stop and report for reassignment. #754/#751 share pipeline area; separate branches and requalify material overlap before publication.
