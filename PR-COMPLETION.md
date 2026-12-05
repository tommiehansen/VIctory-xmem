# PR Completion — permanent status

2026-12-05, initial PRC inventory. TL coordinates PRC and BTD. PRC owns the initial 45 upstream PRs except confirmed active BTD work; new PRs require explicit TL handover. Shared optimization ledger is authoritative; append PRC progress and intended work using fresh SHA and conflict-aware synchronization, preserving BTD history. Never force-push or merge upstream. Use dedicated PRC branches/worktrees and verify ownership/head before each write. #618 parked until explicit TL reactivation. #634/#633 changed since the latest BTD checkpoint; hold writes pending ownership synchronization (read-only audit is permitted).

Source: [optimization ledger](https://github.com/tommiehansen/VIctory-xmem/blob/tracking/phases-8-10/PHASES-8-10.md). 45 upstream author PRs, 14 drafts, 31 non-drafts; 0 open author PRs in fork. GitHub mergeability queried individually, 15 nonmergeable at initial inventory (13 after the two reconciliations below). Non-draft is not equivalent to completion. Revision prefixes identify inspected heads; refresh full SHA before mutation. CI/review audit not exhaustive yet.

| PR | State | Mergeable | Owner | Head branch | Revision |
|---|---|---|---|---|---|
| [#634](https://github.com/lobomfz/VIctory-xmem/pull/634) | Draft | No | PRC transferred | `perf/hwrt-sanitize-graph-20261205` | `d4834e0` |
| [#633](https://github.com/lobomfz/VIctory-xmem/pull/633) | Draft | No | PRC transferred | `perf/hwrt-wave-command-graph-20261205` | `9e475bf` |
| [#631](https://github.com/lobomfz/VIctory-xmem/pull/631) | Review | Yes | PRC initial | `docs/distrobox-audio-loading-619` | `42bd39b` |
| [#630](https://github.com/lobomfz/VIctory-xmem/pull/630) | Draft | Yes | PRC initial | `perf/phase12-semantic-lane-batch-20261205` | `28a1a55` |
| [#620](https://github.com/lobomfz/VIctory-xmem/pull/620) | Review | Yes | PRC initial | `fix/configurable-swap-limit-451` | `91e9a8d` |
| [#618](https://github.com/lobomfz/VIctory-xmem/pull/618) | Draft | Yes | PRC parked | `perf/phase12-owned-geometry-generations-20261205` | `2bbf09d` |
| [#617](https://github.com/lobomfz/VIctory-xmem/pull/617) | Draft | Yes | PRC initial | `perf/phase12-semantic-relocation-production-20261205` | `3df6dcc` |
| [#610](https://github.com/lobomfz/VIctory-xmem/pull/610) | Review | Yes | PRC initial | `fix/setup-tool-diagnostics-479` | `9e04126` |
| [#609](https://github.com/lobomfz/VIctory-xmem/pull/609) | Review | Yes | PRC initial | `fix/mingw-pathcch-453` | `d08ca78` |
| [#608](https://github.com/lobomfz/VIctory-xmem/pull/608) | Review | Yes | PRC initial | `perf/phase12-event-dirty-shadows-20261205` | `cfc4b93` |
| [#606](https://github.com/lobomfz/VIctory-xmem/pull/606) | Draft | Yes | PRC initial | `perf/phase12-descriptor-local-reuse-20261205` | `27544fe` |
| [#604](https://github.com/lobomfz/VIctory-xmem/pull/604) | Draft | Yes | PRC initial | `perf/phase8-gpu-detile-upstream-20261205` | `e0f44c1` |
| [#602](https://github.com/lobomfz/VIctory-xmem/pull/602) | Review | No | PRC initial | `perf/phase8-rt-geometry-current-20261205` | `2a002f1` |
| [#601](https://github.com/lobomfz/VIctory-xmem/pull/601) | Draft | No | PRC initial | `perf/phase10-resolved-production-20261205` | `e4fa3e7` |
| [#599](https://github.com/lobomfz/VIctory-xmem/pull/599) | Review | Yes | PRC initial | `perf/phase8-thin-split-20261205` | `4e6dfd6` |
| [#598](https://github.com/lobomfz/VIctory-xmem/pull/598) | Draft | Yes | PRC initial | `perf/phase8-exact-loop-hoist-20261205` | `4dc433f` |
| [#595](https://github.com/lobomfz/VIctory-xmem/pull/595) | Draft | No | PRC initial | `perf/hwrt-quant24-snapshot` | `c726fd6` |
| [#586](https://github.com/lobomfz/VIctory-xmem/pull/586) | Draft | Yes | PRC initial | `test/native-packed-fp16` | `3dadd2a` |
| [#585](https://github.com/lobomfz/VIctory-xmem/pull/585) | Draft | Yes | PRC initial | `test/dominant-heap-refresh` | `7f43982` |
| [#584](https://github.com/lobomfz/VIctory-xmem/pull/584) | Draft | Yes | PRC initial | `test/exact-dxil-folds` | `8103eb8` |
| [#582](https://github.com/lobomfz/VIctory-xmem/pull/582) | Review | Yes | PRC initial | `perf/remap-borrowed-runs` | `07ce1a9` |
| [#581](https://github.com/lobomfz/VIctory-xmem/pull/581) | Review | Yes | PRC initial | `perf/write-watch-reservation-hints` | `3aebe86` |
| [#580](https://github.com/lobomfz/VIctory-xmem/pull/580) | Review | Yes | PRC initial | `perf/guard-placeholder-region-cache` | `e35ac10` |
| [#579](https://github.com/lobomfz/VIctory-xmem/pull/579) | Review | Yes | PRC validated | `perf/idle-dynamic-reclamation` | `19c66a6` |
| [#574](https://github.com/lobomfz/VIctory-xmem/pull/574) | Draft | Yes | PRC initial | `perf/rdna-half-local-wave32` | `c9ff095` |
| [#568](https://github.com/lobomfz/VIctory-xmem/pull/568) | Review | Yes | PRC initial | `tools/benchmark-vulkan-upstream` | `53e7ddc` |
| [#565](https://github.com/lobomfz/VIctory-xmem/pull/565) | Review | Yes | PRC validated | `perf/packed-bc7-bmi2` | `11197f4` |
| [#539](https://github.com/lobomfz/VIctory-xmem/pull/539) | Review | Yes | PRC initial | `codex/benchmark-source-policy` | `05d8bb6` |
| [#469](https://github.com/lobomfz/VIctory-xmem/pull/469) | Review | No | PRC initial | `codex/mesh-output-counts` | `9469e2a` |
| [#452](https://github.com/lobomfz/VIctory-xmem/pull/452) | Review | No | PRC initial | `perf/rt-remap-snapshots` | `4bd7270` |
| [#429](https://github.com/lobomfz/VIctory-xmem/pull/429) | Review | No | PRC initial | `perf/rt-freed-gathered` | `b07015e` |
| [#408](https://github.com/lobomfz/VIctory-xmem/pull/408) | Review | No | PRC initial | `perf/texture-scoped-barriers` | `79ab078` |
| [#404](https://github.com/lobomfz/VIctory-xmem/pull/404) | Review | No | PRC initial | `perf/ir-build-unspill-alloc` | `481ed08` |
| [#402](https://github.com/lobomfz/VIctory-xmem/pull/402) | Review | No | PRC initial | `perf/structure-flat-defs-bdd-scratch` | `e4391d3` |
| [#381](https://github.com/lobomfz/VIctory-xmem/pull/381) | Review | Yes | PRC initial | `codex/watch-clean-bitmap` | `f66910f` |
| [#356](https://github.com/lobomfz/VIctory-xmem/pull/356) | Review | Yes | PRC initial | `perf/adaptive-vram-pressure` | `7be46b2` |
| [#352](https://github.com/lobomfz/VIctory-xmem/pull/352) | Review | No | PRC initial | `perf/shader-wide-smem-uniform-shifts` | `602f4ee` |
| [#351](https://github.com/lobomfz/VIctory-xmem/pull/351) | Review | No | PRC initial | `perf/shader-cluster-shifts-saddr` | `a7cccd1` |
| [#322](https://github.com/lobomfz/VIctory-xmem/pull/322) | Review | Yes | PRC initial | `tools/benchmark-suite` | `d68eb98` |
| [#313](https://github.com/lobomfz/VIctory-xmem/pull/313) | Review | Yes | PRC initial | `perf/phase3-frame-texture-budget` | `8627a99` |
| [#312](https://github.com/lobomfz/VIctory-xmem/pull/312) | Review | Yes | PRC initial | `perf/phase3-scoped-watch` | `d34f1cb` |
| [#308](https://github.com/lobomfz/VIctory-xmem/pull/308) | Review | Yes | PRC initial | `perf/t07-record-refresh-front` | `8904c82` |
| [#303](https://github.com/lobomfz/VIctory-xmem/pull/303) | Review | Yes | PRC initial | `perf/t02-observe-page-access` | `0d36619` |
| [#222](https://github.com/lobomfz/VIctory-xmem/pull/222) | Review | Yes | PRC initial | `perf/radv-dirty-range-sort` | `268c173` |
| [#217](https://github.com/lobomfz/VIctory-xmem/pull/217) | Review | Yes | PRC initial | `perf/radv-shown-cursor` | `52b3ad4` |

## Draft gates / next actions

- #634: c42a6af audit CI [47571704849](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47571704849) 96 exact WARP arms. Independent recomputation pooled median baseline/candidate: 65 elements 154.8/137.15 us, paired -14.60% (8/8); 1024 289.95/304 us +5.95% (0/8); 8192 1192.95/1465.6 us +22.08% (0/8). Latest d4834e0 includes newer adaptive admission/benchmark changes; verify latest CI and ownership, do not duplicate. Foundation #468 through rt-7-reuse, not old aggregate #342.
- #633: old CI 47571316930 passed two focused CPU tests/all-targets; latest 9e475bf adds revised memory probe to production wave benchmark. Verify exact GPU output and peak/net costs; TL ownership sync first. Independent of #634.
- #601: e4fa3e7 actual production binder on patched AMD; 47569351888 ABI/compile only, real static binder exact output/lifetime and net cost pending. Merge conflict. No need to wait for unrelated dynamic CBV work.
- #617: 47563976540 exact 144 synthetic WARP arms; original title shader admission/full equivalence not proven. Preserve attribution and original fallback.
- #606: 47551301725 scoped WARP and optimizer pass; final matched ACO SGPR/VGPR/spill/scratch and activation/net cost missing.
- #574: 47571891666 completed successfully, two focused tests in inspected logs. Real controlled Wave32/Wave64 execution not shown; use pinned shared AMD runner.
- #630: 47569693525 admission pass; actual compatible Wave32 execution vs native Wave64 required. Shared runner pinned at 986f299.
- #595: 47564079355 masked 16384 normal/diagnostic and signature pass; zero-instance TLAS failure; 4096 rerun in progress; mixed oracle miss unresolved, no net BLAS gain. Preserve dependency stack.
- #584: 47571772491 both jobs pass, 108 paired blocks/432 exact timed arms. Production inverted-select rule 4 Standard paired -2.72/-0.69/+0.30% (5/8,6/8,4/8 wins); Quick -6.22/-3.64/+1.85% (3/4,3/4,1/4) for seeds 2134484001/0/MAX. Standard pooled medians 121.85→118,120.05→119.9,119.85→120.55 us. No robust material gain; retain draft, park further repeated WARP timing unless actual ISA/representative workload changes.
- #585: actual mapped-copy comparison against #308/#368 and repeatable net improvement missing.
- #586: packed FP16 exceptional value/multiply and actual adapter-capability execution.
- #598: small WARP LICM gain; meaningful actual loop/descriptor workload and final ISA.
- #604: exact WARP but large transfer regression; physical net cost/adaptive gate.
- #618: parked; correct Shadow baseline removed benefit; 47569273124 passed; no new work until TL reactivates.

## Non-draft blockers / review

- #565: upstream bcpack.rs is now 145 KB versus 65 KB at base, includes a new native packing/BC7 decoder. Candidate and upstream both modify bcpack.rs; do not mechanically merge. Compare actual upstream path and correctness/performance first; prior independent 5x isolated reconstruction win is against old base.
- #579: reviewer verified backlog throughput improvement, current branch includes bounded lock-window/try-lock changes; upstream conflicts in descriptor/host paths must be reconciled and fresh validation required.
- #429/#452/#602: preserve validated stack; reconcile only against actual replacement HWRT foundation, never flatten blindly. #452 external #591 single run inconclusive, remains opt-in.
- #322/#568: previously validated hosted jobs, physical self-hosted skipped; currently mergeable. Use suite and Nextgen for PRC acceptance.
- Other non-drafts: complete current-head CI and review sweep, prioritize independent merge conflicts and narrow fixes before new extensions.

## Initial completion checkpoint

No promotions or source mutations yet. No physical AMD runner/title assets accessible in this session. No upstream merges, force pushes or changes to BTD ledger. Next: ownership check for concurrently updated heads, complete current-head CI/review sweep, reconcile independent conflicts with scoped diffs and tests.

## Current completion checkpoint (supersedes initial gates where changed)

- #565 final 11197f4 [CI 47574629850](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47574629850): 6/6 PASS, 144/144 Standard blocks faster against current upstream SIMD; Linux full decode -7.09–8.65%, Windows -10.45–10.84%; reconstruction -51.85–56.76% and -51.30–52.23%. ARM64/scalar/activation exact; mergeable=true, draft=false. Published.
- #579 final 19c66a6 [CI 47573674184](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47573674184): PASS; clean 368.75→45.50 us, sparse 434.95→63.75 us, dense 529.75→515.40 us; equal reclaimed references. Waits >400us 228→0 across 32768 per arm. Preserves disabled five-step cadence; separate sixth opt-in stage. mergeable=true, draft=false. Published.
- #634 homogeneous-only 498707a [47574143604](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47574143604) 3456 exact arms, 5–7 tasks all 16 admitted Standard medians faster: wall -8.61–18.73%, GPU timestamps -5.74–38.78%, record -17.62–69.29%; 2–4 tasks regress in some shapes. Revised 4b35018 admits 5–7 only, [47575305134](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47575305134) running. Original PR untouched, draft. #633/#634 ownership transferred to PRC; combined old stack [47573498176](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47573498176) PASS, not physical or latest candidate.
- #633 shared hardware runner b8019e5 now provides paired scratch-only/sizes-only/both vs baseline, [47574992158](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47574992158) syntax/guards PASS; physical DXR1.1 exact and memory/net cost still required. #601/#574/#630 gates preserved.
- #595 4096 original rerun canceled after 36-minute ray oracle stall; diagnostic CI 47575159839 failed E0277 before execution. Corrected COM retention f347a43, [47575597094](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47575597094) running bounded split/unsplit. No production fix or net benefit inferred.
- #584 parked further repeated WARP timings; #618 parked unchanged. #565/#579/#584/#633/#634/#595 descriptions updated. No new draft promotions. 45 open, 14 drafts, 31 non-drafts. 13 remaining conflicts on inspected snapshot. Full CI/review sweep incomplete; physical AMD/title assets unavailable. No upstream merges/force pushes/BTD source edits. Shared ledger is authoritative; use this file as detailed PR register.

## Continuation checkpoint — 2026-12-05

44 open (14 drafts, 30 non-drafts), 7 remaining conflicts on raw current API verification of five updated PRs; six are stacked HWRT dependencies, #402 residual parked. #404 closed superseded by merged #546/#547. No upstream merges, force pushes or BTD-owned source changes. Five further independent conflict resolutions published on original PR branches, exact current main 8c4e663, all raw API mergeable=true/clean:

| PR | Published head | Evidence / limitations |
|---|---|---|
| #351 | 4fcb876 | 47577540731, 47577247764: targeted paired −13.88%/−14.03%, structural output validation only; Linux full/Windows scoped+compile pass |
| #352 | 376aa90 | 47577540731, 47577247764: targeted −2.35% inconclusive/−4.87% improvement; first corpus +4.73%, second −0.71% nonsignificant; semantic gate open |
| #469 | 755d41d | 47577544858: mesh variants, Linux full, Windows focused/release/compile pass |
| #408 | fd5767f | 47577257669: 10 focused passes/one ignored, compile; prior planning regression still blocks performance acceptance |
| #601 | 1f3f689 | 47577257669: WARP exact single/multi, lifetime/lease/cache, ABI/compile pass; actual AMD binder not run, draft; automatic push CI 47578140267 in progress |

Windows full shader test on these scoped candidates retains same descriptor PSO failure as unchanged upstream CI 47577277910. Do not mark the full suite green. The intermediate workflow errors (abbreviated checkout ref, malformed YAML/line folding, stale #595 checkout) were corrected. #402 isolated 8e7bcc4: current paired structurise +1.44%/+0.85%, no significant residual benefit, exact supported digests; #545 merged, keep parked. #634 published 4b35018; 47575305134 both pass, 3456 exact arms; Standard 16 admitted medians wall −7.45–17.92%, WARP GPU timestamps −3.27–35.73%, record −22.73–72.93%, rejected dispatch-only median wall +0.61%, recording 0. Combined 47576475391 both pass. Actual physical planner fixture d7bd1ba on dedicated branch prc/hwrt-stack-634-production-20261205, instructions docs/PRC-SANITIZE-AMD.md; CI 47577930977 compile and WARP refusal PASS. No physical AMD result, no promotion. #595 CI 47575975359 split/unsplit pass; preparation −82.57%/−81.62%, total +0.83%/+1.95%, no net gain, no production fix inferred. #617 needs title full-shader equivalence; #606 needs actual ACO allocation and net costs (BTD investigates DRM shim); other draft gates remain unchanged.

### All-original-open-PR CI metadata sweep
Direct upstream pull_request and fork push run lookup on all 45 original open heads (before the five updates/closure); separate pinned audit revisions are recorded above and in permanent ledger. Current direct lookup returned completed successes for #630 47569693525, #618 47569273124, #617 47563976540, #608 47549854007, #606 47551301725, #602 47538596673, #601 47569351888 (old head), #599 47536772033, #598 47537322843, #595 47538902255, #585 47547263862, #584 47571772491, #574 47571891666, #568 47567745815/47567745761/47567745758/47567740696/47567740702/47567740735, #322 47566680218/47566675558. No direct runs returned for #634/#633/#631/#620/#610/#609/#604/#586/#582/#581/#580/#579/#565/#539/#469/#452/#429/#408/#404/#402/#381/#356/#352/#351/#313/#312/#308/#303/#222/#217 (not proof of absent historical or pinned audit). Retrieved author PR conversation timelines for all 45; reviewed latest external reports and prior responses, no new independently verified gameplay gain. Full line-by-line inline review thread and all historical CI log audit still incomplete. Existing external combined #599/#608 and #429/#452 reports remain attribution-bound; #469/#408 RT-off reports not RT-on evidence. All five conflict-resolved PR bodies and #634/#595/#402 updated with new evidence; #404 closure comment posted. No new draft eligible for promotion. Shared ledger is authoritative.


## Extended completion checkpoint

- #645 `cad753b`: #645 actual GPU readback [CI 47580288927](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47580288927) passed: 96/96 dwords, three A/B/A dispatches, both external heap owners released before submission, reset confirmed. Latest final CI [47580487533](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47580487533) adds retained COM count, guard-cost pairs, and restored-old-order failure control; pending.
- #604 `1f6cdee`: Production now rejects software/non-AMD/unknown adapter before preparation and caches eligibility. Conservative opt-in gate bounds useful payload (>=2 MiB), tiled/linear padding (<=12.5%), combined snapshot/linear memory (<=64 MiB), and dispatch density. Separate test-only WARP path retained; software CPU fallback avoids snapshot lock. [CI 47580505713](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47580505713) pending. Thresholds are uncalibrated; physical full-upload benefit still required.
- #586 `2095bc1`: Native FP16 now requires actual D3D12 Options4 support, keys effective capability in cache after device discovery, and confines half SSA reuse to one lowered block. Added strict WARP comparison for multiply, add, mixed chain, branch join, exceptional values and unsupported-device DXIL fallback. [CI 47580640469](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47580640469) pending. No physical native FP16 or final ISA gain claimed.
- #585 `cc602bf`: Bounded priority policy promotes at most one helper ahead of short queued backlog; no jump on empty or congested queue. Preserves FIFO for other helpers and opt-in switch. [CI 47580764265](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47580764265) pending; no verified incremental gain or #308/#368 combined result yet.
- #598 `18608a3`: LICM now limits hoisted results to 8 conservative integer words per loop and requires the source block to dominate every latch, avoiding conditional speculation. New structural rejection/pressure test; [CI 47580820871](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47580820871) pending. This is a conservative proxy, not measured VGPR/SGPR allocation.
- #646 `be2ed26`: BTD's independent [offline ACO follow-up 47579912756](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47579912756) export passed, compile failed at last inspection. Await BTD's ledger analysis; no final ISA or physical result inferred. PRC owns this publication branch, BTD retains its audit.

All 33 tracks retained in authoritative shared ledger. #595/#584/#618/#402 parked; #601/#634/#633/#617/#606/#574/#630 still require their existing gates. No upstream merges, force pushes or BTD source modifications.


**PRC execution checkpoint — 2026-12-06:** #645 promoted to ready for review, verified draft=false/mergeable=true at 29a9c75f9d57397d43852fec1aecf39c75c71e6a. Actual GPU WARP SRV A/B/A readback CI 47580288927 pass (96 exact words, external owners released, reset); 47580487533 positive readback, repeated COM-count and reset checks pass, original ordering negative control reproduces missing retain (1 vs 2); job failed only because PowerShell propagated expected negative test exit. Workflow-only fix 29a9c75, strict negative-control rerun 47581139313 pending. Isolated guard paired medians 12.707→24.425 ns/call, median incremental 11.688 ns; not full draw cost. #604 physical AMD admission/fallback production changes 9eedd91/d27e7ec/3b669d0; CI 47580505713 pass for shape boundaries, WARP refusal and separate diagnostic exact prepared copy. Actual production fallback paired test ff9dbe5 and workflow 423be214, CI 47581549678 pending; physical mode requires VICTORY_GPU_DETILE=1 and VICTORY_GPU_DETILE_TEST_AMD=1 without forced WARP. No calibrated physical admission/net-upload win yet; retain draft/default off. #586 native capability query, effective cache key and block-local SSA changes 02f28e8/8d5b6e1/3cfe583/d076e84; 47580640469 production check passes, new oracle exposes WARP finite overflow native inf (0x7c00) vs legacy max finite (0x7bff). Corrected native path f1ea9c8 uses half only for normal exact results and original conversion for inexact/exceptional; cache discriminator acba2fb, CI 47581356753 pending; extra arithmetic/control may negate profitability. No semantic relaxation. #585 bounded queue jump c416f5e/cc602bf CI 47580764265 96 exact arms; paired medians dominant +6.245% (2/8 wins), balanced -0.996% (5/8), clean -1.683% (5/8). Exact patch replay onto current upstream 8c4e663 on audit branch 0e3a891, CI 47581078678 PASS; dominant -0.507% (4/8), balanced -3.659% (6/8), clean +0.676% (4/8). No robust net win. Combined #308/#368 replay with adapted #585 counted/go worker admission at 5b9e3c8, CI 47581516790 pending; actual take_all + wide_each mapped copy and tail oracle, not full #308 Batch-path activation. #598 production loop-live budget/latch guard 18608a3 CI 47580820871 pass targeted optimizer and 32 exact WARP dispatches; paired median -2.894% (8/8), block medians 2.7451→2.671725 ms, synthetic only; inherited guard_runs E0603 not cleared. Nested-loop descriptor-like arithmetic fixture 9099948, workflow/DXIL matched export 1d36e5f CI 47581624986 pending. Coordinate ACO on existing BTD infrastructure only. #646 BTD ledger ACO export/build/first SPIR-V pass, device assertion corrected by BTD 7146046, no final allocation/physical claims. PRC explicitly accepts #647 at 28057cc (56/56 exact WARP, Linux both flags and Windows production pass, known baseline descriptor PSO failure); publication branch PRC-only, BTD retains audit. #595/#584/#618/#402 residual remain parked; existing physical/title gates retained. All 33 tracks and ACTIVE BREAKTHROUGH QUEUE preserved; no force pushes, upstream merges or BTD-owned source edits.


**PRC verified completion update:** #645 final CI 47581139313 PASS (96 exact GPU words after owner release, retention/reset, original-order negative control confirmed); repeat isolated guard 19.151→37.823 ns/call, paired increment 18.242 ns. Remains ready for review. #586 corrected acba2fb CI 47581356753 PASS both tests, 36 exact exceptional/mul/add/mixed/join cases; physical native16 and net profit still open. #598 1d36e5f CI 47581624986 both jobs PASS, 32 exact nested WARP dispatches, paired median -1.551% (8/8), block medians 3.612375→3.579175 ms; matched DXIL artifact 15958612951 for BTD's existing ACO audit (no duplicate compiler infra). Baseline/candidate guard_runs E0603 remains. PR descriptions updated. Author inventory 47 open; 19 PRs updated since prior sweep inspected for new discussions, none found after 21:42 UTC. No additional promotion or BTD-owned edits.


**PRC #585 disposition:** combined #308/#368 incremental 5b9e3c8 CI 47581516790 PASS, 96 exact mapped-copy arms. Actual promotions dominant 16, balanced 18, clean 0. Paired elapsed medians dominant +6.874% (1/8), balanced -13.057% (7/8), clean +4.343% (3/8); tail +4.099%/-13.663%/+3.404%. No robust cross-workload net win; park current policy, retain draft/default off, reopen only with measured admission avoiding dominant regressions and full Batch-path activation. #604 actual fallback CI 47581549678 still running at final check. No physical AMD/FPS claims. All 33 tracks preserved.
