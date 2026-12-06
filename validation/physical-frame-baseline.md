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

## Acceptance and coordination

One coordinated request to the existing external AMD testers with this pinned protocol, not independent competing profiling projects. Hardware and per-pass shader timestamps unavailable to hosted CI: mark missing and do not fabricate results. TL validates evidence and prioritizes actual critical-path cost. Keep #650/#652 parked (controlled results neutral/negative) and #655 scoped opt-in ready for review; do not assume physical AMD data from WARP.
