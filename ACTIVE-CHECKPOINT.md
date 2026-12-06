# Active checkpoint — DR XIV (2026-12-06)
Live resume entrypoint for TL, BTD and PRC. Permanent ledgers are authoritative; never delete/truncate/replace. Read this first, then relevant deltas. TL maintains this file; other roles keep own checkpoints. Preserve exclusive ownership directives; reconcile newer commits.
 
## Mandatory promotion policy — effective 2026-12-06
Supersedes ALL earlier physical-hardware promotion blocks. Physical AMD/gameplay is follow-up validation, not a Draft-to-Ready blocker. Promote when relevant correctness/regression CI passes, scoped benchmarks credibly improve target work, activation/fallback verified where possible, no actionable correctness issue/significant known regression, mergeable OR explicit dependency order, and limitations documented. CPU/WARP/software Vulkan/final ACO accepted within scope; no unmeasured FPS claims. Draft only for actionable issues, insufficient available evidence, regressions or incomplete implementation. No repeated equivalent CI solely for missing hardware. Ready != merge/default-on; opt-in may remain. Every PR needs benchmark or justified N/A; missing hardware/evidence is not N/A.
**PRC reassessed all 29 drafts and promoted #351/#352/#601/#634/#670/#672/#469/#633 (TL verified). Continue resolving actionable issues in the remaining 21 drafts (20 PRC-relevant) and promptly promote qualifying PRs, including new ones. TL authorizes actual promotion of qualifying author-owned PRs. Verify head/ownership, coordinate other owners, document evidence/limitations, status and concrete reasons for remaining drafts.** No upstream merge/force push. BTD hands off without waiting for physical AMD; preserve 80/15/5 and 50/35/15; PRC 35/30/25/10 retained; ongoing promotion whenever eligible. Full policy: TL ledger ca604c98, PR-COMPLETION.md abe10267, PERFORMANCE-QUALIFICATION.md 71d7c9f8.

