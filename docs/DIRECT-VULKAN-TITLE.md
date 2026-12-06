# Direct Vulkan: exact title-dispatch admission (experimental)

The existing borrowed-device bridge is called by State::dispatch_now after the normal D3D12 bind. It retains that binding's in-place UM shadows and uses the same command buffer, ordered barriers and fence-retained leases. It does not create a second device or CPU copy, and unsupported dispatches run D3D12. This is a conservative first production route, not a fully native backend or established acceleration.

Local trusted qualification packs only: set VICTORY_VK_HOST_COMPUTE=1 and VICTORY_VK_TITLE_PACK to an absolute Windows-readable directory. Each shader needs <full BLAKE3 of exact translated DXIL>.spv and .plan. Use pinned XMEM DXIL converter with the exact root-constant ABI and remap raw SRV/UAV storage buffers to set 0, contiguous binding numbers in manifest order. Validate SPIR-V and actual D3D12/Vulkan semantic equality independently before installing a pack; the runtime hashes check identity, not equivalence. No supplied production capture is redistributable or assumed qualified. The .plan is:

```
victory-vk-title-v1
<full DXIL BLAKE3>
<full SPIR-V BLAKE3>
groups 2 1 1
root 00000007 00000000 00000000 00000000
srv 1 4096
uav 2 4096
```

The example is format only, not a qualified shader. Exact group counts, root words (including padding), bound lengths and slots must match. Only ordinary direct compute with guest raw SRVs/UAVs, nonoverlapping exact in-place storage ranges, zero bias, no root CBVs, heap/sampler/RT/texture resources, render targets, ambient/probe or structure builder. The candidate runs after existing binding for correctness, so it does not yet remove D3D12 binding overhead. The same guest-command replay must compare output bytes, aliases/fallback, order, lifetime/reset and real GPU time. Coordinate the first executable pack with PRC Frame Workload Replay; private local title data only.

## Local raw dispatch capture and replay

Build with diagnostics and direct-vulkan. Run the baseline with Direct Vulkan disabled, in a **new private directory**, using `VICTORY_PROBE=<dir>`, `VICTORY_PROBE_SHADERS=<hash prefixes>`, `VICTORY_PROBE_EACH=2`, `VICTORY_VK_CAPTURE=1`. Existing probe time/frame controls apply. The actual bound root buffers and root constants are checked using the same raw admission path as the bridge. Only exact in-place UM mirrors, nonoverlapping spans and up to eight bindings are captured. Existing GPU readback records all pre/post ranges in command order; incomplete or capped captures are rejected by replay. A numbered .vk-capture and matching .dxil identify the exact baseline dispatch. Do not upload captures, which may contain private title data.

Translate the exact DXIL using the pinned converter and explicitly map the reflected raw SRV/UAV bindings to set 0 in manifest order, with the exact push-constant layout. Use `tools/qualify-vk-capture.sh <manifest> <mapped.spv> <new-candidate-dir>` to validate and run three independent Vulkan replays from the captured initial bytes against all baseline output bytes (including unchanged SRVs). The script creates a **candidate** pack only after exact replay; do not install it until independently reviewing shader semantics, allowed invocation bounds, resource ordering and representative/adverse captures. One capture is not universal equivalence or physical title activation. The local replay uses separate exclusive buffers; it does not certify borrowed host interop or full title lifetime. Preserve baseline/candidate configuration and compiler hashes in the external qualification record.

### Multiple independently qualified dispatch variants
A shader can now use up to 16 exact dispatch variants without changing the translated code or widening any individual proof. Keep its original `<dxil hash>.plan` and common `<dxil hash>.spv`. After independent review of additional candidate captures using **identical SPIR-V bytes and binding order**, copy their plan files as `<dxil hash>.<hex id>.plan` and list the unique hex IDs (1–32 hex characters, one per line) in `<dxil hash>.index`. Every plan must match both hashes and use the same ordered roles/slots. The exact group counts, root words and each bound range length select the plan; mismatches fall back to D3D12. Malformed/duplicate variants fail the entire pack. No universal-equivalence inference or automatic admission from capture frequency.

### Discover actual hot dispatches before building packs
With a diagnostics/direct-vulkan build, set `VICTORY_VK_CENSUS=1` during an otherwise unchanged baseline run. `DIRECT_VK_CENSUS` reports interval counts by guest shader hash and reason at existing dispatch-stat sampling. Rank `baseline_raw_eligible` by count and existing GPU timing, select hash prefixes for the existing private probe capture. In a separate candidate run, `eligible_pack_missing`, `raw_rejected`, `variant_mismatch`, `interop_refused`, and `recorded` distinguish why a bound command did or did not enter the borrowed Vulkan path. Sum interval counts, include overflow separately; exclude dropped/unbound and indirect dispatches from claims about this direct-bound population. Counts describe recording, not executed GPU submissions or speedup; use diagnostics only, not for uninstrumented timing.

### Measure selected route on the GPU
Enable both `VICTORY_RT_STAMPS=1` and `VICTORY_VK_CENSUS=1` in the diagnostics runs. Existing dispatch timestamp pairs now enclose the selected dispatch (including Vulkan interop barriers and host-state restore commands), excluding the subsequent probe readback. `DIRECT_VK_EXECUTION_SPAN` gives shader hash, route, completed timestamp-pair count and summed GPU span in milliseconds, not a recording count. Track rejected/overflow and the existing missing-pair counter; drain outstanding samples before comparing. The existing delayed query-ring readback is not a new fence oracle; compare with normal submission/retirement and uninstrumented matched frame captures. These spans can overlap other queues and are not additive frame savings. Do not mix title capture/probe runs with performance runs.

For multiple captures of the same shader, run `bash tools/qualify-vk-capture-set.sh mapped.spv new-private-candidate-dir first.vk-capture second.vk-capture [...]`. Every capture gets three exact replays before the candidate directory is published; incompatible shader bytes or ordered binding roles/slots abort. Distinct exact invocation variants become an index, repeated identical plans are deduplicated. Different capture paths are not proof of distinct inputs or independent semantic coverage: reviewers must select representative and adverse cases, verify the private provenance and record adapter/driver. The script never installs a pack or establishes borrowed-device lifetime safety.

Set `VICTORY_VK_REQUIRE_AMD=1` for physical AMD qualification (requires vendor 0x1002 and a discrete GPU; select the device with existing `VICTORY_VK_DEVICE`). The replay logs record adapter name, vendor, device and driver IDs. Software-only CI validates the pack tooling, not physical AMD execution. Keep the actual private captures and evidence directory local.

Eight-binding raw plans retain the same exact admission rules; Vulkan checks the selected device's per-stage storage, descriptor-set storage and total stage resource limits before pipeline preparation. Unsupported devices refuse before command-buffer interop. This widens capture and compute admission only, not graphics or hardware RT. Actual title packs still need independent physical qualification.
