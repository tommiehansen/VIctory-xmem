# DR39 #769 — causal advisory to PR (not Ready)
PR-owned c741a00220bdf09548b0feee7d3427ba16fe89b8 unchanged. CI47878929214 (WARP146838058163) PASS executable; strict gates below. 36864 additional exact words, actual translated #769 baseline/candidate, 128 matched pairs, 8 exact replays/closed list, persistent queue and monotonic fence; no fresh command recording or allocation in replay Submit. Prior 5600/24960/49920 evidence retained.
| case,batch | Submit median us A->B | Submit p99 A->B | GPU median A->B | total median A->B |
|---|---:|---:|---:|---:|
|4,19|52.6->54.4|134.4->114|192.15->177.7|297.9->284.7|
|4,128|89.45->89.5|140.9->148.9|1219.7->1134.6|1375.85->1281.8|
|7,19|52.75->52.5|99.7->93.3|188.45->173.2|291.35->279.65|
|7,128|88.15->88.7|150.5->160.3|1230.3->1145.4|1373.4->1294.65|
All four GPU and total median+p99 gates PASS; Submit only1/4. Case4/128 median paired Submit delta B-first +1.8us, A-first -1.75us; case7/128 B-first -0.8us, A-first +1.0us; across independent blocks sign varies. No single execution-order cause established. Do not waive. Physical comparable Submit p99+21.77% unchanged.
Test-only d79e1458d05e6437e8e4bcb8a061102f5f55c0f5 CI47887558796 adds QueryThreadCycleTime around actual ExecuteCommandLists in closed-list replay. Keep wall-time and GPU/total gates unchanged; separate calling-thread cycle p99/median distinguishes scheduled CPU work from elapsed stalls, not proof by itself (frequency variation). No qualified source edit or upstream reply; PR retains Draft.
