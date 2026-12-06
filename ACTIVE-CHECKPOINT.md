# Active checkpoint — DR XIV (2026-12-06)
This is the bounded live resume entrypoint for TL, BTD, PRC and #313 Dev. Permanent ledgers remain authoritative history; do not delete, truncate or replace them. Use this file first, then inspect only relevant ranges/new deltas of the registers. TL maintains this file; other roles keep their own checkpoints. Preserve the #313 ownership directive below. If newer commits exist, reconcile their deltas first.
 
## Mandatory promotion policy — effective 2026-12-06
Supersedes ALL earlier physical-hardware promotion blocks. Physical AMD/gameplay is follow-up validation, not a Draft-to-Ready blocker. Promote when relevant correctness/regression CI passes, scoped benchmarks credibly improve target work, activation/fallback verified where possible, no actionable correctness issue/significant known regression, mergeable OR explicit dependency order, and limitations documented. CPU/WARP/software Vulkan/final ACO accepted within scope; no unmeasured FPS claims. Draft only for actionable issues, insufficient available evidence, regressions or incomplete implementation. No repeated equivalent CI solely for missing hardware. Ready != merge/default-on; opt-in may remain. Every PR needs benchmark or justified N/A; missing hardware/evidence is not N/A.
**PRC reassessed all 29 drafts and promoted #351/#352/#601/#634/#670/#672/#469 (TL verified). Continue resolving actionable issues in the remaining 22 drafts and promptly promote qualifying PRs, including new ones. TL authorizes actual promotion of qualifying author-owned PRs. Verify head/ownership, coordinate other owners, document evidence/limitations, status and concrete reasons for remaining drafts.** No upstream merge/force push. BTD hands off without waiting for physical AMD; preserve 80/15/5 and 50/35/15; PRC 35/30/25/10 retained; ongoing promotion whenever eligible. Full policy: TL ledger ca604c98, PR-COMPLETION.md abe10267, PERFORMANCE-QUALIFICATION.md 71d7c9f8.

## Exclusive #313 ownership — user directive
#313 Dev owns #313 exclusively (100% allocation, no other PRs): production, CI, qualification and delivery. TL/BTD/PRC must not edit #313 or its branches, launch its CI, or promote it; read-only coordination/handoff only. Dev uses isolated dev/313-* branches, reuses pinned PRC evidence, and keeps independent checkpoints. No shared branch/ledger edits or upstream merge/force push.

## Mandatory benchmark presentation
All comparative results in PRs/reports/handoffs: Markdown tables (metric, baseline, candidate, absolute and % change, units); single metric may use a short structured list. Separate counts/bytes, timings, compiler stats and FPS; label paired vs pooled statistics, show regressions and scope. CI/commits/limits below; commands in fenced code blocks. BTD authors readable handoffs/PRs; PRC reformats existing open PRs, #633 first, preserves evidence, no reruns solely for formatting. #313 Dev exclusive. Full standard: ledger c701dda6.

## Context discipline (all roles)
- Fetch ledger/log content inside Code Mode, filter/aggregate there, emit only compact summaries, relevant source ranges and exact errors. Never emit entire register or raw CI logs into chat. Fetch full content internally for SHA-guarded append if needed, without printing it. Read relevant historical evidence on demand; no need to re-ingest unchanged history.
- Keep active checkpoint <= 8 KiB; retain all branch SHAs, run IDs and negative evidence in permanent history. Checkpoint before context exhaustion; new chats resume from this file + latest own checkpoint/role. Report <= 250 words per cycle unless user requests detail. Continue work during CI, no repetitive unchanged reruns.
- All existing DR XIV scope, ownership, semantic gates and revised review policy and 33 tracks remain in force. TL verifies/coordinates; BTD 100% breakthrough; PRC 100% qualification/delivery. No unauthorized source edits, force pushes, upstream merges or duplicate unqualified PRs. Exact outputs, paired warmed measurements, explicit activation/fallback, same baseline, no additive component FPS. Target RX9070XT 1440p RT / RX9060XT 1080p RT native 60+; no FG/upscaling/quality reduction; no physical title FPS verified.
 
