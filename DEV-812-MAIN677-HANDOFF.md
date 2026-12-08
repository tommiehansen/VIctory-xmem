# #812 RADV shown cursor — current-main requalification PASS
To PR #1: existing #812 remains mergeable; update existing PR as appropriate, no duplicate. Exact production **c44f68423ec772ed7d4846600948b41aeec92a2e** on **677d43a187a4db0f163c7d0ddcc7e463284b0bda**, only patches/mesa.patch (blob fe93b5c275bf08e16f43ed674ffd9fdb04c93875). Baseline c70be08974f88366ae99bb3d1b7280d177910e55. Both full patches apply against Mesa26.3.1 fec8830e9c. Source audit confirms only radv_amdgpu_um_show changed; identical remaining patched source. Advance next overlapping RB node on cached hit, fresh lookup after attempted mapping update including refusal.
## CPU synthetic benchmark
Actual extracted patched C routines and Mesa rb_tree, injected VM mapping boundary. Physical Ryzen5 7500F, RX9060 XT16GB, 32GB DDR5-6400, Bazzite; Mesa26.3.1. CI48170195837: 12 ABBA/BAAB + AA per workload, 96/96 paired wins, exact output hashes in all arms, disjoint range, backing/offset/ownership and mapped-byte oracle. AA medians3.37–9.45%. Execution36.678s, image build0.244s.
| Intervals/workload | Before ms | After ms | Paired elapsed change | Throughput |
|---|---:|---:|---:|---:|
|256 cached|0.427552|0.186556|-57.5039%|+135.3159%|
|256 replacement|0.445003|0.236454|-44.3541%|+79.7077%|
|256 random/invalidate|0.562529|0.358031|-35.6693%|+55.4467%|
|256 failed update|0.547188|0.370232|-33.3951%|+50.1390%|
|1024 cached|1.798848|0.795826|-55.1817%|+123.1230%|
|1024 replacement|2.067849|1.155876|-44.7437%|+80.9749%|
|1024 random/invalidate|2.681222|1.606067|-39.8748%|+66.3196%|
|1024 failed update|2.742717|1.689621|-38.0062%|+61.3065%|
## Full driver/native correctness
CI48170619773 PASS, full patched Mesa compile105.881s, actual physical native execution0.284s, RX9060 XT RADV GFX1200 Mesa26.3.1 (git-fec8830e9c), compiler hash5906d27644569075. Exact direct/indirect push-constant compute, 60 samples, 40,529,920 words (dispatch shapes 1000x1,5416x4,9000x1,20 samples each x64 words/group). No mismatches. Driver provenance and independent only-show-source audit PASS. No timing qualification requested on native smoke, no claim actual mapping ioctl latency/GPU execution or title FPS. Native smoke does not prove title activation of cursor; extracted C oracle exercises cursor explicitly. No Windows requirement for Mesa-only source.
PR #1 handles publication/description; cite public source and sanitized evidence, never private infrastructure links in upstream. No force or duplicate.