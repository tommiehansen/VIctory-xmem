# Dev — user-authorized review of rejected candidates

Current exact base f31bd1a5dbca386a3a3bb755f040b56abc4d49ac. User authorizes rechecking earlier Dev REJECT candidates, prioritize measured material gains and bounded small regressions. No old PR reopening, HWRT, semantic-memory architecture, duplicate PR work, gate weakening or FPS claims. Historical evidence: [batches 1–3](https://github.com/tommiehansen/VIctory-xmem/blob/ed31484ef723ccfac97efc0b537d239b88ff4a47/DR-L-CONTINUATION-DEV-CHECKPOINT.md), [batch 4](https://github.com/tommiehansen/VIctory-xmem/blob/ed31484ef723ccfac97efc0b537d239b88ff4a47/DR-L-CONTINUATION-DEV-CHECKPOINT.md), [batch 5](https://github.com/tommiehansen/VIctory-xmem/blob/76902eeb4239549d0c8fca510039461a9f8b6b52/DR-L-CONTINUATION-DEV-CHECKPOINT.md), [batch 6](https://github.com/tommiehansen/VIctory-xmem/blob/6a63413119ae6972eda910c685f3707d8272184c/DR-L-CONTINUATION-DEV-CHECKPOINT.md), [batch 7](https://github.com/tommiehansen/VIctory-xmem/blob/be2295f189c3d128b0fb423c3fc87881d1b0fae5/DR-L-CONTINUATION-DEV-CHECKPOINT.md). Review archived records, not blanket repeated execution.

| Candidate | Measured potential / blocker | Disposition |
|---|---|---|
| #248 | submitted -30.22%, earlier-list -19.76%, partial +0.002594% | Requalify exact main/candidate, 32 independent ABBA/BAAB and A/A; head 21408b1e5cfeb3107562faf90db3fca9258ba3fe CI48037458770 active. Wider submission and actual remap/physical controls required before publication. |
| #767 | immediate -41.09%, signal-only -43.77%, relay +0.764% | New head bfc102cd25681d05f6723ebb358ddd016b4d0b06 restores verbatim base owned late_signal implementation, separate borrowed path. Independent 24 ABBA/BAAB blocks/A/A + lifetime tests CI48037952035 active. Keep #760 audit separate. |
| #222 | ordered -68..-73%, reversed +0.94/+0.38% | Existing repeat head 691854420e942ef377ee1aa59e0d82fb984f8fa2 CI48002419813 processed: ordered -63.91/-65.57%, reverse256 +5.95%, random256 +0.59%, overlap256 +0.32%, overlap1024 +0.12%; strict REJECT. No duplicate repeat; causal sorting-path redesign needed. |
| #233 | scan -97.31%, mutation +1.64% | Existing repair head 00193b340cc088346331a4f155d15c5b12ee8bc5 CI48002368795 technical pass, 768 exact rows / 16 mirrored blocks per size/mode. Scan -97.30% best, mutation 128 single +3.25%, other positives +0.46/+0.54/+0.35/+0.14/+0.11%. REJECT. |
| #726 | unchanged -96.90%, mixed -84.56%, continuous mutation +2.98% | Reopened: 8c8bc878eaa7d38b1c4d76433266c73c4182963a CI48039366461 active. Restores original Vec storage and mutation path; retains exact bitwise redundant-state elimination and replay/reset/overflow checks. Same-executable paired recording first; separately compiled baseline and rendered readback required if passing. |
| #599 | 4096 total -24.92%, tail -41.89%, 256 total +4.41% | Reopened: 12b9f28db5fbd12549f271c1fe21c0546336349b CI48039451366 queued. Skip checkpoint allocation before earliest legal midpoint (16 prior original chunks for >=32 queued split); still parse state and retain exact order, census, split eligibility and fallback. Existing actual 256/1500/4096 draw/readback controls; independent exact main comparison required if passing. |
| #717 | buffer prep -76.81%, mixed -58.17%, null +6.90%, texture UAV +0.32% | Medium: resolve null/texture admission overhead before repeating. |
| #776 | mixed -63%, all-empty -95%, repeated singleton positive | Medium: multiple previous variants fail actual singleton gate; only genuinely different scoped implementation. |
| #313 | total -15.60%, queue selection -74%, build/mutation +8.35%, empty +33% | Low: extra index lifecycle cost, not tiny regression. |
| #581 | native boundary -14.81%, planner +6.23%, single +0.47% | Medium-low: real native planner regression, new architecture needed. |
| #710 | CPU allocation -96.65%, repeat-batch physical +5.59% | Blocked on actual transfer mechanism, physical regression reproduced. |
| #795 | GPU -13..-43%, only 59/96 physical timing gates pass | Not a small-regression candidate; do not retry without genuinely different design. |
| #762 | substantial CPU lane wins, 8/12 physical gates, +0.064..+1.167% | Medium only if actual physical end-to-end improvement demonstrated; no native proxy fishing. |
| #655 | initial -49% prep; later prep +273%, total +20.45% | REJECT; significant follow-on cost. |
| #659 | initial total -17.13%; later total +8.51% | REJECT pending actual redesign. |
| #579 | dense +22.81%, contention +112.97% | REJECT. |
| #732 | best -8.17% | Below threshold. |
| #730 | hit -4.51%, mixed -2.13% | Below threshold in target. |
| #308 | wide reused prep -12.72%, total -3.45% and multiple overheads | Insufficient material total benefit. |
| #725 | final actual -1.30% best, other positives | Insufficient material benefit. |
| #312 | native total regression +9.21%, no material overlap gain | REJECT. |
| #650 | mixed -3.16%, small +9.87% | REJECT. |
| #761 | total -0.71..-1.36% | REJECT performance; separate Lead correctness review. |
| #408 | historical preflight +12.82..+982.13% | REJECT screen; prerequisite blocked. |

#729/#774 rescued and qualified, no longer rejected. #720 remains active, #716 environment blocker, #723/#585/#728/#719/#784 dependencies remain blocked. #773 permanently rejected; Dev2-owned candidates excluded. No new qualification claimed until CI complete.
