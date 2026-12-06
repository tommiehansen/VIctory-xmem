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

## Context discipline (all roles)
- Filter ledgers/logs inside Code Mode; emit parsed summaries (routine output <= 2 KiB), exact relevant excerpts/errors only; never dump raw logs, full ledgers or diffs. Fetch full content internally for SHA-guarded appends; read historical evidence on demand.
- Keep active checkpoint <= 8 KiB; retain all branch SHAs, run IDs and negative evidence in permanent history. Checkpoint each material result and before switching workstreams; new chats resume from this file + latest own checkpoint/role. Report <= 250 words per cycle unless user requests detail. Continue work during CI, no repetitive unchanged reruns.
- All existing DR XIV scope, ownership, semantic gates and revised review policy and 33 tracks remain in force. TL verifies/coordinates; BTD 100% breakthrough; PRC 100% qualification/delivery. No unauthorized source edits, force pushes, upstream merges or duplicate unqualified PRs. Exact outputs, paired warmed measurements, explicit activation/fallback, same baseline, no additive component FPS. Target RX9070XT 1440p RT / RX9060XT 1080p RT native 60+; no FG/upscaling/quality reduction; no physical title FPS verified.
 
## Source of truth / recent anchors
- Permanent ledger PHASES-8-10.md (this branch); PR-COMPLETION.md and PERFORMANCE-QUALIFICATION.md (tracking/pr-completion).
 
## PRC 35/30/25/10 — next
- Frame 35%: 38877c8 zero direct hits, submit +2.3475ms paired. 029e219 adds guest destination/real UM; CI47695350356 passed, 47695350475 running. Require simultaneous positive production counters, exact output/fallback, proof/sync overhead and nonoverlapping critical path. Raw+payload stack 5c7feca CI47695704287/47695704384 running; qualify actual repeated bind savings.
- HWRT 30%: #691/#429/#452/#602/#633/#634 Ready/mergeable, CI47687897221 current-head matrix passed without workaround. Split proposal posted to maintainer; preserve attribution/default-off, no duplicate layers or repeated conflict work. Actual ray/indirect elapsed.
- Shader 25%: #693/#695/#697 Ready/mergeable, #693 first. Dynamic raw 256 timings -26.24..+35.08%; reject blanket activation despite ACO -90..-101 instructions. Wide-page rejected (4/8 wins, +17..31 ISA). Triangle 433f1e0 CI47695881828 running. Qualify new coherent ABI stack 7336f3c→c655b38 and direct scratch 9d3c37f; no unrelated ancestors.
- Delivery 10%: resolve actionable blockers, publish/promote eligible candidates immediately; no unchanged inventory churn. #313 closed/handed off, DR XV exclusive; no changes.

## BTD 50/35/15 — next
- BTD 2233cab: all three pins passed/handed off. Last proxy 62/38/0 tech, 61/31/8 work type; correct toward 80/15/5. ABI 50%, ownership 35%, shader cap 15% (unused returns to ABI). PRC qualifies; DR XV exclusive; #313 closed.
- ABI: 7981313, 7336f3c, c655b38 already handed off. Next remove remaining per-draw/dispatch proof, key construction, descriptor writes or host translation via existing exact generations and mutation boundaries. Target actual mesh/pixel/RT/indirect callsites, cost cold/mixed hits; no new parallel registry, unsafe lifetime or unbounded caches. Clamp bypass/Vulkan graphics/RT parked.
- Ownership: 6816e2a/7ec8df1/9d3c37f already handed off. PRC integrated scratch at d2842f4. Target remaining intermediate staging, redundant transitions and proven dependency waits in existing production chains, not DR XV replacement. Virtual-range disjointness alone cannot prove nonalias. Avoid narrow variants.
- Shader: one bounded candidate for material VMEM, intersection, divergence or register-pressure costs; compare existing upstream and known fork implementations. Stop at 15%, return unused to ABI; no speculative/rejected variants. Concrete production callsite, work removed, plausible cost and exact oracle.

## Outstanding follow-up evidence (not hardware-only promotion blockers)
No physical AMD execution for new candidates, actual title capture/activation, integrated frame acceleration, real FPS or proven spill elimination. Prior parked negatives preserved. Do not equate static ISA/WARP with gameplay. Prioritize absolute nonoverlapping frame critical-path savings (60 FPS = 16.67ms). 
