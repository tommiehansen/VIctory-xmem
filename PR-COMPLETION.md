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
