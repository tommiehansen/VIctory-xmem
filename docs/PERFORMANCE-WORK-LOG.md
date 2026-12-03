# Performance implementation log

The tested source baseline is upstream `842767a8e4a51ba3e342355176dd91e7d4d5147b`.
The combined code was checked at local merge `10b92c8` on
`perf/t10-integration`. Each new upstream PR is independently reviewable.
Public heads and full English PR descriptions are linked below.

| Task | Local branch and code | Verification and remaining risk |
|---|---|---|
| T00 | `perf/t00-guest-memory-benchmark`, `fd7872f`, `5f25dec`. [PR #301, dependent guest-memory latency](https://github.com/lobomfz/VIctory-xmem/pull/301) | Cross-target check passed. The benchmark compares directory and root-address paths, separately records GPU and CPU time and checks full output parity before timing. Actual heap placement and all GPU timings are pending. |
| T01 | `perf/t01-uniform-guest-loads`, `5a4450c`. [PR #302, proven uniform scalar memory loads](https://github.com/lobomfz/VIctory-xmem/pull/302) | 281 portable shader tests passed. The proof accepts only constants and data from the shader's own dispatch-invariant user buffer. ISA and occupancy on RADV are pending. |
| T01 | `perf/t01-global-load-clusters`, `c3ad96a`. [PR #305, proven guest-load pairs](https://github.com/lobomfz/VIctory-xmem/pull/305) | 283 portable shader tests passed. The translated safe fixture uses one descriptor handle instead of two. Crossing a page or a gap retains two handles. The implementation starts with adjacent pairs, preserves one fault note per original load and rejects unsupported cache flags and roles. Larger clusters and final ISA remain to be evaluated. |
| T02 | `perf/t02-observe-page-access`, `d4d639f`. [PR #303, observe physical pools](https://github.com/lobomfz/VIctory-xmem/pull/303) | Standard and diagnostics checks and an extracted alias test passed. The four cohorts represent observed access hints. Residency and required readbacks keep their existing policy until captures establish the access patterns. |
| T03 | [Native RayQuery PR #262](https://github.com/lobomfz/VIctory-xmem/pull/262) at `2b2151a` | Scratch and instance lease pools already exist. Result pooling needs a lease that survives every reference to an acceleration-structure address. In the pinned implementation, `BlasRefs` retains only buffer COM references, and a TLAS descriptor exports an address plus buffer. That keeps a whole dedicated resource alive and would allow a naïve shared-buffer suballocation to be reused prematurely. Address ownership, refit and compaction parity, and a hardware replay remain prerequisites. |
| T04 | Budget adaptation and texture compaction pending | The existing migration controller adapts how much to move. Actual live and reserved memory, DXGI budgets and stale texture blocks need a comparable capture on both cards before a congestion policy or compaction layout is chosen. |
| T05 | `perf/t05-descriptor-copy-spans`, `774bf63`. [PR #304, incremental descriptor copy spans](https://github.com/lobomfz/VIctory-xmem/pull/304) | Standard and diagnostics checks and an extracted differential test of 8,192 mutations passed. An inconsistent index falls back to the full fold. The maintenance overhead for high slot churn is pending measurement. |
| T06 | Active-shader FP16 and BVH register census pending | Select candidates after capturing the active native, software and builder shaders. Preserve arithmetic precision and rounding. Separate translator IR changes from RDNA 4 ISA and occupancy measurements. |
| T07 | `perf/t07-record-refresh-front`, `5ced82b`. [PR #308, reuse wide refresh summaries](https://github.com/lobomfz/VIctory-xmem/pull/308) | Windows-target checks and two extracted planner tests passed. Wide submissions with complete summaries avoid per-list rescans and job dispatch. Closing lists uses more CPU time and retains metadata. Alias-aware range invalidation still requires a contract covering physical aliases, partial writes and opaque callbacks. |
| T08 | Live descriptor-copy batch evaluated and withdrawn | The project's vkd3d-proton patch uses the specialized `CopyDescriptorsSimple` path for the packed descriptor layout. The proposed batch takes the generic implementation while shaders may be reading live descriptors. Keep live publication on the existing path until equivalent behavior can be shown and there is a measured need. [Pinned driver source](https://github.com/HansKristian-Work/vkd3d-proton/blob/71cae091b06571e51446cf2a937f0b04c237c04d/libs/vkd3d/device.c) |
| T09 | First-invalid-pointer diagnosis pending | Existing loop probe output groups sampled pages, including late mappings and out-of-range addresses. Use it alongside a traversal trace to identify the first bad node. Page grouping alone cannot distinguish stale structure data from an invalid pointer or a node-extent error. [Existing mapping lookahead PR #240](https://github.com/lobomfz/VIctory-xmem/pull/240) |
| T10 | `perf/t10-integration`, `10b92c8` | All six new PRs and all 13 prior PRs from the plan are represented. 287 portable shader tests passed and two were ignored. The application and GPU crate passed Windows-target all-target checks with and without diagnostics. The combined Mesa patch applied cleanly to the exact 26.3.1 files. Linux driver build and runtime testing are pending. |

During integration, the separate shader proof and the older user-data cache
were connected to the same constant-buffer handle. The combined translator
uses a dedicated cache namespace. Earlier GPU-written texture coverage is
applied strictly after planning the current list. The individual fixes
published to [#219](https://github.com/lobomfz/VIctory-xmem/pull/219),
[#231](https://github.com/lobomfz/VIctory-xmem/pull/231) and
[#232](https://github.com/lobomfz/VIctory-xmem/pull/232) remove duplicate
translator version declarations. The fix to
[#247](https://github.com/lobomfz/VIctory-xmem/pull/247) keeps one fence
wait path and a size-scaled event timeout. Each fix was checked separately.

## Linux hardware validation

Use the configuration and command in [Diagnostics](DIAGNOSTICS.md) for the
guest-read benchmark. For native game timing, use the same saves, route,
patches, driver versions and internal resolution for every A/B run. Log both
GPU timestamp ranges and the host critical path. Disable frame generation
and upscaling for the native comparison. Record RT-enabled 1080p on the
RX 9060 XT 16 GB and RT-enabled 1440p on the RX 9070 XT. Record native
rendered-frame intervals, P95/P99, 1% lows, image parity and any device
losses. Measure an instrumentation-off baseline, then each switch in
isolation before measuring the selected combination.

Test `VICTORY_UNIFORM_GUEST_LOADS=1`, `VICTORY_CLUSTER_GUEST_LOADS=1`,
`VICTORY_HEAP_SPAN_INDEX=1` and `VICTORY_RECORD_REFRESH_FRONT=1`
independently. `VICTORY_POOL_ACCESS=1` is for diagnosis. For any benchmark
report, include the exact branch SHA and which flags were exercised.

No game execution, GPU timing, image comparison or FPS measurement was
available on the development host.

## Phase 2

| Task | Implementation and evidence | Remaining work |
|---|---|---|
| A | Merged LOCKhart07's [#306](https://github.com/lobomfz/VIctory-xmem/pull/306) at `9bba82d`, including [#262](https://github.com/lobomfz/VIctory-xmem/pull/262) at `2b2151a`, into the Phase 1 integration. The independent translator namespace preserves the RayQuery and earlier optimization cache switches. BLAS table entries carry the piece owner. TLAS stays dedicated. Existing send-buffer tests passed against extracted source. | Run pool lifetime, placement parity, device-loss and HW RT arena A/B tests on hardware. |
| B | `9271c96` penalizes recent CPU accesses only among eligible hot promotion candidates. Physical pool instances own the expiring observations. The shadow choice leaves migrations on the original ranking and reports promoted/deferred differences. Portable ranking test and both Windows-target modes passed. | Profile quick returns, alias/remap activity, residency, readback bytes and P99 with captures. |
| C | `4f94db0` shares a lookup for up to eight consecutive same-page loads within 256 bytes. Failed proofs leave byte-identical DXIL in the rejection fixtures. Sparse fixtures use disjoint requested runs. The separate branch passed 283 shader tests. | Measure real corpus coverage and validate DXIL, SPIR-V, ISA and VGPR use. Runtime page checks remain deferred. |
| D | `a54a88e` samples physical and DXGI headroom and adjusts the guest migration cap with bounded steps and a deadband. Existing allocator telemetry already reports resting bytes and largest free spans. Synthetic 12/16/24 GiB traces and Windows-target checks passed. | Correlate pressure traces with AS and texture telemetry before extending compaction or changing default policy. |
| E | Deferred. The imported RayQuery path changes which software traversal shaders run. | Capture the active shaders and establish exact FP16 behavior with the target compiler before narrowing arithmetic. |
| F | `f987adb` implements a [replay comparator](RT-PARITY.md); synthetic input verifies masks, order, acceptance, distance tolerance and mismatch handling. | Export matching GPU traces and implement a bounded first-invalid-transition capture. Existing reports continue unchanged. |
| G | The refresh-plan audit found that production in-place step edits only coalesce two copies. Refresh and upload steps append or splice, changing the length used for fallback. Reset discards the summary. | Scope known writes only after accounting for alias generation and mapping stability. Opaque callbacks retain the existing broad invalidation. |
| H | Combined source includes all 19 earlier PRs. 293 portable shader tests passed, with two ignored. The application and GPU crate passed both Windows-target modes. Mesa 26.3.1 patch rechecked on pinned source files. | Hardware execution, game image parity, real workload shader coverage, and full driver builds are NOT RUN. |

### Linux test matrix

Compare upstream `842767a8`, the standalone RayQuery stack `9bba82db`, and
the Phase 2 integration branch with its experiments unset. On the combined
branch enable the switches one at a time. Use the same save, warm fixed scene
and streaming route on both cards. Alternate at least three baseline and
variant runs and record a 30–60 minute stability run. Confirm the internal
render size and RT in the capture; the output-size option alone does not
establish native resolution.

```sh
# On RX 9060 XT 16 GB
size=1920x1080
# On RX 9070 XT use size=2560x1440
./run.sh play "VICTORY_OUTPUT=$size" CONSOLE=series-x VICTORY_BVH_BUILDER=1 \
  VICTORY_FSR_HOST=0 VICTORY_FSR_4K= VICTORY_FIDELITYFX_FRAMEGEN=0 \
  VICTORY_FRAME_INTERVAL_MS=0 VICTORY_PRESENT_TIMING=1
```

For RayQuery cases add `VICTORY_HW_RT=1` and compare
`VICTORY_HW_RT_ARENA=0` vs `1`. For the new policies compare
`VICTORY_POOL_ACCESS_RANK=shadow` and `1`, then
`VICTORY_CLUSTER_GUEST_LOADS=1` and `VICTORY_POOL_PRESSURE_BUDGET=1`
independently. Enable debug logging for the policy traces in separate
diagnostic runs. Record exact commits and driver versions, rendered FPS,
P95/P99 and 1% lows, migration returns, VRAM and AS pool pressure, and visual
and traversal parity. Keep native and upscaled results separate.

## Phase 3 cross-fork changes

Source base `842767a8`. The combined branch extends the Phase 2 test tree
`f1642314` including the native RayQuery stack at `9bba82db`. Benchmark
figures below are from the authors' workloads and do not predict xmem FPS.

| Upstream review | Behavior in xmem | Source measurement and limitations |
|---|---|---|
| [#310](https://github.com/lobomfz/VIctory-xmem/pull/310) | `VICTORY_BAKE_SOURCES_ONLY=1` prepares named decoration-bake sources and skips the broad queue pass after complete preparation. | [foxhound #525](https://github.com/readmet3xt-lab/foxhound/pull/525) reported 154–322 ms of broad-pass time and 1–4 ms total per bake in a later run. Xmem uses heuristic source discovery. Validate baked textures and skin with matched captures. |
| [#311](https://github.com/lobomfz/VIctory-xmem/pull/311) | Pinned RADV reuses an exact repeated CPU-unmapped, hidden alias in retain-mappings mode. Visible and audited mappings take the existing path. | [MiniVI #328](https://github.com/Androtim/MiniVI/pull/328) reported 12.39 → 15.73 mean FPS for a broader Windows remap change with DLSS. Xmem already skips redundant shown PTE updates and only removes a hidden alias-tree replacement here. |
| [#312](https://github.com/lobomfz/VIctory-xmem/pull/312) | `VICTORY_ASK_AHEAD_SCOPED=1` holds the union of standalone kernel query ranges through journal publication. Whole-submission queries keep their full-range hold. | [MiniVI #324](https://github.com/Androtim/MiniVI/pull/324) reported 13.61 → 16.54 average FPS in one world run and virtually unchanged FPS in a GPU-bound 4K run. The xmem scope is narrower. |
| [#313](https://github.com/lobomfz/VIctory-xmem/pull/313) | `VICTORY_TEXTURE_STREAM_FRAME=1` adapts a shared background CPU budget. Bakes and material priorities use the existing limits. | [Mandy #3291](https://github.com/ProjectLeonida/mandy/pull/3291) cites 39.4 → 47.0 FPS in Darner and reported a much smaller gain plus longer outliers in its own run. Deferred work may contribute to those outliers. Compare texture queue age and P99 as well as mean FPS. |

Targeted local tests exercised missing and refused bake sources, protection
of queried page gaps, streaming-budget bounds, and the exact C alias
predicate. The combined Mesa patch was regenerated from the pinned 26.3.1
source with the earlier RADV changes retained. GPU timing, game image parity,
and a full Linux driver build were unavailable. The combined source passed
293 shader tests with two ignored, and both Windows-target modes.

### Deliberately deferred

- [MiniVI #302](https://github.com/Androtim/MiniVI/pull/302) reports
  5.8 → 6.6 FPS for a Windows texture drain that reloads title memory. The
  existing xmem `VICTORY_POOL_MOVE` already has that strategy. Asynchronous
  GPU copies need a plan to transition source states across active queues,
  order descriptor publication after copies and retire both resources after
  their last readers. No additional copy protocol was introduced.
- Xmem already encodes constant views and placed addresses in records,
  interns normalized placed shapes and frees resource-backed entries by
  generation. [Vesper #25](https://github.com/monte-alt/vesper/pull/25) and
  [ReVIctory #26](https://github.com/ReTerryDavis/ReVIctory/pull/26) target a
  different view table. The reported Vesper gain has no matching xmem
  measurement. Recency alone cannot prove a copied xmem record is dead.
- [foxhound #354](https://github.com/readmet3xt-lab/foxhound/pull/354) fixes a
  dependency check in its `card_steps` planner. Xmem's placed-flight
  planner and hazard accounting differ. Forward-porting the removed wait
  requires evidence of the equivalent false dependency.
- [#274](https://github.com/lobomfz/VIctory-xmem/pull/274) can intentionally
  skip a builder operation whose guest size result is then unavailable.
  Leave it out of the combined fidelity baseline pending evidence of
  complete coverage. #262 and #306 remain in the test stack.

For hardware validation, start with the Phase 2 branch and its existing
test matrix. Compare #310 alone during loading and bakes, then #313 on a
fixed streaming route, then #312 with synchronization logging. Finally use
the rebuilt driver for #311 and run the combined 30–60 minute stability test.
Confirm native 1080p on RX 9060 XT 16 GB and native 1440p on RX 9070 XT,
with RT on and frame generation off.

The #310 review update requires complete discovery of the known bounded
bake layout before bypassing the broad pass and prepares candidates at most
once. The #313 review update samples presents with streaming alone, walks
the slot queue incrementally, and charges scans and preparation to a 1–4 ms
background window. These switches remain independent. Check the bake
fallback before comparing both simultaneously on a streaming route.
