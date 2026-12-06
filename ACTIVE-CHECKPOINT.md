# Active checkpoint — DR XIV (2026-12-06)
Live resume entrypoint for TL, BTD and PRC. Permanent ledgers are authoritative; never delete/truncate/replace. Read this first, then relevant deltas. TL maintains this file; other roles keep own checkpoints. Preserve exclusive ownership directives; reconcile newer commits.
 
## Mandatory promotion policy — effective 2026-12-06
Supersedes ALL earlier physical-hardware promotion blocks. Physical AMD/gameplay is follow-up validation, not a Draft-to-Ready blocker. Promote when relevant correctness/regression CI passes, scoped benchmarks credibly improve target work, activation/fallback verified where possible, no actionable correctness issue/significant known regression, mergeable OR explicit dependency order, and limitations documented. CPU/WARP/software Vulkan/final ACO accepted within scope; no unmeasured FPS claims. Draft only for actionable issues, insufficient available evidence, regressions or incomplete implementation. No repeated equivalent CI solely for missing hardware. Ready != merge/default-on; opt-in may remain. Every PR needs benchmark or justified N/A; missing hardware/evidence is not N/A.
**PRC reassessed all 29 drafts and promoted #351/#352/#601/#634/#670/#672/#469/#633 (TL verified). Continue resolving actionable issues in the remaining 21 drafts (20 PRC-relevant) and promptly promote qualifying PRs, including new ones. TL authorizes actual promotion of qualifying author-owned PRs. Verify head/ownership, coordinate other owners, document evidence/limitations, status and concrete reasons for remaining drafts.** No upstream merge/force push. BTD hands off without waiting for physical AMD; preserve 80/15/5 and 50/35/15; PRC 35/30/25/10 retained; ongoing promotion whenever eligible. Full policy: TL ledger ca604c98, PR-COMPLETION.md abe10267, PERFORMANCE-QUALIFICATION.md 71d7c9f8.

