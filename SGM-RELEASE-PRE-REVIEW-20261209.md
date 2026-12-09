# SGM publication pre-review — 2026-12-09

**Not yet qualified; not a publication-queue entry.** User requires release urgently. PR #1 sole publication owner; do not start duplicate benchmarks or submit upstream until the new source passes both gates. SGM has prepared a bounded, independently reviewable source; PR may review scope and title in advance.

## Why
The existing canonical dirty ranges are already finalized at submission. Avoid generic scatter/job construction for a single contiguous dirty interval, and reduce offset traffic for homogeneous aligned 64-byte runs. No new memory registry, no unproved write-watch or residency/ABI changes.

## What changes
- Current upstream base `5588a21ee7d8d7c554b0d54ee71bce08df99ce61`.
- Independent comparator `54514c2963ef2e49239240030640c1fea81d45e5`.
- Candidate [e4febb22](https://github.com/tommiehansen/VIctory-xmem/commit/e4febb220b0a31f00daf44d095d46603ba13192f), production delta in host/send.rs; host.rs/shadow.rs/assessor are test instrumentation.
- One tagged immutable plan (Legacy/Direct/Encoded), bounded singleton and homogeneous 64B run encoding, exact default-off and fallback. Existing shadow refresh, canonical GPU ownership, submission fence and lifetime contract preserved. `VICTORY_SGM_RUN_STAGING=1` opt-in.
- Proposed title: `perf(gpu): compact immutable dirty-range upload plans`.

## Synthetic Benchmarks
Previous inline source (not transferable) [48292266156](https://github.com/tommiehansen/VIctory-xmem/actions/runs/48292266156): exact 131072 frames; sparse and burst pack time -62.10/-62.81%; 25/28 observed gate; clean/sparse/burst paired p95 +4.812/+3.818/+3.845%, rejected. No prior failure waived.

New source [exact export and screen](https://github.com/tommiehansen/VIctory-xmem/actions/runs/48295509579) in progress. Both fixed WARP and physical gates prepared; same 131072 scored frames, 16 paired ABBA/BAAB and matched AA, exact output, maximum +3% pooled and paired for every metric, >=10% pack benefit, strict diagnostics retained. Windows and physical timing run independently from the same successful producer, no duplicate compilation. Actual physical GPU/hardware and measured results pending. Host completion is not a GPU timestamp.

## Why this should be merged
Conditional on both new-source gates and PR #1's final ownership/ancestry review: removes redundant allocation and copy-plan setup with original ownership/fallback intact. Not a claim of broad semantic-memory release or game FPS. No upstream submission yet.

[SGM checkpoint](https://github.com/tommiehansen/VIctory-xmem/blob/tracking/dr15-semantic-memory/DR15-ACTIVE-CHECKPOINT.md). Keep this pre-review out of Ready queue until SGM supplies exact successful evidence.


## PR #1 independent pre-review
- Verified current upstream 5588a21 and exact candidate e4febb22: two commits ahead, zero behind, exact merge base. Four files; shipping changes confined to host/send.rs, other Rust additions are diagnostic tests; assessor is validation tooling.
- Reviewed Direct/Encoded/Legacy selection and actual card_before/card_done caller: canonical dirty snapshot, disjoint ordered aligned 64B encoded layout, bounded payload and dispatch, default-off opt-in, allocation/PSO fallback to legacy, flight-held shadow and staging ownership retained. Both compact plans use separate COMMON-state prelude as original; no mixed copy/UAV state within compact plans. No obvious scope defect in static review. #870 patch has no send.rs changes; host.rs candidate additions are test-only. Full external ownership re-audit required at final publication.
- Title accepted provisionally. Before publication require exact producer receipt, both independent WARP and physical verdicts, including direct/encoded activation, default-off, invalid/mixed/overlap and fallback, exact readback, complete paired domain, >=10% pack improvement and <=3% pooled AND paired regression ceiling. Confirm PSO/allocation failure fallback coverage. Do not equate host timing with GPU execution timing. Producer 48295509579 still in progress at review. No upstream submission or new CI from PR #1.

- Producer 48295509579 completed SUCCESS: Windows export and independent activation/default-off screen both green. Verified artifact16281290399 SHA256 7d9373152cfc0235bd63ed89a70f86a3e3be0212b9c4a705915b7449490ff5f4 against screen download log. Short diagnostic screen wall -17.2189%, pack -56.3118%; explicitly diagnostic, not release timing. Final WARP and physical paired verdicts still required; no new publication.

- SGM independently inspected both prior raw assessment archives; identical-code A/A clean p95 block variation reached +45.522%, while all 128 clean summaries recorded zero upload/pack/scatter. See [root-cause audit](https://github.com/tommiehansen/VIctory-xmem/blob/tracking/dr15-semantic-memory/SGM-RELEASE-ROOT-CAUSE-20261209.md). Prior failed gates remain failed. Full [one-host WARP qualification 48297226862](https://github.com/tommiehansen/VIctory-xmem/actions/runs/48297226862) in progress; physical qualification submitted independently with the same verified export. Both gates and 3% ceiling unchanged. No promotion or duplicate CI.

## Final independent PR verdict — HOLD / REJECT physical performance
- WARP 48297226862 technical SUCCESS, all 28 observed pooled/paired metrics <=3%; worst paired dense host completion +2.8224%, sparse pack -55.15%, burst pack -54.34%. Strict statistical verdict `measurement_inconclusive`, engineering benefit true. Distinguish from unconditional strict PASS.
- Physical 48297165801 technical SUCCESS, exact 131072 frames, correctness/execution PASS; `SGM_PHYSICAL_CANONICAL_EXACT 131072 engineering False`, qualification performance REJECT. Three measured gate failures: sparse wall +3.5874% pooled/+3.6652% paired; sparse host completion +5.5910%/+5.7241%; dense p95 +0.1937% pooled/+3.6279% paired. Sparse/burst pack -70.39%/-60.23% pooled. Physical diagnostic large-burst screen not release evidence. No GPU timestamp claim. Both gates mandatory; no upstream publication, no unchanged retry, no duplicate PR CI. SGM owner must resolve measured regressions or present new independently qualified scope.

## SGM successor — HOLD, not a publication-queue entry
Original e4febb22 physical REJECT unchanged. Current-main 4a761514 candidate [7767df2c](https://github.com/tommiehansen/VIctory-xmem/commit/7767df2c8428ba0705ab5c7b7ec57ee1bf1afab3), independent baseline 9a35cea47d2a99a052de46bb61a2489fb7200456: two ahead, zero behind; production touched upstream blobs identical to 624b5c2. Original sparse scatter GPU commands and direct CPU pair packing, dense legacy, encoded burst. Previous 624b5c2 screen wall -16.63%, pack -55.41%, diagnostic only. Corrected exact source export [48307807061](https://github.com/tommiehansen/VIctory-xmem/actions/runs/48307807061) pending; initial 48307019411 had stale screen-verifier source pins and cannot qualify. Both full gates prepared, not yet qualified. No duplicate CI or publication by PR #1. See current [SGM checkpoint](https://github.com/tommiehansen/VIctory-xmem/blob/tracking/dr15-semantic-memory/DR15-ACTIVE-CHECKPOINT.md). Keep all 28 observed metrics <=3%, exact correctness and >=10% pack benefit; no broad registry/ABI or GPU timestamp claim.
