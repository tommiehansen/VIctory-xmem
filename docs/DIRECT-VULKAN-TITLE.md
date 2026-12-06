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
