# Lead — historical unmerged PR requalification, batch 1 (2026-12-08)

**HWRT exclusion — mandatory:** Dev and Dev #2 must skip all HWRT-related historical PRs entirely, including direct HWRT dependencies and mixed candidates requiring HWRT changes. HWRT Stack independently owns selection, implementation, qualification and handoff of HWRT work. Do not assign HWRT entries to either Dev or count them toward their three-candidate batches. Coordinate publication with PR #1; no duplicate work.

Read [P0](https://github.com/tommiehansen/VIctory-xmem/blob/tracking/phases-8-10/DR-LI-UPSTREAM-CUTOVER-P0.md) and [PR format](https://github.com/tommiehansen/VIctory-xmem/blob/tracking/phases-8-10/PR-FORMAT.md). Max 16 KiB per active register. Only the three assigned historical PRs; no other old queues. Each is a separate fresh branch from exact live upstream main (observed b2c61bcc49fdd8c687300132c1274f8cd0d06b9e; refresh before branching). Check if implementation already exists or is obsolete before porting. Extract only its scoped beneficial delta; no old ancestry merge. Each PR requires NEW synthetic benchmarks on the new base (baseline/candidate pinned, paired absolute and percent timing, exact production activation/correctness, fallback, unaffected cases and no known regression). Old results are not qualification. Physical RX 9060 XT 16 GB where GPU-sensitive; CPU/compiler tests for CPU-only work. No game tests or FPS extrapolation. Distinct scopes and branches; coordinate overlapping files, no cross-candidate dependencies unless explicitly approved. Three candidates per Dev per batch, individually evaluated; parallel independent work allowed, private CI max one active plus one waiting per owner. Report PASS / REJECT / ALREADY PRESENT / BLOCKED with evidence. Hand off only qualified candidates to sole PR #1 with exact base/head, CI links, benchmark table and source delta; PR verifies and creates NEW upstream PR, never reopens old PR. Dev does not publish. No fourth candidate until Lead assigns next batch; no force pushes or upstream merges.

Only previously unmerged upstream PRs are in this program. Historical merged PRs out of scope. Historical inventory remains on-demand. #773 previously permanently rejected; record as rejected, do not reopen. Initial historical inventory: 132 unmerged including #773; verify live state before each assignment. Six assigned, no new qualification yet.

## Dev
| Old PR | Scope | Historical head | Required new tests | Status |
|---|---|---|---|---|
| [#795](https://github.com/lobomfz/VIctory-xmem/pull/795) | Certified depth draw elimination | `a6bba2af604f3a1bc2529982e2c669d923fc9024` | Exact guest activation, pixels/query/statistics/fallback, paired physical GPU timing on supported depth workloads. | assigned |
| [#703](https://github.com/lobomfz/VIctory-xmem/pull/703) | Direct placed scratch uploads | `60def30d248898f3c98131cbf3533eaa5612836a` | Paired CPU preparation timing, exact sparse bytes/placement, lifetime/fallback. | assigned |
| [#715](https://github.com/lobomfz/VIctory-xmem/pull/715) | Direct first shadow fills | `f73e2606eea8558c5e7f66bd2b9c5a434454e7a4` | Paired actual Shadow::take timing, sparse/known-write/dirty-range exactness and unchanged-path gates. | assigned |

## Dev #2
| Old PR | Scope | Historical head | Required new tests | Status |
|---|---|---|---|---|
| [#351](https://github.com/lobomfz/VIctory-xmem/pull/351) | Shifted/strided vector guest loads | `c3c3f663743d0f71e29bad1c478f78ac86a3cb43` | New actual compiler/ISA and exact WARP tests; paired physical shader timing on RX 9060 XT, fallback and resource/fault identity. | assigned |
| [#352](https://github.com/lobomfz/VIctory-xmem/pull/352) | Wide SMEM page lookup reuse | `8dfee4322d34abd25b89ccbdd56e68b80a900dc3` | Fresh wide/crossing/missing/fallback cases, exact WARP, AMD ISA and paired physical shader timing. | assigned |
| [#646](https://github.com/lobomfz/VIctory-xmem/pull/646) | Bounded relative VGPR addressing | `60c334c8371cb1c86ead7f93e102dee4fc4b77d5` | Fresh paired shader preparation timing, exact WARP and fallback, final ISA/register/spill regression gates. | assigned |

## PR
Awaiting qualified Dev handoffs; no candidate ready for publication. PR #2 remains stopped. HWRT/semantic exclusive ownership unchanged; coordinate any later historical work in their scopes. Lead maintains dispositions and releases subsequent three-item batches per owner.
