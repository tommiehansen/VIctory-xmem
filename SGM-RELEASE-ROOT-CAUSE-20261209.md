# SGM — release root-cause audit, 2026-12-09

## Independently inspected evidence
Downloaded and inspected the full raw assessment archives (not only CI summaries):
- 48289373357 artifact 16279890121, SHA256 ddbc47ccdba8fc383bc98734e1024b9d1d60ad80b4de17e1cda4444c63d6674d.
- 48292266156 artifact 16278959588, SHA256 436080a5c02d80e3a9398d0a3b0859b0fd21a98d0daa0f420f25424309d4ebf7.

Latest inline run: 128 fresh process logs, 131072 scored exact frames (65536 AB + 65536 AA); all 128 clean summaries had logical_bytes=0, ranges=0, raw_bytes=0, raw_runs=0, scatter_words=0, pack_us=0. The clean phase does no optimized upload work. A/B clean p95 block variation is strongly correlated with sparse (r=.939) and burst (r=.927). This does not establish that the candidate has no regression: previous frames, code layout, WARP dispatch scheduling and VM interference remain possible confounders.

| p95 scenario | pooled AB | paired AB | largest AB block | max abs AA block |
|---|---:|---:|---:|---:|
| Clean | +1.053% | +4.812% | +53.974% | 45.522% |
| Sparse | -1.388% | +3.818% | +44.399% | 7.256% |
| Dense | +0.092% | +0.288% | +5.921% | 10.502% |
| Burst | +0.512% | +3.845% | +45.888% | 12.360% |

A/B block 2, semantic position 2: clean wall p95 1342us, completion p95 1297us, prep p95 17us; other semantic position 1 clean 650/605/16us; baseline positions 0 and 3 clean 650/606/16 and 643/600/16us. Same process sparse 1404/1302/85us; burst 1455/1301/113us. A/A block 0 baseline position 2 clean 1331/1281/19us against other identical-baseline positions 655–693us wall. A/B block 9 semantic position 3 clean 884/840/17us vs other semantic position 0 567/529/16us. Whole-process common completion delay, not increased staging/preparation, dominates these failures. No outlier removed, no corrected verdict, no noise subtraction. Prior canonical 48289373357 also showed clean paired p95 -2.047%, pooled +1.352%, sparse/dense/burst pooled +3.465/+3.616/+3.838%; actual regressions cannot be ruled out from this audit. Preserve all original 24/28 and 25/28 rejection records.

## Why release repeatedly stalled
1. WARP software rasterizes on CPU threads (Microsoft: https://learn.microsoft.com/en-us/windows/win32/direct3darticles/directx-warp), GitHub hosted jobs run in fresh VMs (https://docs.github.com/en/actions/how-tos/write-workflows/choose-where-workflows-run/choose-the-runner-for-a-job). A 3% observed cap on a noisy per-process p95 estimator (256 samples/scenario/process) is especially sensitive to shared host delays; the observed identical-code control exceeds the limit by >15x in one block. The independent physical GPU remains essential. General method: https://doi.org/10.1145/2491894.2464160 (variation estimates and replication at relevant levels).
2. Failed timing gate was coupled to the entire producer workflow. The private import correctly requires the producer run itself to be successful, preventing a physical causal measurement even when exact Windows compilation and activation screen succeeded. That sequencing, plus serial recompile/retest, made every noisy WARP failure a new blocking source revision.
3. Original broad native replica is not a production title activation proof. Keep it separate; canonical finalized dirty bytes provide a narrowly reviewable source. No claim that bounded staging delivers the earlier broad native synthetic wall gains.

## Implemented correction
- Stop source churn for timing noise; retain current exact tagged immutable plan e4febb22 on 5588a21 and exact comparator 54514c29. No further source change in this audit.
- Independent successful source producer 48295509579 plus full exact screen; separate WARP and physical qualification on identical verified binaries. No import of previous failed producer.
- Full WARP replay on one VM, fixed 16 ABBA/BAAB blocks with matched AA, unchanged 131072 scored frames and all original metrics/caps. Added Windows GetSystemTimes/GetProcessTimes telemetry outside measured intervals to every process (commit 31af1a5c); record raw CPU/idle/other busy ticks, wall, CPU count, host and process identity. This is diagnostic only; not subtracted from measurements. Unexecuted until producer success. Do not select favorable reruns or exclude any frames.
- Physical prep 1433d8ce1 uses approved cached current runtime, same full domain and original 3% pooled+paired cap. Run independently after successful producer and exact receipt, not after WARP timing. Require both gates as presently specified; no upstream publication before both pass.
- If WARP remains incapable of resolving 3%, distinguish measurement inconclusive from proved code regression in review; request explicit prospective Lead/user decision on capability-based methodology and physical-vs-software performance roles. Do not retroactively promote failed evidence or waive the user's 3% actual regression limit. Keep WARP correctness mandatory and preserve WARP timing diagnostics.
- PR #1 pre-review is filed; final handoff only after actual applicable gate success. No further speculative refactors to chase p95 noise. No new Mesa build, duplicate qualification or private hosted compute.

This audit proves observed common-mode timing variability and a workflow dependency bottleneck, not the precise VM scheduling cause or a fully qualified release. Actual raw telemetry and physical results remain required.
