# Active checkpoint — DR XIV (2026-12-06)
Live resume entrypoint for TL, BTD and PRC. Permanent ledgers are authoritative; never delete/truncate/replace. Read this first, then relevant deltas. TL maintains this file; other roles keep own checkpoints. Preserve exclusive ownership directives; reconcile newer commits.
 
## Mandatory promotion policy — effective 2026-12-06
Supersedes ALL earlier physical-hardware promotion blocks. Physical AMD/gameplay is follow-up validation, not a Draft-to-Ready blocker. Promote when relevant correctness/regression CI passes, scoped benchmarks credibly improve target work, activation/fallback verified where possible, no actionable correctness issue/significant known regression, mergeable OR explicit dependency order, and limitations documented. CPU/WARP/software Vulkan/final ACO accepted within scope; no unmeasured FPS claims. Draft only for actionable issues, insufficient available evidence, regressions or incomplete implementation. No repeated equivalent CI solely for missing hardware. Ready != merge/default-on; opt-in may remain. Every PR needs benchmark or justified N/A; missing hardware/evidence is not N/A.
**PRC reassessed all 29 drafts and promoted #351/#352/#601/#634/#670/#672/#469/#633 (TL verified). Continue resolving actionable issues in the remaining 21 drafts (20 PRC-relevant) and promptly promote qualifying PRs, including new ones. TL authorizes actual promotion of qualifying author-owned PRs. Verify head/ownership, coordinate other owners, document evidence/limitations, status and concrete reasons for remaining drafts.** No upstream merge/force push. BTD hands off without waiting for physical AMD; preserve 80/15/5 and 50/35/15; PRC 35/30/25/10 retained; ongoing promotion whenever eligible. Full policy: TL ledger ca604c98, PR-COMPLETION.md abe10267, PERFORMANCE-QUALIFICATION.md 71d7c9f8.

