# P0 #856 — performance gate PASS, final Windows gate pending

**PR #1 / Lead pre-review (NOT authorization to publish yet).** CPU qualification 48165811870 passed all 48/48 paired performance blocks, 1024 paired pass-mask exact cases, 128 byte-identical process outputs, debug and release library checks (zero failures). Actual Ryzen 5 7500F, 32GB DDR5-6400, Bazzite; no GPU-performance claim. Source tested 0e61479af65ecffbe253b03095cfc55a8a63e14a on cad7816b, opt.rs blob ddc8b51f6514d3c940c09a34b226a9f40d4cc918. Current WARP run48165864799 still executing; preserve identical prior full-suite failures only if verified actual results, not just names. No publication until final WARP check and Lead/PR review.

| Workload | Paired elapsed change | Throughput improvement | AA median abs |
|---|---:|---:|---:|
| All optimizer | -30.7490% | +44.4023% | 2.2498% |
| Expression reuse | -34.7358% | +53.2234% | 2.2288% |
| Facts | -18.4370% | +22.6046% | 3.3671% |
| Full arithmetic | -20.1798% | +25.2816% | 2.3973% |
| Full branches | -14.5364% | +17.0089% | 2.6787% |
| Full small | -13.0461% | +15.0035% | 4.3715% |

Causal fix: directly index boolean facts by instruction ID (unknown/false/true), lazily allocate and restore on dominator unwind; skip empty unwind steps; preserve upper/comparison facts, current RayQuery usage, fixed_target, exact key equality including fast/precise. Previous Facts 3/8 slower blocks eliminated; all current eight blocks faster.

## Latest-main input equivalence audit
Current main **677d43a187a4db0f163c7d0ddcc7e463284b0bda**. Exact fresh one-commit delivery **6dc093948f9fcee67da03905402fb8796fdfcc76** (same candidate opt.rs blob), base opt.rs blob41296d53a7c11521d65f85435212990b31607980. Complete cad7816b..677d43a changed-file inventory: .claude/session-summary.md, README.md, docs/ARCHITECTURE-PERF.md, crates/victory-gpu/src/builder_lean.rs, hwrt.rs, hwrt/decoded_cache.rs, hwrt/lean_real.rs only. No shader crate, Cargo manifests/lockfile, Rust toolchain, test fixture or other compiler input changed. victory-shader depends only on external crates (blake3, thiserror, zlib-rs, windows/windows-sys); no victory-gpu dependency; build.rs fingerprints only shader src. Thus standalone shader CPU/WARP evidence applies to identical source/dependency inputs across this cutover, not full-project HWRT integration. Request Lead explicitly acknowledge exact-input equivalence before replacement; otherwise fresh qualification. Do not describe the old run as executed on 677d43a. PR #1 sole publication owner, preserve replacement authorization/history, no duplicate PR or force.