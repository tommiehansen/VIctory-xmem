# PR #1 — publication queue (2026-12-08)

## P0 — COMPLETE: HWRT Memory #833

**P0 publication complete (2026-12-08):** [#833](https://github.com/lobomfz/VIctory-xmem/pull/833) fast-forwarded, verified head `9bd893a2461ce960b5546598b252a7546391ccba`, mergeable/draft. CPU 4/4, WARP 5/5, physical RX9060XT 1/1 PASS; 96 uploads, 393216 exact bytes, idle charge zero. Historical user evidence in PR, #658 comment 7523315800 posted. Stable refs unchanged; no force/merge. #834/#842 remain draft pending ancestry reconciliation and requalification. [Full evidence](HWRT-P0-MEMORY-HANDOFF.md).

**HWRT exclusion — mandatory:** Dev and Dev #2 must skip all HWRT-related historical PRs entirely, including direct HWRT dependencies and mixed candidates requiring HWRT changes. HWRT Stack independently owns selection, implementation, qualification and handoff of HWRT work. Do not assign HWRT entries to either Dev or count them toward their six-candidate batches. Coordinate publication with PR #1; no duplicate work.

Read [P0](https://github.com/tommiehansen/VIctory-xmem/blob/tracking/phases-8-10/DR-LI-UPSTREAM-CUTOVER-P0.md), [Lead](https://github.com/tommiehansen/VIctory-xmem/blob/tracking/phases-8-10/PHASES-8-10.md) and [PR format](https://github.com/tommiehansen/VIctory-xmem/blob/tracking/phases-8-10/PR-FORMAT.md). Max 16 KiB per active register. Sole PR publication owner; PR #2 stays stopped. Dev and Dev #2 each own 6 historical unmerged PRs at a time; they qualify separately against live new main using NEW synthetic benchmarks and hand off only qualified candidates. Do not duplicate their tests or start old work independently. Verify exact base/head, source scope, new synthetic benchmark evidence, correctness, activation, fallback and no known regressions; refresh base if needed and requalify material changes. Publish one new upstream PR at a time, never reopen old PRs. Verify actual mergeability. Use upstream conventional-commit title and four required headings. No game benchmarks, force pushes or upstream merges.

**Crash audit complete:** #817→#837, #470→#851, #515/#377 covered by #848, #140→#855, #357→#857. Issue comments verified; no duplicate publication.

Active publication queue: #719/#724 common correctness published #866; #747 published #864; #768 published #858; #454f72e/526d816 published #856; #546 published #849; #603 published #851; #515 covered #848; #140 published #855; #357 published #857; #720 published #838; #817 published #837; HWRT Foundation #825 published; HWRT Memory #833, Geometry #834 and Build #842 published as dependency-blocked drafts; P0 restored in #833; downstream promotion requires requalification; #767 published #830; #547 published #831; #787 conditional, reporter confirms mission-state difference but candidate unverified; #729/#774/#805/#582/#217/#786/#779/#791 merged (#810); #806 published.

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

## User-authorized #787 — still conditional
[Source a594816e](https://github.com/tommiehansen/VIctory-xmem/commit/a594816e4150fd88e7244d9cbf131dca17b4a81d), synthetic CI47986152237 PASS 37/37, normal/diagnostics. Reporter now confirms on exact unmodified main f31bd1a5: [opening mission timeout](https://github.com/lobomfz/VIctory-xmem/issues/787#issuecomment-7514619276) vs [free-roam complete](https://github.com/lobomfz/VIctory-xmem/issues/787#issuecomment-7516057456), same corner ground load 1s, 22min complete. Supports game-state diagnosis, **not** candidate readiness heuristic: no actual action flags or candidate run. Reporter asked to verify exact candidate, issue comment 7523606368. Hold pending independently verified admission; no agent gameplay tests. Preserve detailed source/limitations [immutable checkpoint](https://github.com/tommiehansen/VIctory-xmem/blob/a2b7569a8ef49cff74e583eb0ad6bd87b44de8ab/PR-COMPLETION.md#user-authorized-issue-787--route-readiness-candidate-conditional-review).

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
#515/#377 covered by @delacor #848; setup.sh exact identical blob ca2a99eb to qualified 8a0438f8, 11/11 raw log CI48057966321, issue comments posted. No duplicate PR. #140→#855 open/non-draft/mergeable, exact 27bb9ef5, 14 tests plus actual CLI guard verified in CI48057557324/48064779137; distinct from #808/#827/#836, reconcile overlaps after merge. Comment #140 posted. #357 → [#857](https://github.com/lobomfz/VIctory-xmem/pull/857), open/non-draft/mergeable; exact base f31bd1a5, head 8704f6c71706fba702f49680aa80250c9b292c48, 1 commit / 1 test file. Public CI48094217057 job147575801140 success, verified workflow-only delta and raw log: 1/1 exact WARP test, four real dispatches; cache 91 hits/33 misses (73.39%), 371 restored objects, no cache errors. Earlier combined CI48064586800 59/59 descriptor tests + diagnostics; distinct real-buffer fixture covered by #846. Issue comment 7522196514 posted. No production changes, no private hosted compute.

**Dev Batch 13 — published #856:** [full evidence](DEV-BATCH13-BITCODE-HANDOFF.md), exact 7157578d; optimizer −52.97%, full arithmetic lowering −18.64%, 128 exact process outputs, 48/48 CPU paired wins, 12/12 selected WARP tests; open/non-draft/mergeable. Prior details preserved in Git history.

**#768 published #858:** [handoff](DEV2-768-CORRECTNESS-HANDOFF.md), exact f397f2cf, 1084 exact arms, 72/72 CPU wins. PR #1 independently publishes qualified handoffs.


**Dev #747 — published [#864](https://github.com/lobomfz/VIctory-xmem/pull/864):** [handoff](DEV-BATCH12-747-HANDOFF.md), exact df89ec2e (production a3b1ae3d), 3/3 tests each WARP/RX9060XT, 4 dispatches, 64+64 exact texels and 4 refusals. Original fork commits credited; #665 still uses ordinary binding. No FPS claim.

**#663:** native 5/5 PASS CI48105179383; integrate against external #870, matched disabled timing outstanding.

**#719/#724 baseline barrier legality — published [#866](https://github.com/lobomfz/VIctory-xmem/pull/866):** [qualified correctness handoff](DEV-BATCH12-719-724-HANDOFF.md), exact 0d8af23e (production 6f44383b); one file, WARP and RX9060XT 9/9 exact each, 159744 bytes/backend. Pure correctness; timing not requested, no performance claim. Dev2 may use exact common pin in both #724 arms. Original placement optimizations excluded.

**Latest gates:** #724 restored fallback569e4aa9 physical48136062469 correctness PASS, strict REJECT (fallback/tails); DirectStorage single-scan48135171479 correctness PASS, no qualified wall wins. APU targeted wake48135988063 −74.14% best wall, control REJECT; readback arena48135495601 strict REJECT. #601 physical18 exact, no production integration; #663 external870 integration pending. Earlier rejects retained in history. No new handoff.

**Current main:** 7859d827e022ea9e3fd77565296a44d8dac34ea6, two commits ahead of f31bd1a5; #810 merged (original #791), maintainer confirmed issue comment7527385774. Only install-launcher.sh and tools/test-install-launcher.sh changed. 31 owned PRs open, 185 total, 154 external. Previous audit 32/32 mergeable; no fresh full mergeability audit in this check. New handoffs must verify current base and unchanged source scope. #825 still open/mergeable; downstream draft constraints unchanged.

**Mandatory external ownership gate:** [185 open PRs screened](UPSTREAM-OWNERSHIP-AUDIT-20261208.md) (32 ours,153 external), [inventory 1](UPSTREAM-OPEN-PR-INVENTORY-20261208-P1.md), [inventory 2](UPSTREAM-OPEN-PR-INVENTORY-20261208-P2.md). #760/#645/#778 duplicate external #870/#867/#871; no parallel restoration. Scope holds and disjoint continuation criteria routed to Lead, Dev, Dev2, SGM, HWRT and P0. Before coding/queue/publication recheck exact competing commits. No external closures, no change to published owned PRs.
