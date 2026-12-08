# Dev #2 — Batches 7–8 closed

2026-12-08. Live upstream main f31bd1a5dbca386a3a3bb755f040b56abc4d49ac, tree d49613384f0a10dd1e2de216bd11c6db7f478b85. [P0](https://github.com/tommiehansen/VIctory-xmem/blob/tracking/phases-8-10/DR-LI-UPSTREAM-CUTOVER-P0.md), [Lead](https://github.com/tommiehansen/VIctory-xmem/blob/tracking/phases-8-10/PHASES-8-10.md), [PR format](https://github.com/tommiehansen/VIctory-xmem/blob/tracking/phases-8-10/PR-FORMAT.md). User authorizes batch 8 in parallel. No HWRT, semantic memory, duplicate or terminal rejected work. Independent current-main branches only; new >=10% measured relevant improvement and no regression, activation/correctness/fallback, actual native GPU where needed. PR #1 sole publisher. One active + one waiting Bazzite per owner, no competing GPU jobs. No gameplay or upstream writes. Max 16 KiB.

## Frozen previous evidence
[Batches 4–6 finalized](https://github.com/tommiehansen/VIctory-xmem/blob/9afba60569111c6a1ff0302de7a9679b9907753c/DEV2-CHECKPOINT.md) (all gates, source pins, run IDs and blockers).
Batches 1–3 REJECT #351/#352/#646/#778/#763/#765/#769/#660/#752/#647/#574/#586/#630/#766/#469, permanent #773.
Batch 4 REJECT #742/#744/#727/#745/#755/#657.
Batch 5 BLOCKED #601/#604/#724; REJECT #731/#746/#758.
Batch 6 REJECT #656/#692/#748/#749/#606/#743. #692 fresh 47996985880 total -10.4334%, recording +1.1482%; no retry or dependent #722. No open earlier CI or handoff.

## Batch 7 — six screening dispositions
[Assignment](DEV2-BATCH7.md); [detailed Lead report](DEV2-BATCH7-8-LEAD-AUDIT.md) commit 64150b3bfe498d24e5f1736673b3992bb4d8659f.
| PR | Disposition | Evidence |
|---|---|---|
| #243 | BLOCKED ownership | directory sentinel fault report path overlaps Semantic GPU Memory; historical 27% fault counts not elapsed. No code. |
| #402 | REJECT residual | #545 historically merged, current BDD functions differ from historical scratch; residual +1.44/+0.85%, same digest. No new representative bottleneck. Lead restoration audit for merged slices. |
| #404 | BLOCKED previously merged slices | #546/#547 historically merged, both diverged from new main. ir.rs uses HashMap copy table, not historical dense Vec; no prune_unreachable/effects_into symbols. Cannot claim present; route to Lead; no duplicate combined implementation. |
| #584 | REJECT | Current same-condition select optimization, explicit historical XOR guard swap absent from simplify; historical -2.72/-0.69/+0.30%, no material new workload. |
| #598 | REJECT | Prior WARP -3.33%, final ISA identical, current FIXED=256 collides with old hoist switch. |
| #648 | REJECT | Prior dispatch +4.80/+8.28%; preserve abort semantics; no rejected #647 dependency revival. |
Batch7 6/6 dispositions, no new timing for excluded/marginal historical candidates; no PASS or source delivery.

## Batch 8
[Assignment](DEV2-BATCH8.md); all six closed/unmerged; [Lead audit](DEV2-BATCH7-8-LEAD-AUDIT.md) contains exact current source references, counterexample, prior evidence and requested separate authorization.
| PR | Disposition | Evidence |
|---|---|---|
| #664 | REJECT | 47634227414 historical +25.21/+50.02% ISA, +180% VGPR; current lacks position-first/clip selector; no new profitable workload. |
| #670 | REJECT | Historical independent physical regressions; current emit/mod.rs:1044 early-depth policy exists but not scoped mesh PSO selector; no enablement/retry. |
| #764 | BLOCKED | Current lower.rs CBV per-dword path lacks #763 residue/row fusion foundation; #763 terminal reject. |
| #722 | BLOCKED | Generic indirect clamp in main, no #692 specialization; rejected foundation and historical -1.49% two-record, +0.42% fallback. |
| #768 | CORRECTNESS AUDIT → Lead | Current draw.rs:1494–1511 collapses sample field to boolean; pipeline/host.rs:911 enables all native samples in quad variant; shader.rs:812ff pixel discard. 4x MSAA mask 0x1 per pixel, PSO 0xf -> variant 0xf before other effects, should 0x1. Current existing unit controls only 1x. New private hosted [48001789947](https://github.com/tommiehansen/linux-ci/actions/runs/48001789947), queue commit 15eddfb81d9b977138079da39e04eb1276f9b78c, job 147258410587: exact extracted classifier method on pinned main, exhaustive 1/2/4/8x uniform masks and unaffected controls; original translator and classifier tests. SUCCESS job147258410587, artifact16141761918, pinned checkout and clean diff; modeled mask mismatches 1x 1/4, 2x 9/16, 4x 225/256, 8x 65025/65536. All 282 unaffected controls exact; both existing unit tests pass; counterexample expected 0x1 actual variant 0xf. No production edits or actual render/native timing; counts are synthetic enumeration not title incidence. Lead report delivered; separate authorization required for fix. |
| #663 | DIAGNOSTICS AUDIT → Lead/DR | Current rtstamps.rs:317–335 VICTORY_PASS_SAMPLE 1/32 generic scopes, draw.rs:5951 generic mesh label; no per-mesh pipeline key/direct-indirect groups. Existing read frame-age/nonzero != exact fence lifetime. Historical separate 8192 ring, zero frequency refusal, abandoned/repeated recording controls; diagnostic only, historical disabled +2.27ns, enabled overhead. No duplicate implementation or HWRT change. |

Batch8 6/6 dispositions; all assigned Batches 1–8 closed, no outstanding CI. No batch 9 or separate implementation assignment found in current Lead register/Dev2 branch. No retry or unassigned development. No new eligible performance benchmark or physical requests. No qualified PR candidates. Lead report at [DEV2-BATCH7-8-LEAD-AUDIT.md](https://github.com/tommiehansen/VIctory-xmem/blob/tracking/dev2-dr16/DEV2-BATCH7-8-LEAD-AUDIT.md).