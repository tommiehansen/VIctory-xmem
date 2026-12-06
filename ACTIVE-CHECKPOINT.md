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
- Frame 35%: AMD UM parked; no bypass/repeat. Raw/payload c9fc15f cold/warm improved vs interim, cache-off cold +1..1.35us remains; qualify exact parent A/B. Arena 2a2f222 single +1.79%, batch -93.05%; fix. Readback CI47701958062 passed: paired alloc -3.60/-71.74/-96.23%, map 0/-29.23/-82.99% for 1/4/32; isolate/deliver if scoped gates pass.
- HWRT 30%: #691/#429/#452/#602/#633/#634 Ready/mergeable, CI47687897221 current-head matrix passed without workaround. Split proposal posted to maintainer; preserve attribution/default-off, no duplicate layers or repeated conflict work. Actual ray/indirect elapsed.
- Shader 25%: Retained isolated 96e574a CI47701865084 passed, all 24 wins: cold -12.31%, mixed -46.86%, warm -59.50%; deliver. Plan+ordinal e795d92 CI47702328028 failed duplicate USER_NATIVE_DYNAMIC_CBV import draw.rs:122; fix. Mutation payload CI47702047785 pending; BTD mixed projection 13d23cd and root tables e0a5c18 passed/handed off. Preserve #693→#697→#704→#705, rejected candidates.
- Delivery 10%: #703/#704/#705 verified Ready/mergeable; no repeat. Publish qualified independent mechanisms, resolve draft blockers. Mandatory title prefix checked before creation and after publication. #692 external FPS evidence ledger 5731561. #313 closed, DR XV exclusive. PRC resume cf5cce0.

## BTD 50/35/15 — next
- BTD d65affd: projection 13d23cd and root tables e0a5c18 handed off. Direct region initial CI47702552922 passed; final f7390cd CI47702816347 pending, BTD owns. Allocation unverified; 80/15/5 and 50/35/15, unused shader to ABI. DR XV exclusive; #313 closed.
- ABI: retained root tables and payloads now skip repeated preparation. Target remaining high-frequency command translation, draw/dispatch setup and redundant work across actual mesh/pixel/compute/indirect paths. Rank by absolute cost and frequency; extend exact mutation-driven boundaries, no parallel caches. Global memory::ready bypass rejected absent maintenance proof. Clamp bypass/Vulkan graphics/RT parked.
- Ownership: finish f7390cd initial gate then handoff. Target whole intermediate staging, transfer and allocation operations in broader production paths; preserve physical aliases, synchronization, retirement and fallback. Avoid minor arena variants or DR XV duplication. No physical UM claim from WARP.
- Shader: no credible independent candidate last cycle. Investigate only concrete high-cost dataflow/RT/indirect mechanisms with new evidence, hard cap 15%, unused to ABI. No rejected variants or repeat fork analysis.

## Outstanding follow-up evidence (not hardware-only promotion blockers)
No physical AMD execution for new candidates, actual title capture/activation, integrated frame acceleration or proven spill elimination. #692 external reported FPS is scoped. Prior parked negatives preserved. Do not equate static ISA/WARP with gameplay. Prioritize absolute nonoverlapping frame critical-path savings (60 FPS = 16.67ms). 
