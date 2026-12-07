# DR27 selective transfer diagnostic (not a production routing change)

The independent motivation is LARP [#498](https://github.com/larpcity/larp/issues/498) and [#936](https://github.com/larpcity/larp/pull/936); contrary XMEM evidence [#163](https://github.com/lobomfz/VIctory-xmem/pull/163) and [#675](https://github.com/lobomfz/VIctory-xmem/pull/675) precludes blanket routing. No copied source or imported FPS.

XMEM main 8c4e6633 pins Mesa mesa-26.3.1 and VKD3D 71cae091b06571e51446cf2a937f0b04c237c04d. In [device.c](https://github.com/HansKristian-Work/vkd3d-proton/blob/71cae091b06571e51446cf2a937f0b04c237c04d/libs/vkd3d/device.c#L3051), COPY selects pure transfer if exposed and acceptable granularity, otherwise compute (or graphics via fallback/single_queue). Trace records selected families at lines 3232–3240, timestamp bits at 1936–1938. RDNA2+ mesh feature is used as a concurrent-image-transfer proxy; it is not proof of actual engine activity. XMEM pull.rs synchronous readback and texture/ahead.rs asynchronous upload use COPY; do not conflate workloads.

Build on Windows with CMake and an installed Windows SDK:
```sh
cmake -S tools/dr27-transfer-diagnostics -B build-transfer
cmake --build build-transfer --config Release
```
The executable chooses an AMD hardware adapter by default; --warp is a software correctness control only. On the XMEM Linux environment source env.sh and use the same executable with "$WINE_BIN" and pinned installed d3d12core. Record executable/DLL hashes, Mesa/VKD3D refs, GPU, and env. Compare baseline and one explicit RADV transfer setting only after inspecting the pinned Mesa checkout for that setting (grep transfer_queue in src/amd/vulkan and src/util); never infer activation from env alone. For each configuration take a separate VKD3D_DEBUG=trace run to obtain trace.py input, then untraced measurement runs with identical settings and check adapter identity. Do not mix multiple devices in one trace. Capture actual ring activity separately (e.g. GPU profiler); selected dedicated family is not proof of physical SDMA use.

Probe compares DIRECT versus COPY with alternating 16 adjacent pairs at 4 KiB and 4 MiB, exact byte verification, one job, upload + direct consumer dependency and initialized-buffer readback. GPU copy/consumer timestamp deltas; unsupported copy query = null, not zero. Direct queue marker interval includes producer work/scheduling and queue dependency, not exclusive wait; CPU fence wait and whole path reported separately. No production title workloads, texture compression, async batching, graphics overlap, or title FPS inference. report.py verifies complete pairs and reports signed paired differences. Physical AMD validation and actual title telemetry remain necessary before any selective route proposal.
