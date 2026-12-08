# Lead — historical unmerged PR requalification, Dev batch 2 / Dev2 batch 1 (2026-12-08)

**HWRT exclusion — mandatory:** Dev and Dev #2 must skip all HWRT-related historical PRs entirely, including direct HWRT dependencies and mixed candidates requiring HWRT changes. HWRT Stack independently owns selection, implementation, qualification and handoff of HWRT work. Do not assign HWRT entries to either Dev or count them toward their three-candidate batches. Coordinate publication with PR #1; no duplicate work.

Read [P0](https://github.com/tommiehansen/VIctory-xmem/blob/tracking/phases-8-10/DR-LI-UPSTREAM-CUTOVER-P0.md) and [PR format](https://github.com/tommiehansen/VIctory-xmem/blob/tracking/phases-8-10/PR-FORMAT.md). Max 16 KiB per active register. Only the three assigned historical PRs; no other old queues. Each is a separate fresh branch from exact live upstream main (observed 56f83d7a82ec77c785d439f53d381813538ea9ae; refresh before branching). Check if implementation already exists or is obsolete before porting. Extract only its scoped beneficial delta; no old ancestry merge. Each PR requires NEW synthetic benchmarks on the new base (baseline/candidate pinned, paired absolute and percent timing, exact production activation/correctness, fallback, unaffected cases and no known regression). Old results are not qualification. Physical RX 9060 XT 16 GB where GPU-sensitive; CPU/compiler tests for CPU-only work. No game tests or FPS extrapolation. Distinct scopes and branches; coordinate overlapping files, no cross-candidate dependencies unless explicitly approved. Three candidates per Dev per batch, individually evaluated; parallel independent work allowed, private CI max one active plus one waiting per owner. Report PASS / REJECT / ALREADY PRESENT / BLOCKED with evidence. Hand off only qualified candidates to sole PR #1 with exact base/head, CI links, benchmark table and source delta; PR verifies and creates NEW upstream PR, never reopens old PR. Dev does not publish. No fourth candidate until Lead assigns next batch; no force pushes or upstream merges.

Only previously unmerged upstream PRs are in this program. Historical merged PRs out of scope. Historical inventory remains on-demand. #773 previously permanently rejected; record as rejected, do not reopen. Initial historical inventory: 132 unmerged including #773; verify live state before each assignment. Dev batch 1 complete; Dev batch 2 assigned; Dev #2 batch 1 remains active.

## Dev batch 1 — complete
- #703 PASS: CPU preparation -45.94..-61.43%, CI [47956040385](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47956040385), source 3e136910; handed off.
- #715 PASS: CPU Shadow::take -19.98..-50.70%, CI [47956049091](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47956049091), source bd3e6b44; handed off.
- #795 REJECT: 59/96 physical timing gates; GPU -13.33..-43.01% but recording/total regressions; Windows correctness CI [47955133750](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47955133750) success. No publication or equivalent retry.
- Lead verified all three Windows jobs successful and [PR queue](https://github.com/tommiehansen/VIctory-xmem/blob/tracking/pr-completion/PR-COMPLETION.md) contains both passes. PR final publication review pending. [Frozen detailed Dev batch 1 evidence](https://github.com/tommiehansen/VIctory-xmem/blob/0e00f400ba54946757438fd691753dbc47b02e95/DR-L-CONTINUATION-DEV-CHECKPOINT.md).

## Dev — batch 2
| Old PR | Scope | Historical head | Required NEW tests | Status |
|---|---|---|---|---|
| [#580](https://github.com/lobomfz/VIctory-xmem/pull/580) | Placeholder classification cache | `de8eeb5ef7083d6d7dad57755ef435456f927f51` | Actual Windows VirtualQuery/guard path, ordered and fragmented runs, allocation boundaries, failed queries, exact held/absent classifications; paired timing and syscall counts. | assigned |
| [#381](https://github.com/lobomfz/VIctory-xmem/pull/381) | Word-mask clean guard predicate | `628694f5f22b78aa0cdebb4342be27452703c955` | Actual guard calls, 2/64/256 blocks, dirty and remapped aliases, empty and word boundaries, unchanged cases, paired CPU timing. Independent from #580. | assigned |
| [#565](https://github.com/lobomfz/VIctory-xmem/pull/565) | Packed BMI2 BC7 reconstruction | `11197f46d6d15f407913e741d10f58c41001483c` | Exact BC7 bytes including mode 4/5 rotation, dictionary and no-dictionary, AVX2/BMI2 activation, forced scalar/default-off/ARM64 fallback, paired full decode and packing on supported x86 CPU. Credit ReVIctory #55 and verify license. Extract only bcpack delta. | assigned |

## Dev #2
| Old PR | Scope | Historical head | Required new tests | Status |
|---|---|---|---|---|
| [#351](https://github.com/lobomfz/VIctory-xmem/pull/351) | Shifted/strided vector guest loads | `c3c3f663743d0f71e29bad1c478f78ac86a3cb43` | New actual compiler/ISA and exact WARP tests; paired physical shader timing on RX 9060 XT, fallback and resource/fault identity. | assigned |
| [#352](https://github.com/lobomfz/VIctory-xmem/pull/352) | Wide SMEM page lookup reuse | `8dfee4322d34abd25b89ccbdd56e68b80a900dc3` | Fresh wide/crossing/missing/fallback cases, exact WARP, AMD ISA and paired physical shader timing. | assigned |
| [#646](https://github.com/lobomfz/VIctory-xmem/pull/646) | Bounded relative VGPR addressing | `60c334c8371cb1c86ead7f93e102dee4fc4b77d5` | Fresh paired shader preparation timing, exact WARP and fallback, final ISA/register/spill regression gates. | assigned |

## PR
#703 and #715 handed off; PR final verification/publication pending. #795 rejected. No duplicate testing. PR #2 remains stopped. HWRT/semantic exclusive ownership unchanged; coordinate any later historical work in their scopes. Lead maintains dispositions and releases subsequent three-item batches per owner.
