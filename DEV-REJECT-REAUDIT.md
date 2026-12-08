# Dev — user-authorized review of previously rejected candidates

Scope: previously rejected Dev candidates only, not Dev2/HWRT/semantic-memory. Exact current main f31bd1a5dbca386a3a3bb755f040b56abc4d49ac. Recheck all 19 historical REJECT dispositions from batches 1–7 and #408 from batch 10; #729/#774 already independently requalified PASS. Prior source and CI evidence in frozen checkpoints: [batch 2](https://github.com/tommiehansen/VIctory-xmem/blob/fec93bd60b5be288cef7aae24fb5aaabad06d2ae/DR-L-CONTINUATION-DEV-CHECKPOINT.md), [batch 4](https://github.com/tommiehansen/VIctory-xmem/blob/ed31484ef723ccfac97efc0b537d239b88ff4a47/DR-L-CONTINUATION-DEV-CHECKPOINT.md), [batch 5](https://github.com/tommiehansen/VIctory-xmem/blob/76902eeb4239549d0c8fca510039461a9f8b6b52/DR-L-CONTINUATION-DEV-CHECKPOINT.md), [batch 6](https://github.com/tommiehansen/VIctory-xmem/blob/6a63413119ae6972eda910c685f3707d8272184c/DR-L-CONTINUATION-DEV-CHECKPOINT.md), [batch 7](https://github.com/tommiehansen/VIctory-xmem/blob/be2295f189c3d128b0fb423c3fc87881d1b0fae5/DR-L-CONTINUATION-DEV-CHECKPOINT.md).

| PR | Review | Decision |
|---|---|---|
| #248 | Total -30.22/-19.76%, partial +0.002594%; exact WARP coverage. | Highest readiness; independent ABBA/BAAB 24 blocks, strict unchanged gates, test-only head 2de1a0d394c6772b511807808c3d8f97530799c2 CI48001991654 active. Wide path/native remap/physical qualification still needed; coordinate with #666 (correctness preservation, not same staging skip). |
| #233 | Scan -97.31% best, mutation +1.64% previously; one-comparison common-owner insert repair head 00193b340cc088346331a4f155d15c5b12ee8bc5. CI48002368795 technical success, exact 768 arms; new scan -97.296%, mutation worst +3.250% (128 single-owner), other positives +0.458/+0.535/+0.346/+0.141/+0.110%. | Remains REJECT. Need materially better owner-mutation mechanism or actual production submission evidence, not identical reruns. |
| #222 | Ordered sort -72.90%, reversed +0.94% previously. 32 independent ABBA/BAAB blocks with A/A, head 691854420e942ef377ee1aa59e0d82fb984f8fa2 CI48002419813. New ordered 256/1024 -63.906/-65.573%; reversed +5.953/-0.202%; random +0.591/-0.093%; overlap +0.318/+0.119%. | REJECT; needs cheaper unordered fallback, no noise subtraction. |
| #767 | Immediate -41.09%, signal-only -43.77%, blocked -10.99%; relay +0.764%. | High-priority targeted future repair of relay ownership/snapshot overhead, preserve actual retained references. No new test yet. |
| #599 | 4096 draw list total -24.92%, tail -41.89%; 256 no-split total +4.41%. | High-priority narrow admission/fallback improvement; retain exact ordinary VS/unsupported coverage. No new test yet. |
| #726 | State-only unchanged -93.79..-96.90%, mixed -81.80..-84.56%; continuous mutation +2.98%; render not qualified. | Potential but needs actual end-to-end rendering and mutation optimization, lower readiness. |
| #762 | Hosted lane -79.83%, p99 -90.46%; physical proxy 8/12 gates, +0.064..+1.167% positives; actual physical net gain marginal. | Hold; need causal production path improvement, no repeat of same proxy. |
| #776 | Empty/mixed up to -94.93/-63.45%; repeated independent singleton failures, fused and borrowed-body variants previously tested. | Hold after multiple attempts; not identical retry. |
| #313 | Queue selection -74.08%, lifecycle total -15.60%, seven mutation regressions and empty +33.33%. | Hold; costly extra index, not small-regression candidate. |
| #717 | SRV -76.81%, UAV -55.55%, null +6.90%, texture UAV +0.318%; no rendered output qualification. | Hold pending genuinely cheap null/texture fallback and actual shader output. |
| #581 | Native query -14.81%, planner +6.23%, native controls positive. | Hold; end-to-end planner cost not resolved. |
| #710 | CPU allocation -96.65%, repeat physical transfer regression +5.59% with low A/A. | Hold; actual repeated-copy layout mechanism, not noise. |
| #655 | Initial total -13.48%, subsequent changed refresh +20.45%, prep +273.40%. | Reject; major subsequent-refresh regression. |
| #659 | Initial total -17.13%, subsequent +8.51%, small +3.74%. | Reject; meaningful control regression and shared streaming scope. |
| #795 | GPU -13.33..-43.01%, only 59/96 physical gates passed. | Reject; major unresolved recording/total regressions, no duplicate General work. |
| #308 | Best total -3.45%, multiple positive controls. | Reject marginal total; no #585 prerequisite restoration. |
| #725 | Latest independent actual production -1.30% best, earlier atomic +29.37%. | Reject marginal net. |
| #732 | Best actual -8.17%. | Reject below material threshold. |
| #579 | Dense +22.81%, contention +112.97%, no material speedup. | Reject. |
| #730 | Target hit -4.51%, mixed -2.13%; inline -12.28% not sufficient target coverage. | Reject marginal actual target. |
| #408 | Historical parser/preflight +12.82..+982.13%, missing independent scoped path. | Reject; batch 10 screening remains. |

No gate relaxation, no new physical requests for rejected candidates. #248/#233/#222 are the three immediate rechecks; #233/#222 remain rejected after fresh data, #248 still running. #767/#599 next targeted candidates only if actual scoped repair is established. #729 independently PASS and handed off, #774 already PASS and handed off. 
