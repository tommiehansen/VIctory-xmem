# Phase 2 review drafts

Hardware benchmarking, DXIL validation on the game corpus, and image parity
were unavailable. Please test both the RX 9060 XT 16 GB at native 1080p and
the RX 9070 XT at native 1440p with RT on and frame generation off.

## Integrate native RayQuery and shared AS storage

**Problem and implementation.** Software traversal and dedicated BLAS
buffers can dominate the RT and allocation paths. Combine the Phase 1
optimizations with LOCKhart07's original [RayQuery change](https://github.com/lobomfz/VIctory-xmem/pull/262)
and [shared allocation, send reuse and tight alignment stack](https://github.com/lobomfz/VIctory-xmem/pull/306)
at `9bba82d`, retaining original history. This is a fork test branch.

**Correctness and validation.** Use a fresh cache namespace and keep the
shared piece owner in address-bearing BLAS tables and recorded lists. Keep
the existing dedicated TLAS and the original software fallback. The full
combined code passed 293 portable shader tests, diagnostics and standard
Windows-target checks, and Mesa 26.3.1 patch application checks. Tight
alignment parity and fence timing still need runtime checks. Compare the
standalone stack first. Use HW RT off for software traversal and
`VICTORY_HW_RT_ARENA=0` for the dedicated BLAS comparison.

## Rank warm pages using expiring CPU observations

**Problem and implementation.** Repeated promotion after CPU accesses
can compete with quiet, GPU-hot pages. Rank already eligible promotions
with a small decaying penalty for recent touches or completed reads.
Do not change strikes, retirement, visibility or required copy operations.
The pure weight test covers decay and repeated observations, and both
Windows-target modes passed. On hardware compare shadow decisions with the
original plan and track quick returns. Unset `VICTORY_POOL_ACCESS_RANK`
to restore original ordering. This depends on [#303](https://github.com/lobomfz/VIctory-xmem/pull/303)
at `06a3104`.

## Coalesce bounded same-page guest-load clusters

**Problem and implementation.** Independent lookups repeat when a cluster
uses the same page. One lookup serves up to eight statically compatible
loads within 256 bytes. Emit only contiguous runs of requested words and
retain individual fault notes. Source inspiration is
[ReVIctory 925ac0a3](https://github.com/ReTerryDavis/ReVIctory/commit/925ac0a3).
This depends on [#305](https://github.com/lobomfz/VIctory-xmem/pull/305)
at `d14c4c3`.

**Correctness and validation.** Prove the page, guard and destination
constraints before emitting. Unsupported cases use the prior path.
Fixtures verify one handle for safe groups and identical DXIL for rejected
groups, and the 283 portable tests and diagnostics check passed. Net GPU
cost depends on real coverage and register pressure. Unset
`VICTORY_CLUSTER_GUEST_LOADS` to disable it.

## Adapt guest VRAM room to measured pressure

**Problem and implementation.** The fixed guest cap can strand memory when
the host has room, and can admit too many pages when external pressure
appears. Use the smaller of physical and process headroom and bound the cap's
movement. Preserve the migration and eviction machinery and use the fixed
cap when a sample is unavailable. The 12/16/24 GiB traces and Windows-target
checks passed. Measure a repeatable streaming route and watch delayed frees,
texture queues and P99 before tuning. Unset
`VICTORY_POOL_PRESSURE_BUDGET` to restore the baseline. This branch builds
on [#306](https://github.com/lobomfz/VIctory-xmem/pull/306) at `9bba82d`
and can be tested independently of residency ranking.

## Compare guest and native RT replay hits

**Problem and implementation.** Device-loss counters do not detect
different accepted candidates or committed hit IDs. Compare matching rays
with exact IDs and candidate order, and with an explicit optional distance
tolerance. Synthetic fixtures checked parity, differences and malformed
inputs. This tool is independent of the runtime and has no gameplay cost.
Exact GPU replay needs an exporter for matched traces. See
[RayQuery's context](https://github.com/lobomfz/VIctory-xmem/pull/262)
and the [capture contract](RT-PARITY.md).
