# DR XIV — consolidated AMD qualification (PRC)

## Mandatory benchmark presentation — user directive (2026-12-06)

Applies to TL, BTD and PRC, all new and existing author PR descriptions, benchmark summaries/reports, handoffs and current register entries. Benchmark results must be human-readable, not dense paragraphs or raw log dumps. Use rendered GitHub Markdown tables for comparative results (or a short structured list for a genuinely single metric); put the primary results first.

| Metric / workload | Baseline | Candidate | Absolute change | Change (%) |
|---|---:|---:|---:|---:|
| Example elapsed time | 10.00 ms | 7.00 ms | -3.00 ms | -30.0% |

Use one metric per row, units, consistent sensible rounding and clearly labeled baseline/candidate. Show relevant regressions, neutral outcomes and correctness/sample counts. Separate operation counts, allocation/encoded bytes, compiler statistics, measured CPU/GPU timings and gameplay FPS. For paired statistics distinguish paired median changes from differences/ratios of pooled medians; label the estimator and do not imply they are identical. Use separate tables if workloads or statistical bases differ. Never sum overlapping timings or extrapolate proxy FPS. Do not invent missing measurements: mark Pending/Not measured or justified Benchmark: N/A.

Below the results, use short labeled paragraphs for workload/environment, correctness, limitations and linked CI/artifacts/pinned revisions. Put exact reproduction commands in fenced code blocks, not long inline code or numeric prose walls. Keep essential context visible; move detailed logs to linked evidence. Use English for public PRs. Verify rendered table syntax before delivery.

**Enforcement:** BTD provides readable tables in handoffs and initial PR bodies. PRC must actually reformat inadequate existing benchmark sections on author-owned open PRs, including Ready PRs, starting with #633 and other reviewer-visible/high-impact PRs. Preserve all supported figures, evidence links and limitations; no equivalent benchmark rerun solely to improve formatting. Record which PRs were corrected; continue the normal work allocations. TL verifies compliance. #313 is exclusively #313 Dev; other roles may only communicate this standard/read-only coordinate on #313. Existing historical ledger entries are preserved; new summaries follow this policy. This is mandatory immediately, not a future suggestion.


Status: physical execution pending — FOLLOW-UP VALIDATION ONLY. Physical AMD/gameplay is not a Draft-to-Ready-for-review prerequisite. Apply the mandatory TL policy in PR-COMPLETION.md; promote qualifying PRs on scoped available evidence, retaining opt-in where appropriate. This package governs physical execution and evidence, not review eligibility. Do not treat WARP or llvmpipe as AMD. Keep captures and logs private, outside clean worktrees.

## Pinned revisions
- Latest combined candidate: `f502d15be919c28ca9e1cc7d0fef32f0f6f30234` (CI 47671246557/47671246581 pending); use older e32b62f1 only for previous qualified software controls. New BTD 8-binding, ownership epoch and BVH chain integrated; no physical admission yet.
- Integrated HWRT + ABI + ownership + Vulkan: `e32b62f1b05e8281fdfc5db4020795d94fc8ffb5` (wait for CI 47669719239 and 47669719179 success).
- Shader four-arm: `7d8f5d16d337c8e9004d6efd4a0a3a25f5287dcb` (CI 47668441961).
- Single clamp consumer: `541e73de5a537de4b036d30cde9ccdf9b832f461` (CI 47668579456).
- Vulkan pack replay: `dca7ce91c944e4db05486bbda28e9e5ad597bd12` (CI 47668280645). New 8-binding followup `9b6b882d73db95238dabc013190e98a7833e8fe7` passed separately, not integrated.
- #313 remains draft; no qualification promotion while latency/pressure unresolved.

## Windows D3D12 physical AMD
Use native AMD DXR 1.1 driver, clean pinned worktrees and DXC. From integrated checkout after CI, invoke the existing script (substitute local absolute paths):
```powershell
$env:VICTORY_GEOMETRY_ON_CARD="1"
$env:VICTORY_GEOMETRY_FENCE_RETIRE="1"
.\tools\benchmark-suite\targeted-hwrt\qualify-amd.ps1 -Revision "e32b62f1b05e8281fdfc5db4020795d94fc8ffb5" -Output "D:\private-evidence\dr14" -ShaderCheckout "D:\worktrees\dr14-shader" -ShaderRevision "7d8f5d16d337c8e9004d6efd4a0a3a25f5287dcb"
$env:PRC_HWRT_SUSTAINED="1"
cargo test --locked --release -p victory-gpu --lib prc_hwrt_remap_indirect_lifecycle -- --ignored --nocapture --test-threads=1 2>&1 | Tee-Object "D:\private-evidence\dr14\sustained.txt"
Remove-Item Env:PRC_HWRT_SUSTAINED
```
Require script exit 0, 32 exact remap indirect rows, 48 exact ray-chain rows per 2/256/1024 instance case, 20 physical thin guest rows, 960 physical CBV and 480 physical visibility exact rows, 48 sustained indirect exact rows. For each case report complete paired totals, absolute deltas, p50/p95 and adapter/driver; preserve negative results. Sustained fixture still serial-fenced and not title three-way proof.

