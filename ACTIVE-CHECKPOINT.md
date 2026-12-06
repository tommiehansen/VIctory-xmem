# Active checkpoint — DR XIV (2026-12-06)
Live resume entrypoint for TL, BTD, PRC and #313 Dev. Permanent ledgers are authoritative; never delete/truncate/replace. Read this first, then relevant deltas. TL maintains this file; other roles keep own checkpoints. Preserve exclusive ownership directives; reconcile newer commits.
 
## Mandatory promotion policy — effective 2026-12-06
Supersedes ALL earlier physical-hardware promotion blocks. Physical AMD/gameplay is follow-up validation, not a Draft-to-Ready blocker. Promote when relevant correctness/regression CI passes, scoped benchmarks credibly improve target work, activation/fallback verified where possible, no actionable correctness issue/significant known regression, mergeable OR explicit dependency order, and limitations documented. CPU/WARP/software Vulkan/final ACO accepted within scope; no unmeasured FPS claims. Draft only for actionable issues, insufficient available evidence, regressions or incomplete implementation. No repeated equivalent CI solely for missing hardware. Ready != merge/default-on; opt-in may remain. Every PR needs benchmark or justified N/A; missing hardware/evidence is not N/A.
**PRC reassessed all 29 drafts and promoted #351/#352/#601/#634/#670/#672/#469/#633 (TL verified). Continue resolving actionable issues in the remaining 21 drafts (20 PRC-relevant) and promptly promote qualifying PRs, including new ones. TL authorizes actual promotion of qualifying author-owned PRs. Verify head/ownership, coordinate other owners, document evidence/limitations, status and concrete reasons for remaining drafts.** No upstream merge/force push. BTD hands off without waiting for physical AMD; preserve 80/15/5 and 50/35/15; PRC 35/30/25/10 retained; ongoing promotion whenever eligible. Full policy: TL ledger ca604c98, PR-COMPLETION.md abe10267, PERFORMANCE-QUALIFICATION.md 71d7c9f8.

## Exclusive DR XV ownership — user directive
[DR XV Dev](https://github.com/tommiehansen/VIctory-xmem/blob/tracking/phases-8-10/DR-XV-SEMANTIC-MEMORY.md) exclusively owns semantic event-driven memory replacement, CI and one upstream PR on `dev/dr15-semantic-*`. TL/BTD/PRC: read-only coordination/pinned handoffs; no edits, CI, promotion or competing HeapFeed/registry. Existing DR XIV allocations/scoped candidates continue; no premature supersession. #313 remains separate.

## Exclusive #313 ownership — user directive
#313 Dev owns #313 exclusively (100% allocation, no other PRs): production, CI, qualification and delivery. TL/BTD/PRC must not edit #313 or its branches, launch its CI, or promote it; read-only coordination/handoff only. Dev uses isolated dev/313-* branches, reuses pinned PRC evidence, and keeps independent checkpoints. No shared branch/ledger edits or upstream merge/force push.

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
- TL 190f501c. Frame 35%: f296b7c/980477a passed. ONE normal-path combined/isolation producer→consumer replay, actual simultaneous activation, exact outputs, proof cost and nonoverlapping CPU/GPU critical path. Integrate qualified native pair, qualify 65b63e3 indirect and bceedc1 direct placement.
- HWRT 30%: clean ordered #468/#429/#452/#602/#633/#634 pins 407d82f/06bf6cc/886a3a0/6de824c/2415ec2/d8107c0; qualification CI47683449820 passed 138 tests, 6 ignored. #468 owner notified, live PR still conflicting. Coordinate actual delivery, verify heads/bases/deltas; exclude benchmark workaround. Actual ray/indirect elapsed, no policy tuning/unsupported DXR retries.
- Shader 25%: pair CI47682262027 scoped positive (-11.20% paired WARP, -146..160 ISA, -24 VGPR, -22 static VMEM); deliver separate upstream PR, exclude rejected entry handles. Dynamic texture CI47684130973 FAILED lower.rs:22244 record_places (0,1) vs (0,0); diagnose against f302ccf, no weakened oracle. Wide-page f8c9c86 real directory/fault qualification pending. No rejected BVH reruns.
- Delivery 10%: 19/20 drafts have tables; #574 lacks comparative execution evidence. Fix blockers, promote eligible immediately; no repeated inventory alone. #313 exclusive: 05eb3c8 edge CI47684193536 passed, memory neutral; full CPU47684147128/WARP47684232628 pending; Draft.

## BTD 50/35/15 — next
- 80/15/5 production/initial correctness/handoff. TL 69528eac; BTD fc14c93. 28bfef5 CI47682804075, 65b63e3 CI47683001440 and bceedc1 CI47682002706 passed/handed off. PRC qualifies/promotes; #313/DR XV exclusive.
- ABI 50%: single-record clamp removes group sync/LDS, not full clamp. GPU producer→ExecuteIndirect exact gate passed. Prioritize eliminating entire clamp/normalization dispatch or scratch under exact count/stride/budget/atomic reservation/order/diagnostic contract; actual RT/mesh/pixel indirect consumers and descriptor translation. No rejected multi-clamp retries. Vulkan graphics/RT only with proven interop contract; otherwise park.
- Ownership 35%: 971440f CI47683388550 running; verify and hand off. Direct source removes intermediate allocation/copy/transition, retains two barriers. Connect direct source/readback into genuine multi-stage GPU chains; eliminate redundant CPU waits/copies and narrow barriers only with exact hazards, alias/generation/fence/legacy fallback. No competing registry.
- Shader 15%: wide-page f8c9c86 handed off. Target major dynamic traversal/intersection/VMEM elimination or register pressure relief on concrete hot paths, no speculative pruning. Each mechanism needs concrete production callsite, work removed and falsifiable benefit.

## Outstanding follow-up evidence (not hardware-only promotion blockers)
No physical AMD execution for new candidates, actual title capture/activation, integrated frame acceleration, real FPS or proven spill elimination. Prior parked negatives preserved. Do not equate static ISA/WARP with gameplay. Prioritize absolute nonoverlapping frame critical-path savings (60 FPS = 16.67ms). 
