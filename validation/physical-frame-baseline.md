# Shared physical frame baseline — PRC / BTD / TL

Status: capture protocol prepared; no physical GPU or title run executed by PRC. Use the existing [AMD production gate runner](amd-production-gates.sh) for focused acceptance fixtures; use the existing title launcher, logs, route and supported GPU profilers for gameplay. This is not a new profiler.

## Pinned baseline and comparisons

| Build | Revision | Scope |
|---|---|---|
| Upstream control | 8c4e6633098326b94873f86140974306824b0cce | native upstream path |
| Integrated HWRT candidate | 93b28e1082a77df61d5b2c886696a79d084017f3 | agreed seven-stage foundation plus #429/#452/#602/#633/#634 |
| Scoped opt-in experiment | exact current PR head | matching off/on in the same binary where supported |

Integrated build CI 47586258133 passed targeted CPU/compile checks, not physical execution. Do not equate the upstream-control versus integrated-stack result to an isolated optimization, and do not compare different RT implementations as equivalent without parity checks. For scoped switches on the integrated build, keep other switches fixed; obtain a new isolated integration only for a material new dependency or changed production code. No upstream or LOCKhart07 branch edits.

## Required environment

- RX 9070 XT at native 2560×1440; RX 9060 XT 16 GB at native 1920×1080. Record OS, PCI ID, driver versions, CPU/RAM, clocks/power, Wine/Proton/vkd3d/Mesa revision and patches, binary SHA, all settings and exact source revisions. No software device.
- RT enabled, no frame generation/upscaler/dynamic-resolution reduction, no cap. Keep console, quality, scene, camera, weather, time and save fixed. Confirm actual internal render resolution (output resolution alone is insufficient), and confirm RT and no FG from logs/capture.
- Use ordinary play, not the canned VICTORY_BENCH=rt preset: the documented preset forces FSR Quality to 4K. In the actual launcher/settings disable FSR and FG and any dynamic-resolution feature, set VICTORY_OUTPUT to the target, VICTORY_FRAME_INTERVAL_MS=0, VICTORY_BVH_BUILDER=1, and HWRT for the integrated build. Record the effective configuration, not just supplied switches.

## Acquisition

1. Warm shaders and streaming state; discard first 60 seconds, and exclude loading/menu frames. Stand at one identical dense scene for 90 s; separately run the same downtown route using the existing VICTORY_BENCH_ROUTE=downtown play route if available at the pin, or a recorded manual route with checkpoints. Save identical scene screenshots at each checkpoint.
2. Run alternating ABBA/BAAB, at least four blocks per scene/target, eight when noisy. Restart/reset consistently. Preserve raw per-present times from a supported recorder (e.g. PresentMon on Windows or MangoHud frame-time logging on Linux); record present mode, dropped frames and capture version. Record uninstrumented timing first. Existing session-fps.sh is useful for diagnostic averages, not per-present lows.
3. Separately run diagnostic captures with the existing logging/timestamp facilities and a supported RGP or Vulkan GPU trace when available. Preserve queue overlap, queue idle, compute/mesh/pixel/RT pass spans, shader/pipeline identity and dispatch/group counts, memory traffic/residency/VRAM, PCIe/mapping waits and synchronization. Note unsupported counters as missing; never infer GPU occupancy or per-family costs from shader instruction counts. Record instrumentation overhead by comparing the diagnostic run with normal timing. Use the bounded mesh census in #656 on a diagnostic build if appropriate: translated occurrences, not GPU invocations.
4. Save matched screenshots and visual observations (geometry, textures, lighting/reflections, shadows, streaming, flicker), separately verify raw oracle bytes in focused production fixtures. Stop and investigate mismatch, hang, device removal or missing RT; do not score a faster incorrect frame.
5. Report aggregate time/FPS (total frames divided by time), median/P95/P99 frame time, 1% low (1000 divided by mean slowest 1% frame times; label convention), per-block paired differences, dispersion/wins, and VRAM peak. Report shader-family sums as serialized work, not the critical path. For potential gains use disjoint critical-path costs and measured savings; overlapping passes cannot be added.

## Evidence bundle and focused gates

