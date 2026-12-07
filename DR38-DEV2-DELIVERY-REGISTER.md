# DR38 Dev2 delivery register — 2026-12-07
Allocation 45/35/10/10; [DR37](DR37-DEV2-DELIVERY-REGISTER.md) retains all prior positive and negative gates. No gate waiver, no upstream merges.

| Candidate | Commit | CI | Blocker / handoff |
|---|---|---|---|
| Exact normalized A | 65203b38feea463349bd73e8b1c54f43dc02e799 | 47876097774 all PASS | [Qualified PR handoff](DR38-DEV2-NORMALIZED-A-QUALIFIED.md), freeze pin. 78/78 AMD pairs, 66 wins/12 unchanged, 262138 CPU /137736 WARP exact. |
| Multi-Draw clamp | 137b4bc20cd853725328cf49eba37359b7f5f120 | 47877707664 | Pending. Opt-in exact division bypass when <=8 instances; original path above threshold; budget, draw count, synchronization unchanged. New WARP mixed/large/boundary tests and three timing blocks plus State. Existing packed and grouped regressions retained. |
| Replication | 113a7ae741b14174176e9e670bee2f470b3ec848 | 47878132495 /47878131917 | Cached immutable Shadow widths, no duplicate COM description in actual placed route; reject alias before COM. WARP/Linux pending. Lavapipe native63/63,warm27/27,bypass27/27,fallback12/42. AA controls below. Actual State activation remains unqualified; no delivery. |
| #769 | 00a099103782eafa7a26ac9a167ea2a4656fb23d | 47873170374 | Draft; PR-owned source pin untouched. Controlled backlog exact49920 additional, persistent Submit p99 not resolved. PR has acknowledged advisory. |
| Normalized B | e0189e0216549bccdc96b3ce8642587e557f9696 | 47875367842 PASS | Census fixture positive/negative controls pass; actual capture corpus unavailable. No speculative lowering. Keep queued; request actual known shader corpus from DR/Lead, not physical GPU testing requirement. |

## Fallback evidence
CI47878131917 all three completed. For14 original-dispatch cold fallback shapes/block, A/B vs identical A/A diagnostic added without lowering strict gates. GPU positive counts: block2 A/B7/14, A/A6/14 (max+6.858/+4.899us); block1 A/B8/14, A/A2/14 (max+2.894/+0.591us); block0 A/B8/14, A/A5/14 (max+2.028/+5.017us). A/B max total +6.34312%, A/A max +3.227471%. Identical GPU command counts/regions/barriers proved, timing variability established but causal closure not established. All previous failed cases remain gates. No retained-result dependency or competing DR XV ownership.