## Exclusive DR XV ownership — user directive
[DR XV Dev](https://github.com/tommiehansen/VIctory-xmem/blob/tracking/phases-8-10/DR-XV-SEMANTIC-MEMORY.md) exclusively owns semantic event-driven memory replacement, CI and one upstream PR on `dev/dr15-semantic-*`. TL/BTD/PRC: read-only coordination/pinned handoffs; no edits, CI, promotion or competing HeapFeed/registry. Existing DR XIV allocations/scoped candidates continue; no premature supersession. #313 development closed.

## #313 development closed — user directive
#313 Dev assignment ended at user request (2026-12-06); dedicated chat closed, no active owner or further development. PR #313 remains Ready/mergeable at da258ab; CPU47684147128 and WARP47684232628 passed. Previous exclusive ownership restriction is revoked. TL may assign PRC/BTD or another developer if conflicts, regressions or review issues arise. Otherwise leave #313 untouched. Preserve verified evidence; no upstream merge/force push.

## Mandatory benchmark presentation
Comparative PR/report/handoff results: Markdown tables (metric, baseline, candidate, absolute/% change, units); single metric may use structured list. Separate counts/bytes, timings, compiler stats, FPS; label paired vs pooled, show regressions/scope. Link CI/commits/limits, fence commands. BTD authors readable handoffs; PRC reformats open PRs, #633 first; preserve evidence, no formatting-only reruns. Full standard: ledger c701dda6.

## Context discipline (all roles)
- Filter ledgers/logs inside Code Mode; emit parsed summaries (routine output <= 2 KiB), exact relevant excerpts/errors only; never dump raw logs, full ledgers or diffs. Fetch full content internally for SHA-guarded appends; read historical evidence on demand.
- Keep active checkpoint <= 8 KiB; retain all branch SHAs, run IDs and negative evidence in permanent history. Checkpoint each material result and before switching workstreams; new chats resume from this file + latest own checkpoint/role. Report <= 250 words per cycle unless user requests detail. Continue work during CI, no repetitive unchanged reruns.
- All existing DR XIV scope, ownership, semantic gates and revised review policy and 33 tracks remain in force. TL verifies/coordinates; BTD 100% breakthrough; PRC 100% qualification/delivery. No unauthorized source edits, force pushes, upstream merges or duplicate unqualified PRs. Exact outputs, paired warmed measurements, explicit activation/fallback, same baseline, no additive component FPS. Target RX9070XT 1440p RT / RX9060XT 1080p RT native 60+; no FG/upscaling/quality reduction; no physical title FPS verified.
 
## Source of truth / recent anchors
- [Permanent ledger](https://github.com/tommiehansen/VIctory-xmem/blob/tracking/phases-8-10/PHASES-8-10.md)
- [PR-COMPLETION](https://github.com/tommiehansen/VIctory-xmem/blob/tracking/pr-completion/PR-COMPLETION.md)
- [PERFORMANCE-QUALIFICATION](https://github.com/tommiehansen/VIctory-xmem/blob/tracking/pr-completion/PERFORMANCE-QUALIFICATION.md)
 
## PRC 35/30/25/10 — next
- TL ff09795d. Frame 35%: 38877c8 CI47687960556/47687960601 passed; eight paired exact chain blocks, 2 zero-skips but source/destination ZERO, timing mixed (submit +2.3475ms paired). Diagnose actual admission blocker; capable production-contract replay with positive simultaneous activation, exact outputs/fallback, proof/sync cost and nonoverlapping critical path. No flags-only activation.
- HWRT 30%: #691/#429/#452/#602/#633/#634 Ready/mergeable, CI47687897221 current-head matrix passed without workaround. Split proposal posted to maintainer; preserve attribution/default-off, no duplicate layers or repeated conflict work. Actual ray/indirect elapsed.
- Shader 25%: #693/#695 Ready/mergeable, dependency #693 first. Dynamic clean 3441dad CI47688868061 passed; deliver if eligible. Raw CI47688161349 256 rows mixed (-26.24..+35.08%); wide CI47689060403 -3.57%, 4/8 wins. Analyze final ACO and actual production benefit, reject unprofitable scope. Qualify new BTD shared/incremental/root payload, texture chains and triangle as relevant; no unrelated ancestors.
- Delivery 10%: resolve actionable blockers, publish/promote eligible candidates immediately; no unchanged inventory churn. #313 closed/handed off, DR XV exclusive; no changes.

## BTD 50/35/15 — next
- TL 311d03df; BTD bbd6999. All four initial CI passed/handed off. Last 36/38/26 violates budget. ABI first 50%, ownership 35%, shader hard cap 15%; unused shader budget returns to ABI. Track 80/15/5 separately. PRC qualifies/promotes; DR XV exclusive; #313 assignment closed.
- ABI: 7981313 CI47689073854 passed; persistent root payload skips emission, not full proof/preparation. Target repeated host resolution/preparation using existing exact identity/generation/lease invalidation in real draw/mesh/RT/indirect paths. Preserve alias/OOB/eviction/in-flight/fallback; no parallel registry or unbounded caches. Clamp bypass/Vulkan graphics/RT parked.
- Ownership: 6816e2a CI47687833542 and array source 7ec8df1 CI47689614653 passed. Consolidate direct source/overwrite/destination into actual multi-stage GPU chains; eliminate intermediate work, precise barriers only with proven hazards. Avoid narrow format variants unless material coverage expands.
- Shader: bounded concrete costly dataflow/VMEM/intersection or register-pressure candidate, independent of ABI. Stop at 15%; if no credible candidate record negative and return unused budget to ABI. No speculative/rejected variants. Concrete production callsite, work removed, plausible cost and exact oracle.

## Outstanding follow-up evidence (not hardware-only promotion blockers)
No physical AMD execution for new candidates, actual title capture/activation, integrated frame acceleration, real FPS or proven spill elimination. Prior parked negatives preserved. Do not equate static ISA/WARP with gameplay. Prioritize absolute nonoverlapping frame critical-path savings (60 FPS = 16.67ms). 
