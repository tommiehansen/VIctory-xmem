# Dev #729 — PASS, PR #1 handoff

Base f31bd1a5dbca386a3a3bb755f040b56abc4d49ac, verified live. Historical #729. Independent branch dev/batch8-729-idle-publication-20261208 head 191c3a055571c9efc04b4aeb99c4be2230d40f51. Production changes confined to host.rs: authoritative inline singleton twin + map promotion; zero pending fast exit, direct singleton publication, multiwriter fallback, reset under existing lock. Last repair eliminates redundant singleton atomic read. Resource.rs contains exact tests; remove legacy comparison/test-only timing helpers and CI/tools from clean production delivery, keep exact reset and multiwriter tests. No GPU command or HWRT change.

[Final independent CI](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47999919516), job147252281679, technical success and strict PASS. Separate original-main and candidate executables, 24 ABBA/BAAB process blocks, eight timed samples per process, actual host list twin preparation/publication. Normal/diagnostics and exact/reset/multiwriter checks pass.

| Retained twins / workload | Paired elapsed change | A/A median absolute |
|---|---:|---:|
| 0 idle | -15.306161% | 0.382206% |
| 1 idle | -16.606644% | 0.250313% |
| 32 idle | -46.917358% | 0.979323% |
| 1 continuous writer | -6.420744% | 1.298299% |
| 32 continuous writers | -3.902180% | 0.629406% |
| 32 mixed | -43.250268% | 0.651853% |
| 1 mixed | -14.971405% | 0.530915% |

All seven medians negative without A/A subtraction. Earlier +1.443851% then +0.215448% singleton control addressed by two scoped production repairs. CPU recording/preparation only, no physical GPU or title FPS claim. No need for physical timing of CPU-only publication metadata; no changed GPU commands. Verify live base, exact production source, before/after absolute measurements from logs and clean delivery correctness before PR. PR #1 sole publication owner.
