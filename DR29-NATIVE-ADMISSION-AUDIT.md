# #721 native admission audit

Source pin 3acb078621bfef43207a4155b47c9b66c948a924, external report chefulano #721 comment7483279068, response7485373119. No production edits or gate relaxation.

The count>8 guard is not the only bound:
- pipeline.rs host_pipeline_for_native_raw rejects mixed partial tables, dynamic proofs not aligned to shift5, and user-data words >64; real D3D12 root signature costs also include table/root descriptor parameters. 18 valid offline translations do not prove runtime admission.
- draw.rs TablePlan::with_native_sources preserves first declaration, binding order and dynamic proofs, max eight distinct selected table groups. Native binding table index references fixed eight-entry array; Few spills to Vec but does not expand that array.
- host.rs prepare_native_raw_requests and prepare_native_raw_keys both cap actual request length at eight. The existing draw comment about chunking is not implementation proof: the actual draw invokes one raw request batch.
- Mixed table specialization needs exact residual-table word proof and preserved full declared extent, dynamic indexed uses and legacy view readiness. Never simply remove whole-group guard. Retain direct-mutable table rejection and all bounds/alias/kind/generation checks.
- Bounded larger batches require transaction/capacity semantics across chunks, not a series of partial publishes that can repeatedly consume lease capacity on fallback. Root budget and slot ordering must be checked before activation. Exact real title shaders are not currently provided as accessible artifacts.

Coordinate with Dev/Dev2 before shared draw/pipeline/host/records changes. Request representative shader IDs/container and actual root/payload metadata through Lead/CI Bazzite, not a new external tester request. Separate count-only and mixed-group improvements; require exact WARP + physical activation and no timing regression. 2.84 ms is coverage, not savings.
