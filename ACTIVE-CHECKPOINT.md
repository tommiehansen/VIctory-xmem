# Active checkpoint — DR XIV (2026-12-06)
Names from 2026-12-07: Lead (Technical Lead/TL), Dev (Breakthrough Developer/BTD), PR (PR Completion/PRC). Same roles, owners, budgets/tasks; old labels are aliases. Lead owns this file; Dev/PR own checkpoints. Read first, then ledger deltas; preserve history, ownership and newer commits.
 
## Mandatory promotion policy — effective 2026-12-06
Supersedes ALL earlier physical-hardware promotion blocks. Physical AMD/gameplay is follow-up validation, not a Draft-to-Ready blocker. Promote when relevant correctness/regression CI passes, scoped benchmarks credibly improve target work, activation/fallback verified where possible, no actionable correctness issue/significant known regression, mergeable OR explicit dependency order, and limitations documented. CPU/WARP/software Vulkan/final ACO accepted within scope; no unmeasured FPS claims. Draft only for actionable issues, insufficient available evidence, regressions or incomplete implementation. No repeated equivalent CI solely for missing hardware. Ready != merge/default-on; opt-in may remain. Every PR needs benchmark or justified N/A; missing hardware/evidence is not N/A.
**PR reassessed all 29 drafts and promoted #351/#352/#601/#634/#670/#672/#469/#633 (Lead verified). Continue resolving actionable issues in the remaining 21 drafts (20 PR-relevant) and promptly promote qualifying PRs, including new ones. Lead authorizes actual promotion of qualifying author-owned PRs. Verify head/ownership, coordinate other owners, document evidence/limitations, status and concrete reasons for remaining drafts.** No upstream merge/force push. Dev hands off without waiting for physical AMD; preserve 80/15/5 and 50/35/15; PR 35/30/25/10 retained; ongoing promotion whenever eligible. Full policy: Lead ledger ca604c98, PR-COMPLETION.md abe10267, PERFORMANCE-QUALIFICATION.md 71d7c9f8.

