# DR XIV — consolidated AMD qualification (PRC)

Status: physical execution pending. Do not treat WARP or llvmpipe as AMD. Do not run pending revisions as qualified publication candidates. Keep captures and logs private, outside clean worktrees.

## Pinned revisions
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
