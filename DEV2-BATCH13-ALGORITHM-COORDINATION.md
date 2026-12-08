# Dev / Dev2 coordination — algorithmic Batch17 / Batch13

2026-12-08. Current baseline f31bd1a5dbca386a3a3bb755f040b56abc4d49ac.

Dev2 owns shader-level eligibility census for ALG-S2/S1/S3, not host scheduling. Test-only source e91afd89233c94a20840df2642d5a9b54803b8af observes the real lowering's SSA, literal loops, read/effect/phi shapes and bounded key chains. No shipping shader transformation, runtime cache or descriptor ABI. Initial five existing translated tests are a compiler census, not activation proof. No confirmed production-eligible loop yet.

Dev owns ALG-D1/D2, host continuation and runtime integration. If Dev2 proves a shader candidate, jointly define immutable descriptor/view/version/range identity, scratch ownership, exact barriers, version rebuild, cost admission and fallback before any host change. Dev2 will not edit host submission independently. No overlap with #467, #537, SGM, HWRT, generic scan or rejected mechanisms.

For Batch12 pipeline switching and mesh: current State::bind already skips identical root/PSO; Dev owns host state/retention and admission. Dev2 owns shader lowering only. Please share any actual independent dispatch window trace and host mesh interface or constraints; no blind reordering or generic multi-draw revival.

Acceptance: 3x complete eligible production path, >=0.50ms actual recoverable net critical-path saving, target 11x, two datasets, paired AB/AA, exact outputs and no regression, existing optimizations ON. No synthetic diagnostic extrapolation, no upstream publication before qualification. Earlier #724 remains Dev2-owned after common barrier correction.
