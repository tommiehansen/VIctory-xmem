# Dev DR LVIII — continuation (2026-12-07)

Allocation Fused Occlusion45%, Depth Twin30%, PSO15%, Native delivery5%, #709 5%; production80/optimization15/other5. Private physical-first qualification >=70% applicable effort; Windows/WARP mandatory Windows gates. [DR LVII complete immutable checkpoint](https://github.com/tommiehansen/VIctory-xmem/blob/2f76e19297620b36884c5544d90ae458dc99f9d0/DR-L-CONTINUATION-DEV-CHECKPOINT.md), [prior DR L](DR-L-DEV-CHECKPOINT.md), [policy](ACTIVE-CHECKPOINT.md). All earlier pinned evidence and failures preserved there. #774/#779 frozen; no gameplay, no unmeasured FPS claim.

## Fused Occlusion
- Resume ad0e0edb46348812690456b0448e2640ab21b8a4 (branch btd/dr52-fused-stencil-runs-20261207), CI47920307921 16/21 timing; 1048576 stencil states and pixels/queries/vertices exact; peak -94.961259%. Fail count64 stale all-visible +0.367967%/+36600ns GPU, stale all-hidden -0.156430%/+1850ns; count256 stable all-visible -0.048177%/+12450ns, stale all-hidden +0.111718%/+113650ns, stale mixed +0.241312%/+377300ns. No waiver.
- 4eb93107 CI47930378136 11/21 FAIL, all GPU medians negative but total up to+1.277230%. Other rejected pins in DR LVII archive; no equivalent inline fallback retry.
- Independent native Vulkan 17/96 strict gates; subsequent state-command suppression 512->2 exact,1728 benchmark pairs+64 validation pairs,21/96 strict gates. GPU no-twin +~5.6% and all-visible256 +~6.0–6.14% despite CPU recording gains. Rejected; technical/correctness passed. 
- New independent physical candidate merges contiguous disjoint equal-state scissor tiles only with certified full-screen geometry and no observable primitive statistics. Preserves query/predicate boundaries, exact images/depth/stencil/query values and state command count; adds exact draw-count/partition checks. Same32 cases,96 strict gates. Actual run pending; private coordination elsewhere. No generic title merge or D3D12 equivalence; WARP fixture retains exact IA counters, cannot substitute merged draw workload.

## Depth Twin
- Resume e4eadfdab22f734938dda38626d70a518f14a086 CI47930050857 full15/16 independent12/16 FAIL; exact131072+4096. Full no-twin nonsplit+0.584711%; independent D24 flags1 nonsplit+0.829861%, flags2 split+1.131035%, D32 writable split+0.413748%, no-twin nonsplit+0.495613%; peak-19.673507%. Preserve qualified CPU mask ~40% faster in isolation.
- Reject93465d4e CI47932565152 full14/16 independent14/16: full no-twin +3.236543/+2.589904%; independent D24 flags2 twin nonsplit +0.704888%, D32 flags1 no-twin nonsplit +1.932948%. No equivalent DSV metadata experiments; submission dominates profiles. Prior stencil promotion20595204 rejected. New independent physical draw elimination also covers no-twin/writable/read-only cases; no Depth production revision yet.

## PSO Ownership
- Resume77494bedc8a2e55b2469e526d194e6441ea5fd6d CI47930079322 13/14; exact131072+4096. Depth-write nonsplit-1.243880%,split-0.182501%; remaining stencil_write nonsplit+1.297010%, split-0.121188%; peak-12.697355%. Reject3478e7e8 CI47932594525 10/14: depth_mask_zero nonsplit+3.022410%, depth_write nonsplit/split+1.984670/+0.779063%, stencil_write nonsplit+0.764851%.
- New5b047c5b3dfe28d95af9f7d2ebcc8f263fcc0d30 CI47937089295 running on distinct PSO branch: implicit COPY_DEST promotion for private staging buffer, keep write/read and explicit COMMON return; new repeated same-list stencil reuse fixture in both modes. Same mechanism tested earlier on Depth20595204 (rejected there), not a new algorithm; distinct PSO gates and reuse tests. Preserve branch-free mask and original gates. Do not waive negative evidence.

## Native delivery
- FROZEN fe66fdf9e8fec40d303071259ec64d986551bea7 (workflow head4a52ed12f02645d61954a01ea411117fa37c8752 CI47934517922) 16/16 exact per mode,16/16 paired timing, peak record -94.388867%, total -82.426343%. Native singleton total -5.613258/-0.893579%, off -18.630288/-3.584073%; on kind1 pooled total79050->79600ns despite negative paired gate. [PR handoff](DR57-OCCLUSION-CONSTANT-PUBLICATION-HANDOFF.md).
- Preserve prior FROZEN24e351587fde867c6e14ac51dac741b3936476dd CI47921906991 14/14 per mode +16/16 and all prior pins. PR owns #784 conflicts/publication; no Dev edits. Arena/callback excluded: memory/card::take drains global pending jobs and opaque Step::Run/Host/after_gpu callbacks lack explicit replay contract. Do not admit without ownership and per-replay proof; audit done, no unsafe changes.

## Other obligations
#709 existing capture handoff DR37-709-CAPTURE-HANDOFF.md unchanged; no new actionable CBV values. Preserve coverage and gradual LOD. Existing PR-owned and parked obligations in prior checkpoint. Recheck all current runs after updates; process completed evidence before new submission.
