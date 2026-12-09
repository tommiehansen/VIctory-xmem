# PR #1 — publication queue (2026-12-08)

## P0 — COMPLETE: HWRT Memory #833

**P0 publication complete (2026-12-08):** [#833](https://github.com/lobomfz/VIctory-xmem/pull/833) fast-forwarded, verified head `9bd893a2461ce960b5546598b252a7546391ccba`, mergeable/draft. CPU 4/4, WARP 5/5, physical RX9060XT 1/1 PASS; 96 uploads, 393216 exact bytes, idle charge zero. #658 comment posted; stable refs unchanged. #834/#842 remain draft pending ancestry reconciliation and requalification. [Full evidence](HWRT-P0-MEMORY-HANDOFF.md).

**HWRT exclusion — mandatory:** Dev and Dev #2 must skip all HWRT-related historical PRs entirely, including direct HWRT dependencies and mixed candidates requiring HWRT changes. HWRT Stack independently owns selection, implementation, qualification and handoff of HWRT work. Do not assign HWRT entries to either Dev or count them toward their six-candidate batches. Coordinate publication with PR #1; no duplicate work.

Read [P0](https://github.com/tommiehansen/VIctory-xmem/blob/tracking/phases-8-10/DR-LI-UPSTREAM-CUTOVER-P0.md), [Lead](https://github.com/tommiehansen/VIctory-xmem/blob/tracking/phases-8-10/PHASES-8-10.md) and [PR format](https://github.com/tommiehansen/VIctory-xmem/blob/tracking/phases-8-10/PR-FORMAT.md). Max 16 KiB per active register. Sole PR publication owner; PR #2 stays stopped. Dev and Dev #2 each own 6 historical unmerged PRs at a time; they qualify separately against live new main using NEW synthetic benchmarks and hand off only qualified candidates. **User directive: PR #1 reviews existing owner evidence and publishes PRs; no new benchmarks, duplicate qualifications or independent CI submissions. Return missing/failed gates to the owning agent.** Verify exact base/head, source scope, new synthetic benchmark evidence, correctness, activation, fallback and no known regressions; refresh base if needed and requalify material changes. Publish one new upstream PR at a time, never reopen old PRs. Verify actual mergeability. Use upstream conventional-commit title and four required headings. No game benchmarks, force pushes or upstream merges.

**Crash audit complete:** #817→#837, #470→#851, #515/#377 covered by #848, #140→#855, #357→#857. Issue comments verified; no duplicate publication.

Active publication queue: #719/#724 common correctness published #866; #747 published #864; #768 published #858; #454f72e/526d816 published #856; #546 published #849; #603 published #851; #515 covered #848; #140 published #855; #357 published #857; #720 published #838; #817 published #837; HWRT Foundation #825 published; HWRT Memory #833, Geometry #834 and Build #842 published as dependency-blocked drafts; P0 restored in #833; downstream promotion requires requalification; #767 published #830; #547 published #831; #787 exact candidate rejected by user test; #729/#774/#805/#582/#217/#786/#779/#791 merged (#810); #806 published.

**Mandatory CI policy — user update:** read current linux-ci AGENT-CI-REQUIREMENTS before submissions/reviews. Use canonical byte-identical cached Mesa/vkd3d runtime, exact verified executable and fixture receipts; no redundant runtime builds for unrelated main changes. Actual driver delta: build once in cacheable Containerfile; report layer and compiler cache hits. Prefer 30–60s paired exact negative screen; split larger qualifications into independently schedulable complete paired shards, target <=5min/job, <=10min normally, >15min only with Lead approval. Preserve full sample domain, A/A, cold-state parity and correctness; no selective discards. One active+one queued per owner; no concurrent GPU timing, private hosted compute, duplicate jobs or private infrastructure disclosures.

**#805 published #815:** qualified CI47991404802; [full evidence](https://github.com/tommiehansen/VIctory-xmem/blob/f213b702c1871611b89bb5c0010504ebd176b25b/PR-COMPLETION.md).

Published #751 → #804, clean/Ready; CI47963556010/47964687686, 4/4 exact; prior cold regression not reproduced. Detailed evidence in Git history.

Published #754 → #803, clean/Ready; CI47962897612, 7/7 exact tests, 8/8 improved medians, 123/128 paired wins.

Published #565 → #802, clean/Ready; CI47962598850, Windows/ARM64 exact, 12/12 improved medians, 94/96 wins.

Published #580 → [#800](https://github.com/lobomfz/VIctory-xmem/pull/800), open, non-draft, mergeable confirmed; exact base `56f83d7`, head `3320de5`, 1 commit / 1 file. CI 47959530036 success and exact logs verified; extra instrumentation only under cfg(test). Published #381 → [#801](https://github.com/lobomfz/VIctory-xmem/pull/801), open, non-draft, mergeable confirmed; exact base `56f83d7`, head `2700917`, 1 commit / 1 file. CI 47959588791 and 47960915250 successful; exact logs and test-only qualification diff verified. Independent source branches; recheck watch.rs if either lands first.

Published #715 → #799, clean/Ready; 24 paired first-fill wins, 96 unaffected samples, sparse exactness; detailed qualification retained in Git history.

Published #703 → #798, clean/Ready; exact qualified blob identity and both CI jobs verified. Detailed qualification retained in Git history.

## Archived handoff evidence

All preceding batch 1–3 handoff details retained in [immutable register](https://github.com/tommiehansen/VIctory-xmem/blob/6da563c7a9096fe8771910d258a89c1250e81313/PR-COMPLETION.md#completed-batch-1-evidence). Publication summaries above remain authoritative; consult archive for exact source, results and any outstanding dispositions. No old work reopened.

## Archived published #806 and #779

Both published; full disposition, source, upstream PR links and measurements preserved in [immutable register](https://github.com/tommiehansen/VIctory-xmem/blob/e54f61504965d380977d834ba1676610ad585a67/PR-COMPLETION.md#issue-806--compatibility-fix-published-user-authorized). Do not reopen.

## Completed user-authorized fixes #791 / #786
Published [#810](https://github.com/lobomfz/VIctory-xmem/pull/810) and [#811](https://github.com/lobomfz/VIctory-xmem/pull/811), open, mergeable/non-draft. CI 47984795286 and 47984860622 successful, original reporters credited. All evidence retained in [immutable checkpoint](https://github.com/tommiehansen/VIctory-xmem/blob/9a0919041142f26d4e44db28ed1475e3e8cc2ab0/PR-COMPLETION.md#user-authorized-independent-issue-fixes--791--786). Do not reopen.

## User-authorized #787 — REJECTED

[Independent exact a594816e user test](https://github.com/lobomfz/VIctory-xmem/issues/787#issuecomment-7529018080): intro setup stayed blocked after 27s of manual boat control; Jason House free-roam also never started despite manual movement. Both logs show script-thread election but no readiness transition/setup. Reject current heuristic despite 37/37 synthetic PASS; no publication or unchanged retry. PR #1: investigate missing evaluation/inputs on current main, reproduce synthetically before requesting further user tests. Preserve candidate and [prior evidence](https://github.com/tommiehansen/VIctory-xmem/blob/a2b7569a8ef49cff74e583eb0ad6bd87b44de8ab/PR-COMPLETION.md).

## Completed Dev #217 / #582
[#812](https://github.com/lobomfz/VIctory-xmem/pull/812) and [#813](https://github.com/lobomfz/VIctory-xmem/pull/813), mergeable/non-draft. 8/8 gates each; full evidence in [immutable checkpoint](https://github.com/tommiehansen/VIctory-xmem/blob/1e89a217381921eb7f34368d07417da40c6c8ce7/PR-COMPLETION.md). Do not reopen.

## Completed Dev #774 / #729
[#819](https://github.com/lobomfz/VIctory-xmem/pull/819) and [#821](https://github.com/lobomfz/VIctory-xmem/pull/821) published, mergeable/non-draft, final clean CI 48000321997 / 48033590410 success. CPU stencil recording −13.84%; idle twin publication −3.90..−46.92%. Detailed evidence in [immutable checkpoint](https://github.com/tommiehansen/VIctory-xmem/blob/9a0919041142f26d4e44db28ed1475e3e8cc2ab0/PR-COMPLETION.md#dev-774--pass-published-as-819). Do not reopen.

## Completed Dev #767
[#830](https://github.com/lobomfz/VIctory-xmem/pull/830) published, mergeable/non-draft. 5/5 timing gates and 11/11 queue tests; exact final CI48041246265. Detailed evidence preserved in [immutable checkpoint](https://github.com/tommiehansen/VIctory-xmem/blob/3a2d99f77c574ad184bf184b4e53438113678417/PR-COMPLETION.md#dev-767--pass-published-as-830). Do not reopen.

## HWRT — all four layers published

**P0 applied.** [Downstream requalification assigned to HWRT](HWRT-P0-DOWNSTREAM-REQUALIFICATION.md); #834/#842 remain on prior parent. Nextgen duplicate BLAS CI48109209359 correctness PASS but performance REJECT; not a post-P0 delivery candidate. Stable refs unchanged.

**Mandatory user rule:** uppercase `HWRT` in every HWRT title; dedicated `## Dependency Tree` after four required headings. All four descriptions updated. Draft release strictly sequential after all preceding merges and isolated diff verification, never all at Foundation merge. [HWRT informed](https://github.com/tommiehansen/VIctory-xmem/blob/tracking/phases-8-10/HWRT-ISSUE-658.md); PR-FORMAT updated. Foundation exact `305dfcb8` on live main `f31bd1a5` published [#825](https://github.com/lobomfz/VIctory-xmem/pull/825), mergeable/non-draft. [Foundation evidence](HWRT-FOUNDATION-HANDOFF.md): hosted 109 exact and 12/12 paired gates; physical 48043208618 RX9060XT/RADV 32 exact graph samples, four memory probes and DXR1.1 pipeline. LOCKhart07 and dyshay credited.

**Stable Memory pre-P0:** [handoff](HWRT-MEMORY-HANDOFF.md), exact e659cab6, 117 exact tests, 22/22 CPU timing gates; stable rollback only.

**Geometry #834 / Build #842:** earlier stable parents qualified (Geometry 10/10 physical, 78/78 hosted; Build 8/8 physical +4/4 cold, 33/33 hosted), remain draft pending P0 parent requalification. [Full immutable evidence](https://github.com/tommiehansen/VIctory-xmem/blob/5ad1e585e14f32d45f7a99fc66968b982d9b43a2/PR-COMPLETION.md).


## Completed recent deliveries
Earlier evidence: [immutable checkpoint](https://github.com/tommiehansen/VIctory-xmem/blob/36d746a48d9108124bcaa1e9f8e11b706f8a49f1/PR-COMPLETION.md).

## Lead priority — issue #847
#546→#849, #603→#851 both mergeable/non-draft; #547→#831. Source/qualification/issue comments in [prior checkpoint](https://github.com/tommiehansen/VIctory-xmem/blob/aac92cd594e0b45dca9341054823c03e93d62365/PR-COMPLETION.md). Preserve independent IR deltas and reverify after merges. Dev owns remaining assigned restoration.

## Crash audit follow-up
#515/#377 covered by #848; #140→#855; #357→#857. All published evidence and reporter comments preserved in [previous checkpoint](https://github.com/tommiehansen/VIctory-xmem/blob/ce81c78654637cc1a36caed2b5a2feb77df461bc/PR-COMPLETION.md). No duplicate restoration.

**Dev Batch 13:** #856 superseded by #897; historical evidence in DEV-BATCH13-BITCODE-HANDOFF.md.

**#858 → #893 → #898 → [#914](https://github.com/lobomfz/VIctory-xmem/pull/914) READY:** exact b8d508a1 on main10e2c16d; 8 qualified production blobs identical to68397458. Windows48184006025 and native48190686776 PASS1084 exact +3 refusals, RayQuery both forms and SQC clamp; 5 fixtures/9 imports verified. CPU48184069676 PASS72/72 pairs, 576 raw rows, -34.25..-49.62%, max absolute median AA3.80%. No additional benchmarks. #898 closed after #914 confirmed clean/non-draft. Historical evidence in Git.


**#747 → #864 → [#937](https://github.com/lobomfz/VIctory-xmem/pull/937) READY:** exact2f256cc6 on fd3fb8f3, five scoped files. Windows48284534199 and native48286987539 PASS each 3/3 tests, 4 dispatches, 64 target+64 sentinel texels and 4 refusals. Normal/diagnostics builds passed. RX9060XT/RADV Mesa26.3.1. Existing PR promoted, clean; no duplicate tests. Old #864 closed.

**#663:** external #870 integration WARP/native 8/8 PASS CI48141481718, disabled timing CI48148428681 REJECT (+5.8265% record/+4.0457% total). No handoff.

**#719/#724 baseline barrier legality — published [#866](https://github.com/lobomfz/VIctory-xmem/pull/866):** [qualified correctness handoff](DEV-BATCH12-719-724-HANDOFF.md), exact 0d8af23e (production 6f44383b); one file, WARP and RX9060XT 9/9 exact each, 159744 bytes/backend. Pure correctness; timing not requested, no performance claim. Dev2 may use exact common pin in both #724 arms. Original placement optimizations excluded.

**Prior rejections:** #467, #663, #724; SGM not yet qualified. See historical checkpoint and owner handoffs.

**Current main:** 10e2c16d (post-5c32461 install/launcher/audio and policy error-string changes, no #898 source/runtime change). #825/#833/#899/#890 integrated; redundant #899/#890 closed. #898 replaced by #914 Ready; #900 replaced by #913 Ready.

**Mandatory external ownership gate:** [audit](UPSTREAM-OWNERSHIP-AUDIT-20261208.md). Live inventory and exact competing commits before coding/queue/publication; no duplicate external work #870/#867/#871/#885/#886. 

[Lead: SGM bounded extraction APPROVED; conditional qualified Draft only, no publication until applicable gates pass](https://github.com/tommiehansen/VIctory-xmem/blob/tracking/phases-8-10/SGM-BOUNDED-CORE-LEAD-DECISION.md).

**P0 #837 → [#890](https://github.com/lobomfz/VIctory-xmem/pull/890) INTEGRATED:** d7aa2518 incorporates exact 256-byte slack, resize and allocation guards; current main patch acbe8ad4 checked against 420e8fb2. Closed redundant conflicting #890 after verification. [Historical qualification](DEV-MAIN12B-837-HANDOFF.md): 2,827,009 boundary cases, 400,000 allocations, 60 native samples/40,529,920 exact words. No new driver qualification claim.


**Dev #866 handoff:** [dependency evidence](DEV-866-MAINCAD-DEPENDENCY-HANDOFF.md); 3353c60c common source; fresh main677 Windows48169873174 9/9 exact, native48174310937 PASS 9/9 exact, 159744 bytes/backend. Production 601bec44 identical patch to 6f44383b; public #866 updated, head unchanged.


**#856 → [#897](https://github.com/lobomfz/VIctory-xmem/pull/897) RESOLVED:** c744095a on 677d43a, exact shader input equivalence to qualified 0e61479a; 48/48 CPU wins, +44.40% throughput, WARP 12/12. PR #1 updated evidence and promoted Ready, verified mergeable; old #856 closed and linked. [Review](DEV-856-MAIN677-HANDOFF.md). PR #1 sole final review; gates remain.


**Latest audit:** main10e2c16d; #913 HWRT Build READY, full48188308196 PASS 805 intervals/121 Windows tests, record -6.62% sizes/-6.70% cold, total -0.48%/-0.87%, scratch unchanged; old #900 closed. APU d5666303 exact PASS but final timing48188792885 failed unstable AA and fallback regressions; returned to Dev, no unchanged retry. S5/S6 physical48188472840/48188517298 PASS 128/256 dispatches, 22784/45568 exact words; performance not requested, no release. S4 physical48189700808 PASS declared checks; all S4/S5/S6 production timing still owner-owned. #914 Ready; no new PR1 benchmarks. #812 previous unverified absolute values removed; #787 no reply.


**#812 current-main qualification PASS:** [Dev handoff](DEV-812-MAIN677-HANDOFF.md), exact c44f6842 on 677d43a; CPU48170195837 96/96 paired wins +50.14..+135.32% throughput, exact hashes; full Mesa compile and physical native correctness48170619773 PASS. Existing #812 clean; PR #1 update existing PR as appropriate, no duplicate or FPS claim.

**#899 integrated; #900 superseded by #913 Ready.** Historical proof in Git. SGM48168530652 and 48171620396 failed.

**P0 #937 COMPLETE — [Ready upstream](https://github.com/lobomfz/VIctory-xmem/pull/937):** [Dev handoff](DEV-937-FD3FB8F-HANDOFF.md) finalized in 00b3c614; live head2f256cc6 verified open/non-draft/mergeable. No outstanding delivery; publication queue empty at review.


**2026-12-09 13:25 CET — PR #1 live intake:** upstream `624b5c2ab7efc57578bc5046c989aff16e3ca344`, 10 commits ahead of 5588a21; main changes include input/controls, gfx format, host and DirectStorage code. All 24 owned open PRs individually verified non-draft/mergeable/clean via raw metadata (five initially unknown, confirmed on recheck). No new qualified publication handoff found. SGM pre-review final HOLD: exact physical 131072 frames but sparse wall +3.6652% paired, sparse host completion +5.7241% paired and dense p95 +3.6279% paired exceed +3% gate; WARP strict verdict inconclusive. Owner must correct; no duplicate CI or publication. Dev #914 static-only CI active, Dev2 S4 affine exact queued, not qualified handoffs. Queue remains empty. No public mutations.
