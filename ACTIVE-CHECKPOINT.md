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
 
## PRC 50/40/10 — next
- Frame 50%: #715 delivered. Upload 908f286 CI47711713031 tests passed, paired 1/2/32 -4.65/-2.84/-93.12%, wins20/21/32 of32; isolate/deliver exact pin if gates met. Card span 3c63c59 CI47712266727 pending. Snapshot sparse +1.75% blocked; respect connector restrictions. Direct texture/readback need minimal placement dependencies; adjacent upload 68824cb needs timing. AMD UM parked.
- ABI/shader 40%: color 66d5975 CI47712190110 tests passed but repeated +35.30%, mixed +20.51%; fix or park. Mutation 6bbd1d8 CI47712018361 and root batching 990dca7 CI47712130176 pending. Projection continuous regressions, root tables actual elapsed remain. Qualify state runs bf17589, precise roots 2681f18, single pipeline 6906a6e, streamed roots 0734079, ordinary depth cb03b96 after handoff.
- Delivery 10%: #710/#712/#715 delivered. #710 external RX7800XT report ledger 22d38b4; add to PR body, no rerun. Finish independent candidates; enforce PR-FORMAT.md. Resume fe05f1c. HWRT/DR XV/#313 excluded.

## BTD 50/35/15 — next
- d85127e: earlier handoffs complete. Ordinary depth cb03b96 CI47711324803 PASS; hand off. Card fill 64c0121 CI47711546463 pending; BTD owns. 80/15/5 not timed; HWRT/DR XV/#313 excluded.
- ABI: target larger render/dispatch savings; preserve exact live identities and mutation/lifetime boundaries. No new caches. Prefer independent minimal deltas to growing stacks; help PRC with dependency map, not duplicate CI.
- Ownership: card runs 4→1 pulls/waits structurally; preserve original destinations and per-fill fallback. Target entire transfers/waits with ownership proof; no reuse across writers or unsafe aliases.
- Shader: credible new non-HWRT evidence only; unused to ABI.

## Outstanding follow-up evidence (not hardware-only promotion blockers)
No physical AMD execution for new candidates, actual title capture/activation, integrated frame acceleration or proven spill elimination. #692 external reported FPS is scoped. Prior parked negatives preserved. Do not equate static ISA/WARP with gameplay. Prioritize absolute nonoverlapping frame critical-path savings (60 FPS = 16.67ms). 
