# HWRT Build — qualified for dependency-aware publication

PR #1 owns publication; do not merge before Foundation #825, Memory #833 and Geometry #834 are integrated. Title: perf(hwrt): batch HWRT build postbuild queries.

## Why
Reduce command recording and GPU resource transitions for independent BLAS compacted-size queries/readbacks.

## What changes
Exact production b60efe70ff4c46a18f3521c6c657dfb3d55fc4ad, parent Geometry 69375653c83b888d99b137bcd400f710b610ae60, tree db9457b1f706005d304c508e2632287ca162ec3d. [Isolated one-file delta](https://github.com/tommiehansen/VIctory-xmem/compare/69375653c83b888d99b137bcd400f710b610ae60...b60efe70ff4c46a18f3521c6c657dfb3d55fc4ad). Adjacent aligned pair fast path, grouped readbacks across independent waves, retain per-wave queries and flush before conflict/group limit/end with UAV synchronization. Original per-wave scratch leases retained; scratch reuse and fusion excluded. Opt-in VICTORY_HW_RT_WAVE_SIZES=1.

## Synthetic Benchmarks
[Hosted CI](https://github.com/tommiehansen/VIctory-xmem/actions/runs/48072542875): 117 ordinary correctness tests, three exact benchmark tests, 33/33 strict timing gates. Physical RX 9060 XT / RADV: 640 exact timed samples, 160 memory probes, 8/8 strict physical timing gates and 4/4 cold-control timing gates; timing parity passed. Independent ray, compacted-size, ticket and list replay oracle exact. Paired recording time −3.94–5.63%, GPU timestamps −0.57–0.72%, total −0.57–1.10%, scratch unchanged. Ryzen 5 7500F, RX 9060 XT 16 GB, 32 GB DDR5-6400, Bazzite/RADV, pinned patched VKD3D-Proton/DXVK/FXC. Test-only child e90ef60939a9802429f8cdb1600263c807b2180d verified against production. No game FPS claim. Raw infrastructure details excluded.

## Why this should be merged
All retained strict correctness and timing gates pass. Narrow opt-in algorithm eliminates redundant readbacks and transitions. Preserve dependency order; if the parent is rebased or changed, validate exact ancestry or re-extract and requalify as applicable. No claim for excluded scratch reuse or fusion.

Status: READY for PR #1 (fourth layer).