Keep a directory per run with `manifest.txt` (source/binary/driver/settings, scene, block, arm, renderer, actual render resolution), `frames.csv` (raw timestamps or durations), existing title logs, screenshots, and profiler capture (where available). Do not upload proprietary game assets. Publish a small summary and links to raw evidence in the shared register. BTD should consume the measured top shader/pipeline family counts/costs and overlap evidence; PRC owns validation and public readiness.

For the #653 conversion/upload experiment use the same physical machine and existing runner, not software Vulkan timing:

```bash
PRC_AMD_GATES=vk_texture VICTORY_VK_DEVICE=0 bash validation/amd-production-gates.sh /path/to/VIctory-xmem /path/to/new-empty-output 8
```

Set VICTORY_VK_DEVICE to the actual eligible AMD adapter index; the gate rejects mismatched PCI device IDs and requires exact activation/fallback and readback. The Windows target requires existing patched runtime/runner configuration; build-time glslangValidator or VICTORY_VK_SPIRV is required. This is a separate paired staging-conversion + D3D12 upload/readback test, not gameplay. Other binder, wave, sanitation, detile, FP16 and mapping gates remain unchanged.

## Focused physical execution matrix

Use [the updated runner](amd-production-gates.sh) with an empty output directory and 4 or 8 ABBA/BAAB blocks. The selected fixtures produce a manifest, exact source and fixture revisions, environment and raw logs, paired tables, SHA256 checksums and a single `evidence.zip` on successful completion.