In separate clean single-clamp checkout, unset WARP selectors and set PRC_CLAMP_AMD=1:
```powershell
Remove-Item Env:VICTORY_D3D12_WARP,Env:VICTORY_WARP -ErrorAction SilentlyContinue
$env:PRC_CLAMP_AMD="1"
cargo test --locked --release -p victory-gpu --lib prc_single_clamp_consumer_exact -- --ignored --nocapture --test-threads=1 2>&1 | Tee-Object "D:\private-evidence\dr14\single-clamp.txt"
```
Require 32 exact physical=true rows and exit 0. No automatic publication.

## Linux / Bazzite actual Vulkan and title
Use physical discrete AMD device, pinned integrated checkout after CI, compatible pinned vkd3d interop build; follow docs/DIRECT-VULKAN-TITLE.md. Build diagnostics/direct-vulkan. Baseline capture run: set VICTORY_RT_STAMPS=1, VICTORY_VK_CENSUS=1; keep Vulkan title dispatch disabled. Select hot eligible shader hashes from census and capture via VICTORY_PROBE, VICTORY_PROBE_SHADERS, VICTORY_PROBE_EACH=2, VICTORY_VK_CAPTURE=1. Use a fresh private directory and exact translated DXIL plus pinned converter, not guessed SPIR-V.
```bash
VICTORY_VK_REQUIRE_AMD=1 VICTORY_VK_DEVICE=0 bash tools/qualify-vk-capture-set.sh mapped.spv new-private-dir capture1.vk-capture capture2.vk-capture
```
Select actual AMD device index; review exact equality and install only trusted qualified pack. Candidate diagnostics: VICTORY_VK_HOST_COMPUTE=1, VICTORY_VK_TITLE_PACK=<absolute Windows-readable pack>, VICTORY_RT_STAMPS=1, VICTORY_VK_CENSUS=1, VICTORY_NATIVE_ABI_PROFILE=1, VICTORY_NATIVE_RAW_SRV=1, VICTORY_HW_RT=1, VICTORY_HW_RT_REMAP_SNAPSHOTS=1, VICTORY_GEOMETRY_ON_CARD=1, VICTORY_GEOMETRY_FENCE_RETIRE=1. Keep common title settings and native RT on in all arms. Verify recorded **and completed** DIRECT_VK_EXECUTION_SPAN, reject/fallback/overflow/lost counts, NATIVE_ABI_DISPATCH_CENSUS and actual geometry admission/retirement/transfer and HWRT remap counts within the same frames. Native ABI and Vulkan are alternative dispatch routes; require both on distinct dispatches where applicable, not two labels for the same work. Baseline and isolation arms disable only respective acceleration switches; inspect baseline default HWRT batch/index modes explicitly. No quality, FG or resolution changes.

Separate uninstrumented paired warmed runs: baseline, HWRT only, ABI/Vulkan only, ownership only, combined; mirror order across at least eight blocks with identical title route/scene, driver, native resolution, RT, caches and frame count. Record wall frame p50/p95/p99, 1% lows, GPU critical-path nonoverlapping spans and correctness. Preserve all fallback and negative evidence; never add component FPS or GPU time to CPU wait. Report physical adapter and exact revision. No claim until actual activation, output equivalence and frame-time improvement are proven. Windows tests and Linux title runs answer different gates; one cannot substitute for the other.