## Exclusive DR XV ownership — user directive
[DR XV Dev](https://github.com/tommiehansen/VIctory-xmem/blob/tracking/phases-8-10/DR-XV-SEMANTIC-MEMORY.md) exclusively owns semantic event-driven memory replacement, CI and one upstream PR on `dev/dr15-semantic-*`. Lead/Dev/PR: read-only coordination/pinned handoffs; no edits, CI, promotion or competing HeapFeed/registry. Existing DR XIV allocations/scoped candidates continue; no premature supersession. DR XV latest recorded sparse wall regression +16.23%; admission disabled, owner resolves. #313 development closed.

## Exclusive full HWRT ownership — user directive
Dedicated HWRT owner: all HWRT (#691/#429/#452/#602/#595/#633/#634/#713/#714, dependencies, #658). Lead read-only; Dev/PR no HWRT work. Strict no-regression gate; owner promotes qualifying drafts, no upstream merges/force push. [HWRT-ISSUE-658.md](https://github.com/tommiehansen/VIctory-xmem/blob/tracking/phases-8-10/HWRT-ISSUE-658.md) authoritative. #714 Ready/mergeable 7467462, CI47712042135 160 tests/80 paired wins; integrated CI47713162359 pending. #713 Draft 7682ea9, packed allocation gains but bookkeeping regression, real-resource CI47713087744 pending. #595 Draft. Physical GTT leak resolution unproven; preserve attribution, evidence and PR-FORMAT.md.


## #313 development closed — user directive
#313 Dev assignment ended at user request (2026-12-06); dedicated chat closed, no active owner or further development. PR #313 remains Ready/mergeable at da258ab; CPU47684147128 and WARP47684232628 passed. Previous exclusive ownership restriction is revoked. Lead may assign PR/Dev or another developer if conflicts, regressions or review issues arise. Otherwise leave #313 untouched. Preserve verified evidence; no upstream merge/force push.

## Mandatory benchmark presentation
Comparative PR/report/handoff results: Markdown tables (metric, baseline, candidate, absolute/% change, units); single metric may use structured list. Separate counts/bytes, timings, compiler stats, FPS; label paired vs pooled, show regressions/scope. Link CI/commits/limits, fence commands. Dev authors readable handoffs; PR reformats open PRs, #633 first; preserve evidence, no formatting-only reruns. Full standard: ledger c701dda6.

## Mandatory public PR format
Before creation/update/Ready, enforce PR-FORMAT.md (tracking/phases-8-10): exact four headings, current benchmark table, merge rationale, then separator/details. Titles Type: Scope - Description, uppercase acronyms. PR must audit/fix all author PR bodies now, metadata only, verify after writes; no format-only CI.


## Context discipline (all roles)
- Filter ledgers/logs inside Code Mode; emit parsed summaries (routine output <= 2 KiB), exact relevant excerpts/errors only; never dump raw logs, full ledgers or diffs. Fetch full content internally for SHA-guarded appends; read historical evidence on demand.
- Keep active checkpoint <= 8 KiB; retain all branch SHAs, run IDs and negative evidence in permanent history. Checkpoint each material result and before switching workstreams; new chats resume from this file + latest own checkpoint/role. Report <= 250 words per cycle unless user requests detail. Continue work during CI, no repetitive unchanged reruns.
- All existing DR XIV scope, ownership, semantic gates and revised review policy and 33 tracks remain in force. Lead verifies/coordinates; Dev 100% breakthrough; PR 100% qualification/delivery. No unauthorized source edits, force pushes, upstream merges or duplicate unqualified PRs. Exact outputs, paired warmed measurements, explicit activation/fallback, same baseline, no additive component FPS. Target RX9070XT 1440p RT / RX9060XT 1080p RT native 60+; no FG/upscaling/quality reduction; no physical title FPS verified.
 
## Source of truth / recent anchors
- Permanent ledger PHASES-8-10.md (this branch); PR-COMPLETION.md and PERFORMANCE-QUALIFICATION.md (tracking/pr-completion).
 
## PR 50/40/10 — next
- Frame 50%: P0 #608 still Ready; return Draft, diagnose/fix. P1 #356 actual pressure with telemetry, no AMD UM reopening. Card Fill 39c3310 CI47714699393, Card Span 8520939 CI47715011232 pending; strict actual activation/fallback, no simulated GPU timing claims. Direct Regions placement, Snapshot connector block remain. Adjacent reuse +2.21% singleton parked.
- ABI/shader 40%: Mutation actual dispatch 7adee5f CI47714509743 pending. #574 cbf81b7 CI47714971246 36 ACO compilations pending; compare all 3 modes, no static-to-FPS inference. Census eee1d5d Dev pending. Root batching +13.28%, color +35.30% parked. Native Projection regressions, Root Table elapsed, #582 actual mappings, ordinary depth and remaining independent handoffs.
- Delivery 10%: #717 Ready/mergeable, exact blobs verified; #710/#712/#715/#716 delivered (#716 depends #703). #586 document negative evidence, Draft. #574 update existing PR and notify Milkhaus-tech only after verified benefit. External follow-ups ledger dd949b8. Resume 0d7d819. PR-FORMAT.md; HWRT/DR XV/#313 excluded.

## Dev 50/35/15 — next
- 5eff04f: previous handoffs complete. #574 core 3de9384 CI47714292458 PASS/handed off; census eee1d5d CI47714718938 pending, hand off after pass. PR owns core qualification/update/tester notification. 80/15/5; HWRT/DR XV/#313 excluded.
- ABI: resume independent high-impact render/dispatch savings; exact identities/mutation/lifetime, no new caches. Minimal dependency maps, no duplicate CI.
- Ownership: resume whole-transfer/wait elimination with ownership proof and fallback; no unsafe aliases/writer reuse.
- Shader 15%: finish #574 census (recorded, not executed counts); no new core edits during PR qualification. Then #467 activation census (merged, 109426 unchanged pipelines); coordinate existing PR shader work. Credible new benefit only.

## Outstanding evidence (not hardware-only promotion blockers)
Actual title activation, integrated frame acceleration and physical AMD elapsed remain unproven for new candidates. Preserve scoped #692 evidence and prior negatives; no static ISA/WARP to FPS inference. Target 16.67ms frame budget. 