| Gate | Production scope | Actual runtime required |
|---|---|---|
| vk_texture (#653) | CPU off / Vulkan conversion on, same source `ef184eef90667f5d9eb149a4f7bfaa78be490b12`; 128/256 widths, one/four texture batches and ineligible linear CPU fallback | Physical AMD Vulkan and D3D12 adapter on the same device, Windows native or patched Wine/vkd3d; report exact runtime |
| detile (#604) | 2/8/16 MiB, CPU, fresh GPU and warm allocation reuse | Physical AMD D3D12, native Windows or supported patched Wine/vkd3d |
| relax / lane_batch (#574/#630) | exact lane semantics, native-wave and split-wave references; host dispatch timing | Physical AMD D3D12 with actual requested wave support; record runtime/wave widths |
| mesh32 / mesh64 (#656/#660) | separate exact current production heads and test-only timing commits; 7/4 shader cases, repeated GPU draw timestamps | Physical RDNA with mesh shader and SM 6.6 support, D3D12 runtime identified |
| early_depth (#670) | same exact current source; six occlusion levels, two input colours, matching read-only PSO; paired occlusion samples, PS invocations and draw timestamp | Prioritize Linux RADV through Wine/vkd3d-proton; native Windows is separate comparison |
| binder (#601) | actual binder, preparation/binding/record/execute-wait and activation | Native Windows patched AMD UM path; a Linux Wine or WARP pass cannot qualify this gate |

Test-only timing harnesses do not change production lowering. Source and harness pins are recorded separately. Mesh timestamp cost covers 128 repeated draws, including raster/colour output, not isolated mesh shader cycles. Early-depth timestamps include pipeline-statistics/occlusion instrumentation; use a separate profiler capture for uninstrumented GPU cost. These generated shader fixtures do not prove title coverage.

For the Ubuntu RDNA4 tester, use the already agreed source pin and the same Wine prefix/runtime as the game. A Linux-native cargo target alone will not execute Windows D3D12 tests. Configure a Windows Rust target and its Cargo runner before the test (for example `CARGO_BUILD_TARGET=x86_64-pc-windows-gnu` and `CARGO_TARGET_X86_64_PC_WINDOWS_GNU_RUNNER` pointing to the existing patched Wine wrapper, with the appropriate MinGW linker). Ensure winevulkan uses the intended RADV ICD, the Vulkan loader can enumerate the AMD device inside that prefix, and the same physical adapter is selected by DXGI. Use the existing build-time glslangValidator or VICTORY_VK_SPIRV; shader validation fixtures may require VICTORY_DXIL pointing to the Windows-accessible dxil.dll. Do not silently substitute WARP, llvmpipe or a system runtime. Record Vulkan PCI ID/BDF or UUID and DXGI LUID/device information where available; the fixture compares vendor/device model IDs, which cannot disambiguate two identical cards. If multiple identical adapters exist, restrict enumeration to the intended card or mark the match unresolved. Record the runtime and adapter selection manually in the returned evidence if the tools cannot enumerate it.

```bash
PRC_AMD_GATES=vk_texture VICTORY_VK_DEVICE=0 bash validation/amd-production-gates.sh /path/to/VIctory-xmem /path/to/new-empty-output 4
# separately, in a compatible D3D12 runtime:
PRC_AMD_GATES=mesh32,mesh64,early_depth bash validation/amd-production-gates.sh /path/to/VIctory-xmem /path/to/new-empty-output-2 4
```

The #653 existing pin remains executable and the raw log contains first/warm samples. The updated summary retains first samples and warm medians, CPU fallback, preparation including conversion and end-to-end upload/readback. Post-prep residual includes host recording/submission, transfer and readback; it is not isolated conversion or transfer time. The existing pinned fixture does not separately timestamp each of these sub-stages. For isolated physical conversion, transfer and upload cost, collect queue/device profiler timestamps or a subsequent instrumented test-only revision, and do not infer them from residual wall time. Do not delay the existing tester's initial result or request a duplicate run solely for summary formatting.

## Additional targeted physical gates

- `compute_wait` (#672): pinned bc5aed05433801018a9f19e3a5f98a309e46cbd2. Requires actual AMD D3D12 enhanced barriers, identified adapter/runtime, exact 512-word oracle, three arms (original/disabled/enabled), 4/8 mirrored blocks and four duplicate frequencies. Retain access, command recording, fence-complete submission and queue timestamp intervals. The current fixture is a CPU-visible L0 buffer; timestamp covers the complete dependent chain, not isolated barrier latency or device-local title work. A separate device-local/representative title profile is still required for broad/default activation.
- `smem_wave` (#352): pinned bf1152d7d74d342fe37d32df39dbd4c39ca9f429. Physical AMD Wave32 execution of independent direct DXIL lane count, full/partial EXEC guest oracle and both divergent SMEM fallback arms. The hosted WARP backend executes Wave4, cannot force Wave32, and fails the unchanged guest oracle in both arms. Never count that failure as correctness success.

```bash
PRC_AMD_GATES=compute_wait,smem_wave bash validation/amd-production-gates.sh /path/to/VIctory-xmem /path/to/new-empty-output 4
```

No new external test requests are needed. Reuse the coordinated hardware access and preserve already scheduled #653 testing. Capture actual isolated Vulkan conversion and D3D12 upload/readback timing only with new stage instrumentation or profiler; do not infer them from residual time.

## Scheduling fallback assessment

The existing hourly task 6b14b73a69e081918f39fe281a0b0bbb was independently recovered through the supported task lookup. It is enabled; get returning HTTP404 is an action-access failure, not deletion. Do not add a competing schedule. Native GitHub Actions is a possible replacement, not currently activated: schedules run only from the fork's default branch (main). A trusted default-branch scheduler would check out an explicitly pinned orchestration revision, discover current PR head/base and gate routes, and use one concurrency group shared with push/manual discovery. Use contents/actions read permission for discovery and ephemeral read-only public fetch, persist-credentials:false, and no secret-bearing candidate build steps. A separate trusted registration job could verify exact artifacts and write only the tracking branch with minimal scoped contents permission; no candidate-provided scripts execute with this token. Record event=schedule and UTC, run/route key, result, registration commit and subsequent dedup. The current connector cannot workflow_dispatch directly; its supported trigger is the existing unique benchmark-discovery-trigger.txt commit on the dedicated queue branch. Do not change main or enable native scheduling while the existing task is active. No eligible new route in the latest discovery; end-to-end unattended cycle remains unproven.

## Acceptance and coordination

One coordinated request to the existing external AMD testers with this pinned protocol, not independent competing profiling projects. Hardware and per-pass shader timestamps unavailable to hosted CI: mark missing and do not fabricate results. TL validates evidence and prioritizes actual critical-path cost. Keep #650/#652 parked (controlled results neutral/negative) and #655 scoped opt-in ready for review; do not assume physical AMD data from WARP.
