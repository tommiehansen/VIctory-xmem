# Active checkpoint — DR XIV–XVIII (2026-12-07)
Lead (TL) owns this file; Dev (BTD) develops; PR (PRC) qualifies/delivers; Dev #2 independently develops DR XVI. Old role names remain aliases. Read this and latest owner-ledger deltas before acting. Existing 33 tracks, semantic gates and user restrictions remain in force; newer pins supersede historical ones.

## Mandatory promotion policy
Physical AMD/gameplay is follow-up validation, not a Draft-to-Ready blocker. Promote author-owned PRs with relevant correctness/regression CI, credible scoped benefit, activation/fallback where possible, no actionable correctness issue or demonstrated regression, mergeable or explicit dependency order, documented limits. Latest user directive: no regressions. Inconclusive noise is not proof of no regression. CPU/WARP/software Vulkan/final ACO accepted within scope; SKIP is not evidence. Ready != merge/default-on. Each PR needs benchmark or justified N/A; unavailable hardware/evidence is not N/A. No repeated equivalent CI for missing hardware. Historical draft counts are not current. Verify ownership/head, coordinate and document reasons for remaining drafts. Full policy: ledger ca604c98, PR-COMPLETION.md abe10267, PERFORMANCE-QUALIFICATION.md 71d7c9f8.
Dev 80/15/5 and 50/35/15; PR current work queue 50/40/10, standing 35/30/25/10 policy retained. No upstream merges or force pushes.

## Exclusive owners — user directives
- DR XV Semantic GPU Memory owns event-driven replacement, CI and one upstream PR on dev/dr15-semantic-*. Others read-only; no competing HeapFeed/registry, premature supersession or CI/promotion. See DR-XV-SEMANTIC-MEMORY.md. Last sparse wall regression +16.23%, admission disabled. Existing scoped DR XIV work continues.
- HWRT Stack exclusively owns #691/#429/#452/#602/#595/#633/#634/#713/#714, dependencies and #658. See HWRT-ISSUE-658.md. Latest recorded nine mergeable, eight Ready, #713 Draft; standalone singleton regression unresolved, bounded alternative b1c81f2 separate. #452 515fc8c qualified adaptive remap, integrated CI47726010023 PASS. Reject negative #429/#602/#714 experiments; preserve qualified public heads. Physical #658 current-stack A/B unresolved. Owner promotes eligible drafts, strict no-regression. Others read-only.
- #313 development closed by user, Ready/mergeable da258ab; CPU47684147128/WARP47684232628 PASS. Leave untouched unless Lead assigns concrete conflict/regression/review fix. Prior exclusive restriction revoked.

## Mandatory reporting / context
Comparative PR/report/handoff Markdown tables: metric, baseline, candidate, absolute/% delta, units; single metric may use structured list. Separate bytes/counts, elapsed, compiler stats and FPS; paired vs pooled explicit, show regressions and scope, link CI/pins/limits, fence commands. Full standard ledger c701dda6.
PR-FORMAT.md: exact four headings, current benchmark table, merge rationale, separator/details. Titles Type: Scope - Description, uppercase acronyms. Audit/fix author PR bodies, verify writes, no format-only CI. Preserve attribution.
Filter ledger/log output in Code Mode, routine <=2 KiB; never dump full logs/ledgers/diffs. Fetch full content internally for SHA-guarded appends. Active checkpoint <=8 KiB; keep historical evidence, branch SHAs and CI IDs in permanent history. Checkpoint each material result and before switching tracks. Report <=250 words/cycle unless requested. Work during CI, check running jobs last. No unauthorized source edits or duplicate unqualified PRs. Exact outputs, paired warmed same-baseline comparisons, activation/fallback; no additive or inferred FPS. Target RX9070XT 1440p RT / RX9060XT 1080p RT native 60+, 16.67ms; no FG/upscaling/quality reduction.

## Source of truth
PHASES-8-10.md (this branch), PR-COMPLETION.md / PERFORMANCE-QUALIFICATION.md (tracking/pr-completion), DEV2-CHECKPOINT.md / DEV2-AUDIT-20261207.md (tracking/dev2-dr16). Full DR XVII/XVIII research in permanent ledger. Latest owner entries supersede old status, not explicit user restrictions.

