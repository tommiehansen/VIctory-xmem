# Live PR changed-path audit — 2026-12-06

Changed filenames fetched directly from upstream PRs, grouped by the exact heads recorded in PERFORMANCE-QUALIFICATION.md. File enumeration is not proof of changed-path execution or profitability. Raw-result and actual fixture activation verification remain separately required.

| PR | Recorded head | Actual changed paths |
|---|---|---|
| #672 | bc5aed05433801018a9f19e3a5f98a309e46cbd2 | `.github/workflows/btd-compute-wait-coverage.yml`; `.github/workflows/compute-wait-recording.yml`; `crates/victory-gpu/src/host/rec.rs`; `crates/victory-gpu/src/host/rec_benchmark_baseline.rs`; `crates/victory-gpu/src/indirect.rs`; `crates/victory-gpu/src/list.rs`; `crates/victory-gpu/src/list/thin.rs` |
| #670 | 276f3409971f54366daba5d1fbd92101571d5da7 | `.github/workflows/btd-early-reject.yml`; `crates/victory-gpu/src/pipeline.rs`; `crates/victory-gpu/src/pipeline/host.rs`; `crates/victory-shader/src/emit/host.rs`; `crates/victory-shader/src/emit/mod.rs` |
| #664 | ef1fd4f05123c1767f7136a55e5c778a48060ab9 | `.github/workflows/btd-position-first.yml`; `crates/victory-gpu/src/pipeline.rs`; `crates/victory-gpu/src/pipeline/host.rs`; `crates/victory-gpu/src/shader_cache.rs`; `crates/victory-shader/src/emit/lower.rs`; `crates/victory-shader/src/emit/mod.rs` |
| #663 | bc6757a004a4ffa114ef2dd75eb9288816713738 | `.github/workflows/btd-mesh-cost-profile.yml`; `crates/victory-gpu/src/draw.rs`; `crates/victory-gpu/src/host.rs`; `crates/victory-gpu/src/host/rtstamps.rs`; `crates/victory-gpu/src/pipeline/host.rs` |
| #662 | dc104d6330671fb8bd94de96183fc4977746b726 | `.github/workflows/prc-texture-stream-compat.yml`; `crates/victory-gpu/src/host.rs`; `crates/victory-gpu/src/list.rs`; `crates/victory-gpu/src/resource.rs`; `crates/victory-gpu/src/texture.rs` |
| #660 | e61fdabe4d2dde49e845274f71c8f39a7e28bb27 | `.github/workflows/btd-mesh-wave64-publish.yml`; `crates/victory-gpu/src/shader_cache.rs`; `crates/victory-shader/src/emit/lower.rs`; `crates/victory-shader/src/emit/mod.rs` |
| #659 | c1ec4ace244832bb8df6b49e97309ca564ab231b | `.github/workflows/btd-bc-band.yml`; `crates/victory-formats/src/texture.rs`; `crates/victory-gpu/src/texture.rs` |
| #657 | c32f9c82935e91e9b3fb5608018044f6aac34b99 | `.github/workflows/btd-direct-twin.yml`; `crates/victory-gpu/src/resource.rs`; `crates/victory-gpu/src/texture.rs` |
| #656 | 5917d4af18b73e1954f88cbfebfe6bdb7bbe1348 | `.github/workflows/btd-mesh-lane-publish.yml`; `crates/victory-gpu/src/shader_cache.rs`; `crates/victory-shader/src/emit/lower.rs`; `crates/victory-shader/src/emit/mod.rs` |
| #655 | dcbc7c9a6b104f146ad86969774caf9530a88b80 | `.github/workflows/btd-linear-texture-stream.yml`; `crates/victory-gpu/src/texture.rs` |