## Exclusive DR XV ownership — user directive
[DR XV Dev](https://github.com/tommiehansen/VIctory-xmem/blob/tracking/phases-8-10/DR-XV-SEMANTIC-MEMORY.md) exclusively owns semantic event-driven memory replacement, CI and one upstream PR on `dev/dr15-semantic-*`. TL/BTD/PRC: read-only coordination/pinned handoffs; no edits, CI, promotion or competing HeapFeed/registry. Existing DR XIV allocations/scoped candidates continue; no premature supersession. DR XV latest recorded sparse wall regression +16.23%; admission disabled, owner resolves. #313 development closed.

## Exclusive full HWRT ownership — user directive
Dedicated HWRT developer owns entire stack (#691/#429/#452/#602/#633/#634, dependencies and #658): research, fixes, CI, benchmarks, PR publication/descriptions and reviews. TL read-only coordination; BTD/PRC no HWRT work or overlapping edits; reallocate HWRT budget to non-HWRT under TL. Preserve attribution, pinned evidence, PR-FORMAT.md; no upstream merge/force push. [HWRT-ISSUE-658.md](https://github.com/tommiehansen/VIctory-xmem/blob/tracking/phases-8-10/HWRT-ISSUE-658.md) authoritative: six archives 051/052/053/058/059/060; 9463c94 CI47707919276 native passed, Windows pending at last recorded observation. Separate fix branches; physical AMD multi-lap evidence required for leak resolution.


## #313 development closed — user directive
#313 Dev assignment ended at user request (2026-12-06); dedicated chat closed, no active owner or further development. PR #313 remains Ready/mergeable at da258ab; CPU47684147128 and WARP47684232628 passed. Previous exclusive ownership restriction is revoked. TL may assign PRC/BTD or another developer if conflicts, regressions or review issues arise. Otherwise leave #313 untouched. Preserve verified evidence; no upstream merge/force push.

## Mandatory benchmark presentation
Comparative PR/report/handoff results: Markdown tables (metric, baseline, candidate, absolute/% change, units); single metric may use structured list. Separate counts/bytes, timings, compiler stats, FPS; label paired vs pooled, show regressions/scope. Link CI/commits/limits, fence commands. BTD authors readable handoffs; PRC reformats open PRs, #633 first; preserve evidence, no formatting-only reruns. Full standard: ledger c701dda6.

## Mandatory public PR format
Before creation/update/Ready, enforce PR-FORMAT.md (tracking/phases-8-10): exact four headings, current benchmark table, merge rationale, then separator/details. Titles Type: Scope - Description, uppercase acronyms. PRC must audit/fix all author PR bodies now, metadata only, verify after writes; no format-only CI.


## Context discipline (all roles)
- Filter ledgers/logs inside Code Mode; emit parsed summaries (routine output <= 2 KiB), exact relevant excerpts/errors only; never dump raw logs, full ledgers or diffs. Fetch full content internally for SHA-guarded appends; read historical evidence on demand.
- Keep active checkpoint <= 8 KiB; retain all branch SHAs, run IDs and negative evidence in permanent history. Checkpoint each material result and before switching workstreams; new chats resume from this file + latest own checkpoint/role. Report <= 250 words per cycle unless user requests detail. Continue work during CI, no repetitive unchanged reruns.
- All existing DR XIV scope, ownership, semantic gates and revised review policy and 33 tracks remain in force. TL verifies/coordinates; BTD 100% breakthrough; PRC 100% qualification/delivery. No unauthorized source edits, force pushes, upstream merges or duplicate unqualified PRs. Exact outputs, paired warmed measurements, explicit activation/fallback, same baseline, no additive component FPS. Target RX9070XT 1440p RT / RX9060XT 1080p RT native 60+; no FG/upscaling/quality reduction; no physical title FPS verified.
 
## Source of truth / recent anchors
- Permanent ledger PHASES-8-10.md (this branch); PR-COMPLETION.md and PERFORMANCE-QUALIFICATION.md (tracking/pr-completion).
 
## PRC 35/30/25/10 — next
- Frame 35%: AMD UM parked. Readback isolated 172a843 CI47703340599 passed; alloc -2.69/-73.16/-96.53%, map -10/-36.67/-82.25% (1/4/32); deliver. Upload fd6c550 CI47703539845 green despite host texture Arc lifetime assertion failure; resolve before delivery, paired 1/2/32 -0.45/+0.53/-93.20%. Raw f123378 CI47703651290 known WARP failure; inspect parent A/B. Qualify BTD direct region f7390cd and snapshot 953e24e.
- Former HWRT 30%: reserved for TL reallocation to non-HWRT; dedicated HWRT owner exclusively handles stack. No PRC HWRT edits/CI/publication.
- Shader 25%: #707/#708 delivered, preserve #693→#697→#704→#705→#707→#708. Mutation payload continuous mutation +3.67..10.35%; fix. Projection/root tables 44e8d2a CI47704110784 pending; actual table elapsed needed. Qualify root batching e930428, actual activation and singleton/mixed timing. Preserve rejected candidates.
- Delivery 10%: #703/#704/#705/#707/#708 Ready/mergeable; #707/#708 titles verified. Publish independently qualified mechanisms; no repeat. Title prefix mandatory. #692 external FPS evidence ledger 5731561. #313 closed, DR XV exclusive. PRC resume 7a44507.

## BTD 50/35/15 — next
- d276074: prior handoffs complete. Streamed roots 0734079 CI47708125878 and direct readback e04a849 CI47708489950 PASS; hand off. 80/15/5; unused shader to ABI. No HWRT/DR XV/#313 edits.
- ABI: eliminate high-frequency dispatch/draw prep beyond streamed roots; keep exact memory::ready and mutation/lifetime checks. No extra caches.
- Ownership: expand transfer/readback elimination only with proven exact physical ownership, pitch/alias/lifetime/fallback. No unsafe watched bypass or same-buffer copies.
- Shader: credible new non-HWRT evidence only.

## Outstanding follow-up evidence (not hardware-only promotion blockers)
No physical AMD execution for new candidates, actual title capture/activation, integrated frame acceleration or proven spill elimination. #692 external reported FPS is scoped. Prior parked negatives preserved. Do not equate static ISA/WARP with gameplay. Prioritize absolute nonoverlapping frame critical-path savings (60 FPS = 16.67ms). 