## DR XIV combined execution addendum
After latest CI success use latest pinned combined checkout (replace prior Revision argument with f502d15be919c28ca9e1cc7d0fef32f0f6f30234). Repeat sustained command with PRC_HWRT_OVERLAP=1, PRC_HWRT_SUSTAINED=1 and physical AMD; require 48 PRC_HWRT_OVERLAP mode=indirect depth=4 max_pending=4 exact rows. Four independent flight resources, allocators and remap snapshot lifetimes retained to fence. Compare mirrored blocks at same arm against serial PRC_HWRT_SUSTAINED arm_wall_ns; compare arm 2 vs arm 1 to isolate batch invalidation. Arm wall includes oracle, excludes resource initialization; batch timing excludes oracle, includes preparation/record/enqueue/drain. Report actual elapsed, p50/p95, exactness and separate physical ray-chain test. No claim of concurrent GPU execution from queue depth or of title activation from fixture.
- #634: use pinned d7bd1ba4f650b0000509c563627d63f551a2603b and [production planner instructions](https://github.com/tommiehansen/VIctory-xmem/blob/prc/hwrt-stack-634-production-20261205/docs/PRC-SANITIZE-AMD.md). Require actual AMD DXR1.1, VICTORY_GRAPH_PRODUCTION=1, VICTORY_HW_RT_SANITIZE_GRAPH=1, VICTORY_GRAPH_BLOCKS=8; run sanitize_graph_native_exact_paired (diagnostics, ignored, one test thread), verify 576 blocks / 2304 timed exact arms, nonzero timestamps, actual admitted/rejected counters and absolute wall/GPU/record deltas. Preserve #468 dependency.
- #601: pinned 6011185e00a53d29cba91ff02cef9099ae18da23, patched AMD UM real binder only, use existing [physical protocol](https://github.com/tommiehansen/VIctory-xmem/blob/tracking/phases-8-10/validation/amd-production-gates.sh) binder section with VICTORY_RECORD_RESOLVED off/on, exact poisoned readback and lease counters, paired actual CPU prep/bind and wall time. Compile-only is not activation.
- #351/#352: published pins c3c3f663743d0f71e29bad1c478f78ac86a3cb43 and 8dfee4322d34abd25b89ccbdd56e68b80a900dc3; use already pinned combined shader four-arm protocol plus strict physical Wave32 firstlane full/partial EXEC oracle from CI47656902525; preserve independent disabled controls and separate static ISA from physical elapsed. Physical AMD pending is a documented follow-up, not a promotion blocker.
- #313: new c47e3ec1a8dd0795497639cb6faddf11290a9635 candidate CI47671210472 pending; retain Draft while actionable pressure, fairness or completion regressions remain; physical execution is follow-up validation.

## DR XIV stricter combined qualification
Latest combined revision `56c7dcaceb2e40d367acb906e78b8041b7417724` (CI47671960337 / 47671960435 pending at inspection). Separate integrated #634 planner revision `32e16a0c48e0e17065aaa5300ec6d90e1d0d1c41` (CI47672438290 pending). Use these only after their correctness gates. Older f502d15 completed WARP exact qualification; no physical proof.

For matched serial/4-slot physical execution, on clean pinned combined checkout, use the existing sustained command with PRC_HWRT_PAIRED=1 and PRC_HWRT_SUSTAINED=1 (unset PRC_HWRT_OVERLAP and WARP flags). Expect 96 PRC_HWRT_PAIRED mode=indirect exact rows: 48 depth=1 slots=4 max_pending=1 and 48 depth=4 slots=4 max_pending=4; 192 submissions/arm, 188 timed after four warmups. Each depth has the same four resource slots. Pair by block and arm, compute throughput as timed*1e9/arm_wall_ns, absolute paired wall deltas, complete_p50_ns/complete_p95_ns and batch latency. Observed completion after group drain bounds per-submission latency; do not infer physical parallel execution from queue depth. Compare arm 1 vs 0 for index+snapshot, arm 2 vs 1 for incremental batch invalidation at each depth. No sum of overlapping CPU/GPU timings. Separately execute physical ray-chain tests and verify exact actual indirect signature/trace.

#634 integrated candidate: repeat production planner test from existing instructions at `32e16a0c48e0e17065aaa5300ec6d90e1d0d1c41` after new CI gate, VICTORY_GRAPH_PRODUCTION=1, VICTORY_HW_RT_SANITIZE_GRAPH=1, VICTORY_GRAPH_BLOCKS=8; require physical AMD/DXR1.1 and production=true rows, actual saved-dispatch counts and absolute elapsed/GPU time. WARP proxy is not production proof. Keep dependency #468 chain and public PR unchanged.

In actual title combined diagnostics include new VICTORY_VK_DESCRIPTOR_SHARE=1, VICTORY_GEOMETRY_ALLOC_HINT=1 and VICTORY_SHADOW_DIRTY_QUEUE=1 only in applicable candidate arms. Compare against identical code with each switch disabled and unchanged baseline runtime. For dirty queue record real card-side ownership updates, dirty bytes/ranges and retained lifetime; do not count enabled switches as activation. For descriptor share capture actual repeated bound resource/lease use and completed Vulkan timestamps. For BVH capture actual eligible software traversal incidence, payload reads and dynamic elapsed, do not claim HWRT acceleration from software BVH. Verify simultaneous compatible activation in representative title frames; native ABI and Vulkan remain alternative dispatch routes. Existing logs with interval aggregates alone cannot establish same-frame correlation. Use paired uninstrumented runs for FPS and frame critical-path timing, and separate diagnostics for activation. Prior WARP ranking is provisional only; physical title savings remain unranked.
