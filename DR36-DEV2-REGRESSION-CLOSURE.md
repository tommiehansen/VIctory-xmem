# DR XXXVI Dev #2 — regression closure
Current branch pins below, not Ready. Native cold replication can deliver independently of retained result (user directive). Zero regressions, no quality changes. Physical GPU optional.

## Multi-Draw
HEAD a269796967bcf8162e604788090e3b55ca687d0a CI47870193237. Production thin stream admission infers possible stride from next record and rejects incompatible/short runs before signature/resource lookup; actual signature must still match. No change to prior 8..32 bounds, abandonment poll, per-record identity, refresh, clamp budget, ownership or fallback. Backend diagnostic uses same signature/PSO for three exact-render arms: padded singleton, packed singleton, packed multi; six balanced execution orders, 192 groups, separate clamp and draw GPU timestamps and paired phase differences. This isolates layout from ExecuteIndirect without replacing old gates. Not yet benchmarked. CI47867712825 and 47867803470 Linux successful; Windows pending. CI47864896719 packed predecessor and 47868453828/47868906771 pending. Previous 221184 State exact pixels, recording up to -48.462255%; State strict2/4, backend1/8; negative gates retained.

## Replication
Superseded CI47864984065 failed WARP E0603 (private ir::build in guest test) and E0308 (unit return) and Linux E0308. Unit return fixed previously in 68584f56; remaining guest IR compile error also present on prior new pins, corrected fea1519a4859a25a1972e7115e400f52c5ee1b09 using public production spill::build(native). CI47870017108/47870017078. HEAD205ce9913401964cc1c28753bf2635540eccaa82 CI47870408607/47870408676 rejects short bound ranges and identical host resource before mapping lock/peek; these were mandatory later refusals already. Retain bound SRV identity, physical disjointness and existing state/lifetime checks. No new cache. CI47865862878/47865862997 and 47867927107/47867926961 pending.
Superseded Lavapipe CI47864984157 jobs146788785654/146788786118 completed: DR32_COLD_EXACT native 21/21 each, worst total -3.704914%/-10.522115%, worst GPU -0.697/-17.636us; all native pass. Fallback4/14 and8/14, worst total +13.979414%/+1.211614%, GPU+2.309/+2.736us. Third job pending at observation. Do not equate Vulkan synthetic native route to qualified actual guest production path. Need WARP guest execution and activation/fallback gates. Cold route independent of retained lease. DR XV latest active pin6ace580e remains unresolved arbitrary CPU write contract; DR35 immutable lease request stands, no competing registry, no warm production claim.

## #769 PR advisory
CI47868732589 job146802033009 SUCCESS on 7948305ac88f2135e02e48258edd5cee5b508def: 5600 original exact +24960 matched exact,384 groups, 192 observations per arm per stratum. Balanced six orders and same PSO A/A and B/B. Pooled median/p99 below (microseconds, original->candidate):
| case/batch | Submit median | Submit p99 | GPU median | Close-to-fence p99 |
|---|---|---|---|---|
| 4/19 | 30.50->30.50 | 59.0->56.2 | 96.80->92.90 | 218.6->240.9 |
| 4/128 | 63.90->64.00 |107.8->94.5|603.95->537.50|783.8->746.6|
| 7/19 |31.70->32.10|55.7->58.7|98.40->91.65|200.5->182.1|
| 7/128 |63.90->64.45|113.2->140.7|614.40->539.45|845.7->758.8|
Positive paired Submit block medians 3/8,4/8,4/8,6/8. Case7/128 p99 +24.293286%; residual cost not removed by balanced order. GPU median all four improved; same-PSO controls show residual order/environment variation, not causal physical title regression closure. Prior matched physical p99 +21.77% still open. Keep Draft; PR pin c741a002 untouched. Next useful diagnostic is persistent queue backlog with explicitly controlled occupancy and fence depth, not equivalent serialized remeasurement. No new public reply.
