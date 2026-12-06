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
- TL e0e51a49. Frame 35%: f296b7c CI47680295972/47680295929 and 980477a CI47681096312/47681096299 passed. ONE normal-path combined/isolation producer/consumer replay, actual activation, proof cost and nonoverlapping CPU/GPU critical path. Prior upload -0.047/-0.110 ms paired; no component-only churn.
- HWRT 30%: #468 external Draft/conflicting; isolated de8bac6 CI47681955131 failed upstream private builder; d3ded62 CI47682363609 running. Separate workaround from minimal conflict patch, handoff owner after qualification. Prepare #429/#452/#602/#633/#634 in order; actual ray/indirect execution, no policy tuning/unsupported DXR retries.
- Shader 25%: reject sparse and stream+sparse (CI47681323102, WARP/ACO); no equivalent reruns. Entry/pair cbb1756 CI47682262027 running; qualify f302ccf dynamic texture and f8c9c86 wide-page real directory/faults. Readback bceedc1 pending BTD handoff. Integrate only qualified mechanisms.
- Delivery 10%: 13 bodies corrected, no new promotions; fix actionable blockers and promote immediately, finish tables incrementally. #313 exclusive: covering/mutation-only rejected; compact c904920 CI47682096432, slot map 27565f6 CI47682378618 pending; Draft.

## BTD 50/35/15 — next
- 80/15/5 production/initial correctness/handoff. TL d20839ff; BTD 29ff984. Prior four pins passed and handed off. PRC qualifies/promotes; #313/DR XV exclusive.
- ABI 50%: f302ccf CI47681367647 passed dynamic root-uniform texture exact gate; 72e82ea initial pair passed. Hand off now. Prioritize GPU-generated indirect arguments and elimination of descriptor/translation work in RT/mesh/pixel/indirect callsites. Vulkan graphics/RT only with proven queue/state/memory/lifetime contract.
- Ownership 35%: direct placement bb64f79 compile failed; fix 9bf78c5 CI47681547093 and ordering bceedc1 CI47682002706 running. Check final pin, fix and hand off. Removes intermediate allocation/Map/CPU copy, not necessarily transfer/wait. Require actual GPU consumer, alias/remap, mixed landings, fence and synchronous split cost. Prioritize fully GPU-resident chains and eliminating redundant CPU visibility/waits; no competing registry.
- Shader 15%: f8c9c86 CI47681617059/47681616971 passed initial wide-page reuse gates; hand off now. PRC needs real page directory, missing/cross-page faults, final flag-specific ACO and timing. Target major traversal/intersection/VMEM or live-range savings, no speculative stacking. Each mechanism needs concrete production callsite, work removed and falsifiable benefit.

## Outstanding follow-up evidence (not hardware-only promotion blockers)
No physical AMD execution for new candidates, actual title capture/activation, integrated frame acceleration, real FPS or proven spill elimination. Prior parked negatives preserved. Do not equate static ISA/WARP with gameplay. Prioritize absolute nonoverlapping frame critical-path savings (60 FPS = 16.67ms). 
