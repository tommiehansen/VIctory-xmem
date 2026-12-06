# Active checkpoint — DR XIV (2026-12-06)
Live resume entrypoint for TL, BTD and PRC. Permanent ledgers are authoritative; never delete/truncate/replace. Read this first, then relevant deltas. TL maintains this file; other roles keep own checkpoints. Preserve exclusive ownership directives; reconcile newer commits.
 
## Mandatory promotion policy — effective 2026-12-06
Supersedes ALL earlier physical-hardware promotion blocks. Physical AMD/gameplay is follow-up validation, not a Draft-to-Ready blocker. Promote when relevant correctness/regression CI passes, scoped benchmarks credibly improve target work, activation/fallback verified where possible, no actionable correctness issue/significant known regression, mergeable OR explicit dependency order, and limitations documented. CPU/WARP/software Vulkan/final ACO accepted within scope; no unmeasured FPS claims. Draft only for actionable issues, insufficient available evidence, regressions or incomplete implementation. No repeated equivalent CI solely for missing hardware. Ready != merge/default-on; opt-in may remain. Every PR needs benchmark or justified N/A; missing hardware/evidence is not N/A.
**PRC reassessed all 29 drafts and promoted #351/#352/#601/#634/#670/#672/#469/#633 (TL verified). Continue resolving actionable issues in the remaining 21 drafts (20 PRC-relevant) and promptly promote qualifying PRs, including new ones. TL authorizes actual promotion of qualifying author-owned PRs. Verify head/ownership, coordinate other owners, document evidence/limitations, status and concrete reasons for remaining drafts.** No upstream merge/force push. BTD hands off without waiting for physical AMD; preserve 80/15/5 and 50/35/15; PRC 35/30/25/10 retained; ongoing promotion whenever eligible. Full policy: TL ledger ca604c98, PR-COMPLETION.md abe10267, PERFORMANCE-QUALIFICATION.md 71d7c9f8.

## Exclusive DR XV ownership — user directive
[DR XV Dev](https://github.com/tommiehansen/VIctory-xmem/blob/tracking/phases-8-10/DR-XV-SEMANTIC-MEMORY.md) exclusively owns semantic event-driven memory replacement, CI and one upstream PR on `dev/dr15-semantic-*`. TL/BTD/PRC: read-only coordination/pinned handoffs; no edits, CI, promotion or competing HeapFeed/registry. Existing DR XIV allocations/scoped candidates continue; no premature supersession. DR XV latest recorded sparse wall regression +16.23%; admission disabled, owner resolves. #313 development closed.

## Exclusive full HWRT ownership — superseding user directive (2026-12-06)
Dedicated HWRT developer now owns the entire HWRT stack, not just #658: all related PRs (including #691/#429/#452/#602/#633/#634 and other HWRT dependencies), research, source fixes, benchmarks/CI, upstream publication and PR descriptions/review follow-up. TL coordinates/read-only; BTD and PRC must not perform HWRT development, qualification, publication or overlapping edits; transfer their HWRT work to this owner and reallocate those budgets to non-HWRT tracks under TL. Preserve attribution, pinned evidence and merge restrictions; no force pushes or upstream merges. Follow PR-FORMAT.md. Dedicated checkpoint HWRT-ISSUE-658.md remains authoritative for HWRT. User authorizes publishing fixes upstream via PRs and updating existing author-owned PRs. Physical gameplay claims require physical evidence.

## HWRT leak investigation — dedicated owner (user directive, 2026-12-06)
[Dedicated HWRT checkpoint](https://github.com/tommiehansen/VIctory-xmem/blob/tracking/phases-8-10/HWRT-ISSUE-658.md): archive analysis + candidate 9463c94, CI47707919276 native passed; Windows pending. See dedicated file for evidence and next gates.
Dedicated HWRT developer owns issue lobomfz/VIctory-xmem#658 memory retention/leak investigation on the #452 stack, including diagnosis, isolated fixes and regression tests. TL, BTD and PRC: coordinate/read-only for overlapping leak work; avoid concurrent edits to the affected HWRT lifetime/reclamation paths and #452 branch until handoff. Other assigned work remains unchanged. Use separate fix branch; no upstream merge/force push. All six reporter archives 051/052/053/058/059/060 are under analysis. Physical AMD multi-lap validation required to claim leak resolved; do not infer resolution from CPU CI.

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
- HWRT 30%: #691/#429/#452/#602/#633/#634 Ready/mergeable, CI47687897221 current-head matrix passed without workaround. Split proposal posted to maintainer; preserve attribution/default-off, no duplicate layers or repeated conflict work. Actual ray/indirect elapsed.
- Shader 25%: #707/#708 delivered, preserve #693→#697→#704→#705→#707→#708. Mutation payload continuous mutation +3.67..10.35%; fix. Projection/root tables 44e8d2a CI47704110784 pending; actual table elapsed needed. Qualify root batching e930428, actual activation and singleton/mixed timing. Preserve rejected candidates.
- Delivery 10%: #703/#704/#705/#707/#708 Ready/mergeable; #707/#708 titles verified. Publish independently qualified mechanisms; no repeat. Title prefix mandatory. #692 external FPS evidence ledger 5731561. #313 closed, DR XV exclusive. PRC resume 7a44507.

## BTD 50/35/15 — next
- a5b35ad: prior handoffs complete. 9c217cc CI47706713183 and 6906a6e CI47706894054 PASS; hand off. 80/15/5; unused shader to ABI. DR XV/#313/#658 leak ownership respected.
- ABI: eliminate draw/dispatch preparation; exact ordering/mutation/lifetime. No new caches; ready bypass/clamp/Vulkan interop parked.
- Ownership: eliminate pulls/transfers with exact ownership/dirty/lifecycle proof and fallback. No unsafe watched bypass or same-buffer copy.
- Shader: credible new evidence only.

## Outstanding follow-up evidence (not hardware-only promotion blockers)
No physical AMD execution for new candidates, actual title capture/activation, integrated frame acceleration or proven spill elimination. #692 external reported FPS is scoped. Prior parked negatives preserved. Do not equate static ISA/WARP with gameplay. Prioritize absolute nonoverlapping frame critical-path savings (60 FPS = 16.67ms). 
