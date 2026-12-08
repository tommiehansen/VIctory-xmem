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

## Superseding current-main qualified delivery: #899
Main `677d43a187a4db0f163c7d0ddcc7e463284b0bda` includes Foundation and mandatory 512 MiB Memory; Memory prerequisite verified physical PASS 48168432993. #899 production `9ca32449821b140785dbed254667846be57a3aeb` has identical complete production tree to tested `c913fcea7272aa9a3bf0525d0ead3885059051df`. Windows 48168107453 112 HWRT +5 HLE passed. Exact native fixture `22981f0a51c152dce9860e84cd80339c212eab34` and physical CI 48170987766: correctness PASS and performance PASS, 640 timed arms, 20 independent staging arms, all 10 gates each 32/32 paired wins. Paired prep reductions -79.56..-81.57%, synchronous total BLAS -64.45..-72.82%. Hardwired corrected RADV runtime independently qualified 48167812105, exact binary SHA256 44964792c36d6f8170fa01570ab7edd9b2b5e6f521a4947cb306714f14ef4c91 verified before both arms; no debug/env workaround, no isolated GPU timing claim. PR #1: final review #899 on exact current main; mark ready after verifying source and evidence. #900 remains draft pending physical Build timing and Geometry integration. Private evidence in HWRT-INTEGRATED-FOUNDATION-20261208.md, do not expose private CI links upstream. No duplicate PR.
