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
- Filter ledgers/logs inside Code Mode; emit compact summaries, relevant ranges and exact errors only. Fetch full content internally for SHA-guarded appends; read historical evidence on demand.
- Keep active checkpoint <= 8 KiB; retain all branch SHAs, run IDs and negative evidence in permanent history. Checkpoint before context exhaustion; new chats resume from this file + latest own checkpoint/role. Report <= 250 words per cycle unless user requests detail. Continue work during CI, no repetitive unchanged reruns.
- All existing DR XIV scope, ownership, semantic gates and revised review policy and 33 tracks remain in force. TL verifies/coordinates; BTD 100% breakthrough; PRC 100% qualification/delivery. No unauthorized source edits, force pushes, upstream merges or duplicate unqualified PRs. Exact outputs, paired warmed measurements, explicit activation/fallback, same baseline, no additive component FPS. Target RX9070XT 1440p RT / RX9060XT 1080p RT native 60+; no FG/upscaling/quality reduction; no physical title FPS verified.
 
## Source of truth / recent anchors
- [Permanent ledger](https://github.com/tommiehansen/VIctory-xmem/blob/tracking/phases-8-10/PHASES-8-10.md)
- [PR-COMPLETION](https://github.com/tommiehansen/VIctory-xmem/blob/tracking/pr-completion/PR-COMPLETION.md)
- [PERFORMANCE-QUALIFICATION](https://github.com/tommiehansen/VIctory-xmem/blob/tracking/pr-completion/PERFORMANCE-QUALIFICATION.md)
 
## PRC 35/30/25/10 — next
- Frame replay 35%: eager/thin CI47662997157/47663980778 passed WARP; not paired proof. Build ONE normal-path HWRT+ABI+ownership workload, baseline/combined/isolation, GPU timestamps and complete critical path; reuse existing capture interface. AMD package is follow-up.
- HWRT 30%: qualify sustained streaming and actual ray/indirect execution; #468 foundation and #429/#452/#634 dependency/conflict order retained. Prior WARP lifecycle -20.34%, snapshots -14.81%, invalidation-only +9.55% inconclusive; detailed pins in ledger.
- Shader 25%: CI47664209841/47664664536 exact WARP/ACO passed; dynamic CBV ISA -35.44%, visibility -71.14%, zero spills; elapsed mixed. Verify production binding, semantic issues, strict Wave32 where supported. Single clamp CI47664819379 ISA -19.83%, VGPR -75%; CI47668579456 exact WARP consumer passed. No multi-clamp reopening.
- Remaining 10%: other drafts. #313 Dev exclusive: 86ee93e, strict CPU47680236063 pending; old pacing rejected; Draft.
 
## BTD 50/35/15 — next
- 80/15/5 production/initial correctness/handoff. TL d7c4977a; BTD e3ee93a1. All seven new initial CI runs passed; hand off now. PRC qualifies/promotes. #313/DR XV exclusive.
- ABI 50%: 78559a1 CI47679559757/47679559895 and 5cee229 CI47679773777/47679772830 passed; entry handles/pair descriptors. PRC qualifies loops, multi-texture, live ranges/fallback. Extend costly dynamic/indirect/RT/mesh/pixel native ABI; remove whole translation/descriptor operations. Vulkan compute-only absent proven graphics/RT interop contract.
- Ownership 35%: 4d82af3 CI47679271077 passed partial mip tests; PRC qualifies actual producer/consumer, shared tails, alias/fence and guarded/watched replay. BTD prioritize readback elimination and GPU-resident chains; preserve exact subresource/generation/alias/order/fence. No competing HeapFeed/registry.
- Shader 15%: 415f4ed CI47679419404/47679419377 passed sparse-hit sort initial gates, not flag-specific timing/ACO. PRC qualifies masks, ties and elapsed. Move beyond pruning toward fewer traversal/intersection/VMEM operations or genuine VGPR/spill relief. No speculative stacking. Concrete production callsite, work removed and falsifiable benefit per mechanism.

## Latest PRC delta
- TL 51d6ef54; eight promotions, #633 Ready/conflicting, 21 drafts/20 PRC-relevant. #633 benchmark prose still unreadable: reformat first, then other PRs. Corrected card replay passed. Paired 256-frame upload CI47679337481 pending. ABI/sampling 7f097c3 and ownership db814369 Vulkan/production passed, native CI47678707168/47678779516 pending. GPU-owner skip/defer CI47678295735/47678454243 passed; scoped handoff. Isolated BVH CI47679118923 passed 80 exact rows; no robust WARP win (combined +0.72/+7.17% narrow/wide); analyze ACO, reject unprofitable variants. Prioritize actual ray/indirect and integrated critical path, no fixture-only policy tuning. Promote eligible drafts. #313/DR XV exclusive; no source/CI/status changes.

## Outstanding follow-up evidence (not hardware-only promotion blockers)
No physical AMD execution for new candidates, actual title capture/activation, integrated frame acceleration, real FPS or proven spill elimination. Prior parked negatives preserved. Do not equate static ISA/WARP with gameplay. Prioritize absolute nonoverlapping frame critical-path savings (60 FPS = 16.67ms). 