## Exclusive DR XV ownership — user directive
[DR XV Dev](https://github.com/tommiehansen/VIctory-xmem/blob/tracking/phases-8-10/DR-XV-SEMANTIC-MEMORY.md) exclusively owns semantic event-driven memory replacement, CI and one upstream PR on `dev/dr15-semantic-*`. TL/BTD/PRC: read-only coordination/pinned handoffs; no edits, CI, promotion or competing HeapFeed/registry. Existing DR XIV allocations/scoped candidates continue; no premature supersession. DR XV latest recorded sparse wall regression +16.23%; admission disabled, owner resolves. #313 development closed.

## #313 development closed — user directive
#313 Dev assignment ended at user request (2026-12-06); dedicated chat closed, no active owner or further development. PR #313 remains Ready/mergeable at da258ab; CPU47684147128 and WARP47684232628 passed. Previous exclusive ownership restriction is revoked. TL may assign PRC/BTD or another developer if conflicts, regressions or review issues arise. Otherwise leave #313 untouched. Preserve verified evidence; no upstream merge/force push.

## Mandatory benchmark presentation
Comparative PR/report/handoff results: Markdown tables (metric, baseline, candidate, absolute/% change, units); single metric may use structured list. Separate counts/bytes, timings, compiler stats, FPS; label paired vs pooled, show regressions/scope. Link CI/commits/limits, fence commands. BTD authors readable handoffs; PRC reformats open PRs, #633 first; preserve evidence, no formatting-only reruns. Full standard: ledger c701dda6.

## Mandatory PR title format
Use established English `Perf: GPU - <description>` or `Perf: Shader - <description>` (appropriate subsystem/type for other changes). PRC/BTD must verify title format before publication; TL checks compliance. #703/#704/#705 corrected by TL; metadata only.

## Context discipline (all roles)
- Filter ledgers/logs inside Code Mode; emit parsed summaries (routine output <= 2 KiB), exact relevant excerpts/errors only; never dump raw logs, full ledgers or diffs. Fetch full content internally for SHA-guarded appends; read historical evidence on demand.
- Keep active checkpoint <= 8 KiB; retain all branch SHAs, run IDs and negative evidence in permanent history. Checkpoint each material result and before switching workstreams; new chats resume from this file + latest own checkpoint/role. Report <= 250 words per cycle unless user requests detail. Continue work during CI, no repetitive unchanged reruns.
- All existing DR XIV scope, ownership, semantic gates and revised review policy and 33 tracks remain in force. TL verifies/coordinates; BTD 100% breakthrough; PRC 100% qualification/delivery. No unauthorized source edits, force pushes, upstream merges or duplicate unqualified PRs. Exact outputs, paired warmed measurements, explicit activation/fallback, same baseline, no additive component FPS. Target RX9070XT 1440p RT / RX9060XT 1080p RT native 60+; no FG/upscaling/quality reduction; no physical title FPS verified.
 
## Source of truth / recent anchors
- Permanent ledger PHASES-8-10.md (this branch); PR-COMPLETION.md and PERFORMANCE-QUALIFICATION.md (tracking/pr-completion).
 
## PRC 35/30/25/10 — next
- Frame 35%: AMD UM parked, no capable runner; no bypass/repeat. Raw/payload deferred indexing c9fc15f CI47701124160 pending; compare actual cold/warm A/B. Arena repeated-only 2a2f222 CI47701266633 pending; preserve single fallback, exact offsets and batch gains. BTD readback 2b7ff4e CI47701103302 passed/handed off; qualify CPU allocations/map cost, cold/mixed and elapsed.
- HWRT 30%: #691/#429/#452/#602/#633/#634 Ready/mergeable, CI47687897221 current-head matrix passed without workaround. Split proposal posted to maintainer; preserve attribution/default-off, no duplicate layers or repeated conflict work. Actual ray/indirect elapsed.
- Shader 25%: #705 delivered; #693→#697→#704→#705. Retained e845e57 CI passed: paired cold -7.17% (6/8), mixed -45.27%, warm -58.88%; isolate on clean dependency and verify no systematic regression. Compiled plan 24/24 wins -75.56..-95.19% static selection; ordinal bcee4c0 CI47700994335 pending. BTD pure mutation payload cf505c6 passed/handed off; qualify real eligibility/elapsed. Preserve rejected candidates.
- Delivery 10%: #703/#704/#705 verified Ready/mergeable; no repeat. Publish qualified independent mechanisms, resolve draft blockers. Mandatory title prefix checked before creation and after publication. #692 external FPS evidence ledger 5731561. #313 closed, DR XV exclusive. PRC resume 00bfd85.

## BTD 50/35/15 — next
- BTD: ordinal and readback 2b7ff4e handed off, pure mutation payload cf505c6 passed. Mixed projection 13d23cd CI47701275643 pending; BTD owns correction. Allocation unverified; retain 80/15/5 and 50/35/15, unused shader to ABI. DR XV exclusive; #313 closed.
- ABI: compiled plan/ordinal remove repeated analysis/search. Next target whole redundant command preparation, payload publication and dispatch translation across actual mesh/pixel/RT/indirect paths. Use existing mutation/lifetime boundaries; avoid new caches/registries. Preserve cold/mixed costs. Clamp bypass/Vulkan graphics/RT parked.
- Ownership: readback bd1ed87 CI47699941260 failed exact landed row 0 (205 sentinel unchanged vs 0..15), resource.rs:4638. Diagnose actual landing/offset/fence/retirement vs oracle, fix exact semantics and rerun targeted initial gate. Then broader staging/CPU/GPU work elimination with proven physical alias/lifetime. No DR XV overlap.
- Shader: no credible independent candidate last cycle. Investigate only concrete high-cost dataflow/RT/indirect mechanisms with new evidence, hard cap 15%, unused to ABI. No rejected variants or repeat fork analysis.

## Outstanding follow-up evidence (not hardware-only promotion blockers)
No physical AMD execution for new candidates, actual title capture/activation, integrated frame acceleration or proven spill elimination. #692 external reported FPS is scoped. Prior parked negatives preserved. Do not equate static ISA/WARP with gameplay. Prioritize absolute nonoverlapping frame critical-path savings (60 FPS = 16.67ms). 