## Source of truth / recent anchors
- [Permanent ledger](https://github.com/tommiehansen/VIctory-xmem/blob/tracking/phases-8-10/PHASES-8-10.md)
- [PR-COMPLETION](https://github.com/tommiehansen/VIctory-xmem/blob/tracking/pr-completion/PR-COMPLETION.md)
- [PERFORMANCE-QUALIFICATION](https://github.com/tommiehansen/VIctory-xmem/blob/tracking/pr-completion/PERFORMANCE-QUALIFICATION.md)
- Latest TL promotion policy ca604c98a81bab268133ac52f2a60d6325c11969; prior execution checkpoints retained in ledgers.
 
## PRC 35/30/25/10 — next
- Frame replay 35%: eager/thin CI47662997157/47663980778 passed WARP; not paired proof. Build ONE normal-path HWRT+ABI+ownership workload, baseline/combined/isolation, GPU timestamps and complete critical path; reuse existing capture interface. AMD package is follow-up.
- HWRT 30%: qualify sustained streaming and actual ray/indirect execution; #468 foundation and #429/#452/#634 dependency/conflict order retained. Prior WARP lifecycle -20.34%, snapshots -14.81%, invalidation-only +9.55% inconclusive; detailed pins in ledger.
- Shader 25%: CI47664209841/47664664536 exact WARP/ACO passed; dynamic CBV ISA -35.44%, visibility -71.14%, zero spills; elapsed mixed. Verify production binding, semantic issues, strict Wave32 where supported. Single clamp CI47664819379 ISA -19.83%, VGPR -75%; CI47668579456 exact WARP consumer passed. No multi-clamp reopening.
- Remaining 10%: qualify other drafts; #313 transferred exclusively to #313 Dev.
 
## BTD 50/35/15 — next
- Work-type 80/15/5: production code / initial correctness / handoff. PRC owns extensive qualification/promotion. TL a2ebe99f; BTD 3c7dee7. Every PR benchmark or justified N/A. #313 exclusively #313 Dev.
- ABI/Vulkan 50%: texture queries 68b2582 CI47678235357/47678235367 passed, 36 exact sample markers; limited gather/dimensions scope. Expand costly production texture/RT/mesh/pixel/indirect coverage, eliminate translation/intermediate work, preserve exact semantics/fallback. Vulkan compute-only absent proven graphics/RT interop contract.
- Ownership 35%: f77f25f/0ed0160 wider epoch CI passed. GPU-owned texture refresh skip/defer d62a83b/9713108 CI47678295735/47678454243 pending; avoids CPU refresh/watch/hash/detile, already spared GPU copies not new savings. Extend proven ownership to additional lifecycles, repeated reads and partial subresources; preserve producer ordering, generations, GPU writes, aliases and fences.
- Shader 15%: empty-node 4511a41 CI47678373499/47678373745 passed. Move beyond successive empty variants toward coherent traversal, costly dynamic work and genuine VGPR/spill reductions. No final new-flag ISA or elapsed proof. PRC qualifies pinned handoffs; no waiting solely for physical AMD.

## Latest PRC delta
- TL 1c2a2831; PRC restarted, seven promotions/22 drafts last verified. Actual upload replay c4a310b CI47676901135 failed exact bytes; fixture-order fix 8898cb6 CI47677496389 native pending, 47677496367 Vulkan passed/production pending. 994a936 sparse epochs/shared admissions/empty-child CI47677683837/47677683670 pending. Integrate qualified BTD precompiled tables 754fc53 and mip/gradient c4a8a01; verify exact real consumers and absolute savings. Actual BVH flag ACO CI47677190341 compile pending; #633 resource lease/copy CI47677392336 pending. Prioritize actual ray/indirect work; adaptive parked, rolling alternative only. Resolve near-ready draft blockers, promote eligible PRs. #313 exclusively #313 Dev; PRC excludes it. Preserve HWRT dependencies, physical AMD/gameplay follow-up only.

## Outstanding follow-up evidence (not hardware-only promotion blockers)
No physical AMD execution for new candidates, actual title capture/activation, integrated frame acceleration, real FPS or proven spill elimination. Prior parked negatives preserved. Do not equate static ISA/WARP with gameplay. Prioritize absolute nonoverlapping frame critical-path savings (60 FPS = 16.67ms). 
