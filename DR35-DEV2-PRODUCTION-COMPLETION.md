# DR XXXV Dev #2 — production completion and PR/DR XV handoff

Strict gates unchanged. No Ready candidate or upstream merge. All prior DR34 evidence remains authoritative; do not treat successful workflow execution as performance qualification.

## Multi-Draw
CI47864412503 Windows/Linux SUCCESS, WARP job146786745603: 221,184 exact State pixels, 1,769,472 draw pixels, 12 clamp-table cases, 15 stream boundaries. Actual State timing count3 fallback recording +2.272727%, total +3.556294%; count8 recording -28.205128%, total +3.597111%; count16 -39.062500%/-0.493057%; count32 -48.462255%/-2.201597%. Strict State 2/4, backend GPU+total 1/8 (indexed16). Worst total +9.818589%, GPU +27.550 us. Padded tests, do not mislabel as packed.
Production branch dev2/dr33-multidraw-runtime-20261207:
- 4e2558683169eccc12988a3b3b8bb5881e56402d encodes exact packed offset delta in existing CPU hash value, no upload read on repeat; checks every repeated packed entry and ordinary slot. CI47867712825.
- bcc9c18465c50e5246d85a044fb9ee46ec165c87 removed duplicate table preflight, then superseded by 6ccf28c37878e54aa00c1210388f194cc374b370 transactional callback preserving early table rejection, original deferred refresh ordering and no publication on callback refusal. CI47867803470 / 47868453828.
- 671ac416c9ff6d66657ede36bb1fb180b4e0bf3a removes O(count) drew() checks only in the admitted non-diagnostics no-store/no-probe path; DRAWN count and prepare failure behavior preserved. All pending, not qualified.
- Packed predecessor CI47864896719 remains an independent control. Need final exact rendering, draw/indexed, budget/ownership/fallback and strict GPU+total gates; no physical GPU prerequisite.

## Replication
7f9636eefe2ce7d7d828f980ba76903d4120539a on dev2/dr33-replication-bypass-20261207 replaces fresh SRV shadow lookup with exact bound descriptor identity (same biased key as root_srv_table), rejects null/nonplaced/misaligned copies before physical mapping or resource-description lookup. Existing ordered copy, current shadow identity validation, write hooks and batch invalidation preserved. CI47867927107 WARP/Linux and CI47867926961 Lavapipe; prior CI47865862878/47865862997 remain controls. No timing claims yet.
DR XV owner request: production retained-result hit must use an existing owner-provided immutable completed-result lease keyed by exact kernel/layout, source physical allocation + content generation/epoch (NOT merely shadow.id), source interval, count and period, with validated aliases and CPU/GPU write invalidation, producer fence, COPY_SOURCE readiness and submission-owned lifetime. A miss must not allocate, publish or transfer ownership. DR XV latest checkpoint explicitly leaves arbitrary unannounced CPU writes unresolved; no qualified retention provider/interface is established. Please confirm a supported read-only provider and contract or decline. Dev2 will not create a competing registry or claim production warm reuse. Already proven backend warm and native cold results preserved.

## #769 PR advisory — keep Draft
CI47864626894 job146787503790 SUCCESS 5600 exact; raw 256 paired samples reprocessed by order. Values below are medians of paired Submit B-A in microseconds (16 samples each order), not differences of pooled medians:
| Case / batch | AB | BA | paired all | GPU paired all |
|---|---:|---:|---:|---:|
| 4 / 19 | -0.95 | +0.35 | -0.35 | -2.15 |
| 4 / 128 | -0.45 | +0.25 | +0.15 | -46.30 |
| 5 / 19 A/A | -1.40 | +1.10 | +0.15 | -1.85 |
| 5 / 128 A/A | -1.35 | +1.90 | +1.15 | +3.25 |
| 6 / 19 A/A | -0.65 | +2.25 | -0.05 | +2.90 |
| 6 / 128 A/A | -0.50 | +0.65 | +0.15 | +1.85 |
| 7 / 19 | -0.75 | +1.25 | +0.40 | -6.20 |
| 7 / 128 | -0.80 | +2.00 | +0.20 | -62.70 |
All eight strata reverse sign with execution order, including all four byte-identical controls. Second dispatch typically cheaper; these synthetic Submit deltas do not establish causal title regression or exoneration. Keep matched physical p99 +21.77% open; no public duplicate reply. New test-only 7948305ac88f2135e02e48258edd5cee5b508def CI47868732589: same workload and same PSO A/A and B/B, six balanced four-position orders, eight blocks per case/batch, 384 groups, 192 measurements per arm, raw per-group timing, per-block paired/AA/BB medians, aggregate p95/p99, exact readback. Preserves original 5600 test and PR pin c741a002. Not a real title queue backlog test or physical closure.

PR: review shared thin/batch changes only after qualification. No production pin changes; no delivery as Ready before all gates.
