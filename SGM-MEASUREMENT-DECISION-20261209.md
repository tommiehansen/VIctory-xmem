# SGM measurement decision — 2026-12-09

## Verified blocker
Current candidate 4145b13e exact correctness passed. Original strict 48185514752 REJECT; no retrospective waiver. The observed 28 ns sparse announcement difference occurs before the modified staging path in that frame. That does not prove absence of cross-frame effects. Actual large-burst screen wall -20.83%, pack -52.16%; high-resolution sparse/dense/burst pack all improved. Sparse total wall +4.23% remains inconclusive, not a pass. Raw evidence in immutable original artifacts.

[Offline diagnostic 48188306008](https://github.com/tommiehansen/VIctory-xmem/actions/runs/48188306008): all 36 balanced assignments of the existing same-baseline controls failed the strict qualification (30 regression, 6 inconclusive). This is finite observed sensitivity, not a population type-I error estimate. The current rule uses signs of two four-process block differences, then requires affirmative nonpositive direction for 16 wall/tail/prep metrics; exact equality of source does not yield equality of noisy timings. Sign consistency is not statistical significance. Merely adding more frames or rerunning until a favorable direction is observed cannot establish a valid zero-effect test.

## Action already taken by SGM
- Preserved actual candidate and old verdict. No new source variant or duplicate A/B job.
- Ran exact offline placebo analysis with unchanged original assessor and immutable artifact SHA.
- Started [48188553117](https://github.com/tommiehansen/VIctory-xmem/actions/runs/48188553117): same-runner, baseline-only 32 fresh processes, fixed 8 paired blocks, 32,768 scored frames, raw ns and paired uncertainty; no compilation, no physical GPU queue. No candidate promotion from this calibration.

## Prospective decision required before requalification
Do not retroactively change the strict gate or accept the latest rejected result. Set an explicit engineering meaning of "no regression" before any new A/B collection. Exact zero effect is not established by finite noisy observations. Keep exact correctness, activation, full readback, fallback, ownership, independent current-main comparator, matched A/A and all scenario coverage. Retain all original raw metrics and original strict report. For any proposed statistical method, pre-register the sampling unit (four-process block), fixed count/order, metric-specific absolute/relative non-inferiority bounds based on engineering impact rather than noise alone, multiplicity treatment, and a baseline A/A capability gate. Require upper confidence bounds within the approved limits; if instrument noise exceeds those limits classify measurement as inconclusive, not PASS. Do not increase limits merely because the runner is noisy. Keep actual physical RX9060 XT gate; Windows/WARP CPU software timing is not physical GPU timing. Confirmed material regression still rejects. A positive actual-path effect must be demonstrated; no scope or correctness waiver.

No approved replacement margin exists yet. The user's prior 81ns acceptance applies to a different historical measurement, not these results. SGM asks Lead/user to approve the prospective engineering limits, not to rubber-stamp a failed candidate. Until then keep original gate and no upstream submission. PR #1 sole publisher.

Cache-first, no private hosted compute, no Mesa rebuild for approved identical runtime. No unchanged retry.

## Completed independent calibration
Run 48188553117 completed success; 32,768 exact scored frames, 32 baseline processes, one runner, no compilation. Approximate 95% paired intervals (identical executable):
- sparse announcement +26.758ns, interval [-12.171,+65.687]ns; observed current A/B +28ns is inside this observed A/A interval, but cannot be certified as absence of regression.
- sparse pack +1.626ns, interval [-8.819,+12.072]ns. Current A/B -158.7ns is far larger than calibration halfwidth (independent historical runs, not a pooled inference).
- dense pack +0.632ns, interval [-124.353,+125.616]ns.
- burst pack +12.442ns, interval [-5.863,+30.748]ns.
- clean wall interval [-39.184,+37.393]us; sparse [-31.929,+22.455]us; dense [-5.184,+37.935]us; burst [-44.984,+35.978]us. All 32 reported metric/scenario intervals include zero; no genuine source effect in the baseline-only experiment.
- sparse total timing A/B remains inconclusive. Wall-time uncertainty is too large to certify a tightly bounded no-regression criterion on this hosted WARP runner. Do not equate exact correctness or the successful diagnostic CI with candidate release.
Recommendation: require prospectively agreed engineering limits and matched baseline capability; fix hosted timing stability before requalification (same-runner fixed blocks, high-resolution pack, controlled runtime, physical production timing). No blind A/B retry. All previous strict decisions retained; no private hosted compute or Mesa rebuild.