## DR XVIII — routed assignments (8b68abf)
- Dev: census genuinely empty host command lists; preserve barriers, queries, waits, preludes, partitions, fences, retirement, queue ordering and reset. untouched() alone insufficient; avoid #665/#650/#308. Actual WARP submit and paired total latency; park if no gain. PR awaits explicit pin.
- DR XV: #936 copy coalescing, #1309 staging/lock scope; prove existing overlay/scatter gaps, immutable bytes, last writer, bounded ordered publication, full wall time. Exclusive owner.
- HWRT: #995 audit unused release GPU diagnostic atomics; gate only proven dead work, preserve diagnostics/output; exact ISA/DXR and elapsed. Exclusive owner.
- Dev #2 coordination only; no scheduler rewrite (#248), no duplicate #1229/DR XVII or A1–A6. External FPS results not XMEM predictions.

## PR 50/40/10 — next
- Delivered #719–#729 inclusive: Placed Snapshot, Depth Clear, Mutation Payload, A4, Depth Copy, Direct Texture/Readback, Frame Pass, Raster Inline, Card Fill, Card Shadow Span, Twin Inline. Retain qualification/dependency evidence; no repeat without concrete cause. #722 original pin distinct from rejected A4 zero-budget experiment.
- Frame: #608 updated 1ce55c1, #608/#670/#586 Draft; gameplay regression follow-up, #356 tester pressure protocol. #582 alternate grouping oracle CI47720206241 PASS; physical mapping unavailable; qualify remaining actionable gaps, no repeated SKIP. Snapshot connector block and AMD UM park retained.
- ABI/shader: Lazy Table b7a9e1a CI47726723159 handoff (-90.04/-82.52%, mutation/UAV +0.39/+0.64% inconclusive); actual bind/allocator/fallback. Buffer Sweep d70db2d3 CI47724085808 handoff; actual release pass/concurrent consumers. Wave64 Rotation 1ba67406 CI47722680898 handoff; 9 improved/3 neutral ACO pairs, Wave64 execution SKIP. PR may qualify isolated pin; existing #574 Draft/public edits held pending explicit resolution of earlier user ownership restriction. Shadow IA/Root Table outstanding; #565 optional 8ae5ca88; #467 corpus. Native Projection parked.
- DR XVI: A1 e1c2873d CI47727291969 and A2 1e63bf77 CI47727366646/47727410152 supersede old pins; representative admission, actual graphics/elapsed gates. A3/A6 neutral final ISA, require representative benefit. A5 hold mixed regression; 8a4e36e5 CI47727638869 correctness PASS/timing FAIL. Reject A4 bf96eb8 audit only, preserve #722. Dev2 owns independent repairs until handoff.
- Delivery: accept successful new pins; check review/conflicts and external tests, promote promptly under policy. Exclusive owners respected.

## Dev 50/35/15 — next
- DR XVII: P1 root VA offset e985a2c test head 19356936 CI47728077038 pending; exact placed bias/identity, alignment, actual WARP and full binding timing. P2 borrow View 09f904b6 CI47727790942 SUCCESS; 16 pairs/path paired median inline -5.37%, hit -7.06%, cold +0.30% (8/16), mixed -2.83%. Verify logs and determine regression/admission, explicit handoff before PR ownership. Initial cold +2.19% superseded. No new cache/flag; full ledger exclusions apply.
- DR XVIII empty-list task above after/alongside XVII. Continue independent high-impact ABI, whole transfer/wait and shader work, exact lifetimes/ordering. 80/15/5. Lazy Table/Sweep/Frame Pass/Rotation and depth patches handed off; no duplicate edits. Half Broadcast and Private Upload Barriers parked. No HWRT/DR XV/#313/#467 overlap.

## Outstanding evidence
Actual title activation, integrated frame acceleration and physical AMD elapsed unproven for new candidates; scoped #692 evidence and negative history retained. No static ISA/WARP to FPS inference.
