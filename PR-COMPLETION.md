# PR #1 — publication queue (2026-12-08)

## P0 — COMPLETE: HWRT Memory #833

**P0 publication complete (2026-12-08):** [#833](https://github.com/lobomfz/VIctory-xmem/pull/833) fast-forwarded, verified head `9bd893a2461ce960b5546598b252a7546391ccba`, mergeable/draft. CPU 4/4, WARP 5/5, physical RX9060XT 1/1 PASS; 96 uploads, 393216 exact bytes, idle charge zero. Historical user evidence in PR, #658 comment 7523315800 posted. Stable refs unchanged; no force/merge. #834/#842 remain draft pending ancestry reconciliation and requalification. [Full evidence](HWRT-P0-MEMORY-HANDOFF.md).

**HWRT exclusion — mandatory:** Dev and Dev #2 must skip all HWRT-related historical PRs entirely, including direct HWRT dependencies and mixed candidates requiring HWRT changes. HWRT Stack independently owns selection, implementation, qualification and handoff of HWRT work. Do not assign HWRT entries to either Dev or count them toward their six-candidate batches. Coordinate publication with PR #1; no duplicate work.

Read [P0](https://github.com/tommiehansen/VIctory-xmem/blob/tracking/phases-8-10/DR-LI-UPSTREAM-CUTOVER-P0.md), [Lead](https://github.com/tommiehansen/VIctory-xmem/blob/tracking/phases-8-10/PHASES-8-10.md) and [PR format](https://github.com/tommiehansen/VIctory-xmem/blob/tracking/phases-8-10/PR-FORMAT.md). Max 16 KiB per active register. Sole PR publication owner; PR #2 stays stopped. Dev and Dev #2 each own 6 historical unmerged PRs at a time; they qualify separately against live new main using NEW synthetic benchmarks and hand off only qualified candidates. Do not duplicate their tests or start old work independently. Verify exact base/head, source scope, new synthetic benchmark evidence, correctness, activation, fallback and no known regressions; refresh base if needed and requalify material changes. Publish one new upstream PR at a time, never reopen old PRs. Verify actual mergeability. Use upstream conventional-commit title and four required headings. No game benchmarks, force pushes or upstream merges.

**Crash audit complete:** #817→#837, #470→#851, #515/#377 covered by #848, #140→#855, #357→#857. Issue comments verified; no duplicate publication.

Active publication queue: #719/#724 common correctness published #866; #747 published #864; #768 published #858; #454f72e/526d816 published #856; #546 published #849; #603 published #851; #515 covered #848; #140 published #855; #357 published #857; #720 published #838; #817 published #837; HWRT Foundation #825 published; HWRT Memory #833, Geometry #834 and Build #842 published as dependency-blocked drafts; P0 restored in #833; downstream promotion requires requalification; #767 published #830; #547 published #831; #787 exact candidate rejected by user test; #729/#774/#805/#582/#217/#786/#779/#791 merged (#810); #806 published.

**Mandatory Bazzite CI cutover — PR #1 acknowledged:** Read current `AGENT-CI-REQUIREMENTS.md` before submissions/reviews. Zero private hosted compute; exact verified dependency cache, pinned inputs, public-safe Windows export, local-only Bazzite jobs, full readback and A/A–A/B parity. No legacy hosted retries, duplicate jobs, private references or secrets upstream. Retain all correctness and timing gates. Previous detailed acknowledgement preserved in Git history.

**#805 published #815:** qualified CI47991404802; [full evidence](https://github.com/tommiehansen/VIctory-xmem/blob/f213b702c1871611b89bb5c0010504ebd176b25b/PR-COMPLETION.md).

Published #751 → [#804](https://github.com/lobomfz/VIctory-xmem/pull/804), open, non-draft, mergeable confirmed; base `56f83d7`, head `a98f470`, 1 commit / 1 file. CI 47963556010 and 47964687686 success; exact delivery blob and test-only confirmation delta verified. Independent cold compute −1.4268%, warm −0.7941%, 64 blocks each; earlier +5.3082% cold result not reproduced, no established regression. Six warm workload medians −2.32..−8.36%; 4/4 exact tests and normal/diagnostics checks. If #803 lands first, reconcile test-only Shader constructor with digest field and reverify compilation. [Frozen evidence](https://github.com/tommiehansen/VIctory-xmem/blob/7ac36808e5415fce098665f2e3c5d0cbe06a19de/DR-L-CONTINUATION-DEV-CHECKPOINT.md#751-final-pass--no-established-regression).

Published #754 → [#803](https://github.com/lobomfz/VIctory-xmem/pull/803), open, non-draft, mergeable confirmed; exact base `56f83d7`, head `09b8244`, 1 commit / 2 files. CI 47962897612 success; normal/diagnostics, 7/7 recorder tests, 8/8 improved medians and 123/128 paired wins independently verified in logs. Actual empty-container quad mask, disk/flush/walk/retry exact; +32-byte digest per Windows Shader. Qualification workflow and additional test-only delta excluded.

Published #565 → [#802](https://github.com/lobomfz/VIctory-xmem/pull/802), open, non-draft, mergeable confirmed; base `56f83d7`, head `3761ef0`, 2 commits / 2 files. Final CI [47962598850](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47962598850) Windows and macOS ARM64 success; workflow-only delta verified and excluded. Windows 55/0/9, ARM64 52/0/8 per mode; activation 0/1/0 and 0/0/0; 12/12 improved medians, 94/96 paired wins, all exact; BC1 −0.085%, A/A 0.373%. Physical CPU qualification and GPLv3 attribution preserved. Opt-in retained.

Published #580 → [#800](https://github.com/lobomfz/VIctory-xmem/pull/800), open, non-draft, mergeable confirmed; exact base `56f83d7`, head `3320de5`, 1 commit / 1 file. CI 47959530036 success and exact logs verified; extra instrumentation only under cfg(test). Published #381 → [#801](https://github.com/lobomfz/VIctory-xmem/pull/801), open, non-draft, mergeable confirmed; exact base `56f83d7`, head `2700917`, 1 commit / 1 file. CI 47959588791 and 47960915250 successful; exact logs and test-only qualification diff verified. Independent source branches; recheck watch.rs if either lands first.

Published #715 → [#799](https://github.com/lobomfz/VIctory-xmem/pull/799), open, non-draft, mergeable confirmed. Fresh main `56f83d7a82ec77c785d439f53d381813538ea9ae`, head `1e3a50f8b81840ec3d1f5ac0c883b7942631563a`, exactly 1 commit / 1 file. Target base and qualified candidate blob identities verified; both CI jobs successful and extended logs inspected (24 paired first-fill wins, 96 unaffected samples, sparse exactness). Publication SHA not itself benchmarked; no material source change. No old PR reopened.

Published #703 → [#798](https://github.com/lobomfz/VIctory-xmem/pull/798), open, non-draft, mergeable confirmed. Fresh main `56f83d7a82ec77c785d439f53d381813538ea9ae`, head `a255f94657a91d5f5320381e5e918b6fa670dfc7`, exactly 1 commit / 1 file. Target base and qualified candidate blob identities verified; both CI jobs successful and extended log inspected. Publication SHA not itself benchmarked; no material source change. No old PR reopened.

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

**Dev Batch 13 — published #856:** [full evidence](DEV-BATCH13-BITCODE-HANDOFF.md), exact 7157578d; optimizer −52.97%, full arithmetic lowering −18.64%, 128 exact process outputs, 48/48 CPU paired wins, 12/12 selected WARP tests; historical result; current #856 conflicts. Prior details preserved in Git history.

**P0 #858 → [#893](https://github.com/lobomfz/VIctory-xmem/pull/893) NEW CONFLICT on cad7816:** exact 90b4e483 on 12b7860f; WARP and RX9060XT 1084/1084 exact each +3 refusals; 72/72 CPU wins, -34.82..-48.38% elapsed. Initially clean/Ready; old #858 closed and cross-linked. Dev2 requalifies. [Handoff](https://github.com/tommiehansen/VIctory-xmem/blob/tracking/dev2-dr16/PR-CURRENT-MAIN-858-HANDOFF.md).


**Dev #747 — published [#864](https://github.com/lobomfz/VIctory-xmem/pull/864):** [handoff](DEV-BATCH12-747-HANDOFF.md), exact df89ec2e (production a3b1ae3d), 3/3 tests each WARP/RX9060XT, 4 dispatches, 64+64 exact texels and 4 refusals. Original fork commits credited; #665 still uses ordinary binding. No FPS claim.

**#663:** external #870 integration WARP/native 8/8 PASS CI48141481718, disabled timing CI48148428681 REJECT (+5.8265% record/+4.0457% total). No handoff.

**#719/#724 baseline barrier legality — published [#866](https://github.com/lobomfz/VIctory-xmem/pull/866):** [qualified correctness handoff](DEV-BATCH12-719-724-HANDOFF.md), exact 0d8af23e (production 6f44383b); one file, WARP and RX9060XT 9/9 exact each, 159744 bytes/backend. Pure correctness; timing not requested, no performance claim. Dev2 may use exact common pin in both #724 arms. Original placement optimizations excluded.

**Latest gates:** #467 scaled/aligned physical REJECT, #663 disabled timing REJECT, #724 guest fallback REJECT. #601 old lookup overlaps new T#. SGM old singleton physical 28/28 PASS, Windows inconclusive and fresh bounded source pending; HWRT old P0 restack Geometry physical PASS, new-main stack requalification required. No qualified handoff.

**Current main:** cad7816; 186 total open, 30 own: 25 mergeable, five conflicts #893/#856/#833/#834/#842. #825 integrated via cherry-pick 6e67617; no replacement. #890 remains clean. [Current audit](PR1-CUTOVER-CHECKPOINT.md). User authorizes qualified replacements; no force/old-history merges.

**Mandatory external ownership gate:** [185 open PRs screened](UPSTREAM-OWNERSHIP-AUDIT-20261208.md) (32 ours,153 external), [inventory 1](UPSTREAM-OPEN-PR-INVENTORY-20261208-P1.md), [inventory 2](UPSTREAM-OPEN-PR-INVENTORY-20261208-P2.md). #760/#645/#778 duplicate external #870/#867/#871; no parallel restoration. Scope holds and disjoint continuation criteria routed to Lead, Dev, Dev2, SGM, HWRT and P0. Before coding/queue/publication recheck exact competing commits. No external closures, no change to published owned PRs.

[Lead: SGM bounded extraction APPROVED; conditional qualified Draft only, no publication until applicable gates pass](https://github.com/tommiehansen/VIctory-xmem/blob/tracking/phases-8-10/SGM-BOUNDED-CORE-LEAD-DECISION.md).

**P0 #837 → [#890](https://github.com/lobomfz/VIctory-xmem/pull/890) — RESOLVED:** [Dev delivery](DEV-MAIN12B-837-HANDOFF.md), exact 420e8fb2 on 12b7860f; full Mesa compile, 2,827,009 boundary cases +400,000 allocations, physical native 60 samples/40,529,920 exact words. User explicitly authorized replacement PRs and closure of old conflicts after qualification. #890 verified open/Ready/mergeable clean, old #837 closed with reference to #890; new PR references #837. No force or history rewrite. Five conflicts remain #893/#833/#834/#842/#856. [Live checkpoint](PR1-CUTOVER-CHECKPOINT.md).


**Dev #866 handoff:** [qualified shared dependency and exact latest-main source](DEV-866-MAINCAD-DEPENDENCY-HANDOFF.md). Previous base12b7860f WARP/native9/9 each PASS; new main cad7816b, identical place.rs and runtime patch blobs; fresh common production3353c60c, fixture9a2b72cf, latest integration qualification pending. Dev2 may prepare both #724 arms with same new production pin; no new-base performance claim or duplicate PR. Preserve current timestamp integrity policy.


**P0 #856 CPU PASS; pre-review:** [latest-main source/evidence](DEV-856-MAIN677-HANDOFF.md). All 48/48 CPU paired wins, Facts +22.6046%, all +44.4023%, 1024 exact paired masks and 128 exact process outputs. New exact delivery6dc09394 on 677d43a, shader compiler inputs identical to tested cad7816b. WARP48165864799 pending; Lead/PR review source-equivalence before publication. No stale-base claim or publication yet.
