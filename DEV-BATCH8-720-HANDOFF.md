# #720 — physical PASS, handoff to sole PR #1

Exact live upstream base f31bd1a5dbca386a3a3bb755f040b56abc4d49ac, candidate 3aa194bbc0c3aede91e2aa71568d38647ed63c89. Historical [#720](https://github.com/lobomfz/VIctory-xmem/pull/720). Extract only candidate host.rs/list.rs/resource.rs (retain relevant source tests); omit branch-specific workflow and tools. Preserve narrow full-depth clear admission: exact view/resource, full coverage, flags, valid depth, no stencil plane or through variant; preserve prior reads, pending producer, fallback. No HWRT. Verify clean delivery and current base, only sole PR publishes.

Physical [CI48055859083](https://github.com/tommiehansen/linux-ci/actions/runs/48055859083) job147449517117, immutable queue fd33e14585ae1f03d5bf22b13235934624a9875d. RX 9060 XT 16 GB/RADV pinned native runtime, 48 process launches, 8 ABBA/BAAB blocks and 4 matched AA. Actual production host submission GPU timestamp interval, includes prelude/body, distinct from wall. Median arm-block mean in microseconds, paired median delta separately:

| Prior read | Producer | GPU baseline → candidate µs | Paired GPU delta | Wall baseline → candidate µs | Paired wall delta |
|---|---|---:|---:|---:|---:|
| no | no | 19.380 → 9.055 | -53.309218% | 185.3125 → 155.525 | -16.118342% |
| yes | no | 45.725 → 45.640 | -0.163984% | 211.600 → 210.7125 | -0.472601% |
| no | yes | 25.125 → 17.590 | -29.848425% | 187.275 → 175.025 | -6.648312% |
| yes | yes | 48.110 → 42.655 | -11.366186% | 212.350 → 204.600 | -3.407389% |

GPU A/A signed medians -0.359186/+0.208209/-0.634260/-0.197386%; wall -1.361408/+0.653708/-1.248553/-1.392886%. GPU nonpositive block wins 8/8,6/8,8/8,8/8; wall 8/8,5/8,8/8,8/8. Small prior-reader control near noise, no measured median regression. 1728 exact timestamps and final readbacks incl warmups, 864 exact prior reader depth readbacks, all fallback/state checks passed. Hosted [CI48051783369](https://github.com/tommiehansen/VIctory-xmem/actions/runs/48051783369) PASS, 32 independent mirrored blocks, 2304 prior reader readbacks and 4608 final exact readbacks; wall -57.495/-0.212/-31.819/-19.240%. Distinguish WARP from physical results. No game FPS. Prior failed fixture did not actually read old depth; strengthened real reader qualification supersedes it. #723 remains dependency-gated until publication/dependency review; do not combine automatically.

PR title suggestion: perf(gpu): skip redundant depth twin copies before full clears. Use required four headings, retain original provenance, exact synthetic scope.