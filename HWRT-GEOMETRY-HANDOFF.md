# HWRT Geometry — qualified layer handoff to sole PR #1

Disposition: **qualified geometry delta, handed off for sequential review; publication dependency blocked by Memory**. User explicitly requests Foundation and Geometry handoff. Do not publish the unqualified Memory parent or open a combined PR. Foundation remains independently ready.

- Suggested title: perf(hwrt): accelerate geometry preparation and refits
- Historical provenance #595, #602, #756. Exact three-file clean commit [faa125f209f88af49aa18d6962c040073fcfedbc](https://github.com/tommiehansen/VIctory-xmem/tree/hwrt/final-delivery-3-geometry-v2-20261208); tree 54574760eaf80fd5bfeb9478ec780c9a5376ab17; parent cbaa34635cc4f6ab09549d86089a0d2fcd795d23 (Memory candidate NOT qualified). Foundation 305dfcb8, upstream f31bd1a5 verified live 2026-12-08. Geometry-specific delta is independently tested on that exact parent; do not claim independent applicability to Foundation alone without replay and requalification. Preserve sequential dependency or coordinate a separately qualified Foundation-based extraction with HWRT.
- Scope: compact geometry keys initialized in final allocation, refit layout reuse, Quant24 SIMD decoder, exact meshlet decoder improvements. Source blobs: hwrt.rs e17a78a2be925ee07f82aee99d4d965604292f85; quant24_cpu.rs a2086e803588ad94a68b53fafcc3c6db12bce61e; quant24_cpu_bench.rs 23a0710bcb5305cf4528f2b87cc4dfe99b3d9d22.
- Hosted [CI48044331254](https://github.com/tommiehansen/VIctory-xmem/actions/runs/48044331254), geometry job 147401448149 **PASS**, 159 HWRT +5 HLE tests and retained explicit oracles; 78/78 paired timing gates. Compact layout -11.00..-60.48%; refit -43.94..-84.29%; mixed refit/full build -42.66..-75.05%; meshlet -8.41..-60.44%. Previously regressed pure full build 256 now -49.47%. Other jobs in same workflow are NOT passing: do not treat entire CI run as successful.
- Physical RX 9060 XT 16 GB/RADV, exact test-only fixture 2e05022279d33863b1085d2ec9f07d213f13c19d on faa125f2. Original 640 timed arms, 20 independent staging verification arms, analytic DXR ray oracle, 32/32 paired wins for each of ten timing gates; correctness and performance PASS. Private evidence CI48044501837/job147409101516, mapping in linux-ci HWRT-CUTOVER-20261208.md. Verify private logs before publishing; do not expose private infrastructure upstream.

## Synthetic Benchmarks
Physical CPU preparation and total BLAS workload (not pure GPU elapsed time). Values in ns, median of block arm medians; percentage is median paired reduction.

| Refits/split | Prep before → after | Paired | Total before → after | Paired |
|---|---:|---:|---:|---:|
| 0/yes | 1967425 → 419225 | -79.14% | 2449000 → 878275 | -64.55% |
| 0/no | 2011275 → 405400 | -79.72% | 2406050 → 774050 | -67.40% |
| 4/yes | 1861675 → 397800 | -78.82% | 2219075 → 727975 | -67.80% |
| 4/no | 1871450 → 391225 | -80.10% | 2233325 → 719525 | -67.97% |
| 8/yes | 1832350 → 361450 | -80.87% | 2074650 → 584150 | -72.51% |

No gameplay, FPS extrapolation or isolated GPU timing speedup claim. PR #1 owns upstream publication only after dependency and exact source review. No old PR reopening, upstream merge or force-push. Preserve both qualified layers and historical evidence.
