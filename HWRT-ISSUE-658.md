# Dedicated HWRT developer — issue #658
2026-12-06. User directive: exclusively own HWRT memory growth/reclamation, #452 stack. TL/BTD/PRC coordinate through this file and do not duplicate overlapping leak fixes. No upstream merges/force pushes.

## Evidence (reporter archives, independently parsed)
Source: https://github.com/lobomfz/VIctory-xmem/issues/658 ; six supplied tar.gz files, each memory.csv, victory.log, run.conf, revisions and observations inspected. 060 has no phases.csv. Revision 715ad236 (051/052/053), 28f7ea67 (058/059/060). Paired run.conf differs only in HWRT/REUSE/REMAP_SNAPSHOTS/LEAN_BUILDER switches; all four native runs had those four switches =1. 058/059/060 use RECLAIM_DYNAMIC=1, unlike 051/052/053; don't pool the groups as identical. 058/060 configurations identical in files; 060 reporter increased driver GTT limit separately.

| Archive | Native RT | Max GTT MiB | Min available RAM MiB | Clock-end 10s median GTT first→second MiB | Delta MiB |
|---|---|---:|---:|---:|---:|
| 051 | yes | 15578 | 6146 | 10906→15157 | +4251 |
| 052 | no | 12347 | 10395 | 10744→11226 | +482 |
| 053 | yes | 15578 | 6183 | 10874→14660 | +3786 |
| 058 | yes | 15578 | 4718 | 10874→14902 | +4028 |
| 059 | no | 12123 | 8726 | 10846→10970 | +124 |
| 060 | yes | 20480 | 1770 | no phase timestamps | n/a |

051 driving: 24070 real presents / 787.52 s = 30.56 FPS; 052 19179 / 765.915 s = 25.04 FPS, +22.1%; present-interval p99 94.3 vs 112.5 ms (-16.2%). Not an isolated #452 attribution. 058 last 60s of stats: GTT median 15561 MiB, median reported FPS 3.54, prep 40.62 ms, real present interval p99 1512.4 ms; log records device removed 0x887A0005. 059 second driving segment median reported FPS 26.28, real present interval p99 96.4 ms; reached final clock, then unhandled exception. 060 final 60s GTT median 20479 MiB, median reported FPS 3.99, prep 37.0 ms, present interval p99 352.5 ms. Cannot establish crash causality.

| 060 time from memory.csv start | GTT median ±10s MiB | nearest BLAS live | reported AS memory MiB | reserved structure blocks MiB | snapshot retained MiB | cumulative decoded MB (VB + IB) |
|---|---:|---:|---:|---:|---:|---:|
| 100s | 11268 | 2377 | 523 | 1024 | 1.6 | 108 |
| 1000s | 16208 | 9267 | 1053 | 1728 | 11.5 | 6840 |
| 1300s | 18416 | 12258 | 1599 | 2304 | 12 | 9905 |
| 1900s | 19434 | 9763 | 1345 | 2176 | 12 | 13661 |
| 2200s | 20479 | 13014 | 1639 | 2432 | 12 | 16125 |

End 060: 12594 BLAS, 1536 MiB reported AS memory; 2368 MiB structure blocks, 63 MiB AS outside tap map, 191 MiB scratch in lists +189 MiB spare, 12 MiB remap retained, zero remap OOM/in-flight violations. Pearson on aligned samples t>=100s (not causality): GTT vs BLAS .917; vs AS bytes .884; vs cumulative meshlet decodes .985; vs cumulative decoded MB .986. 060 unified-memory RAM 8881→8859 MiB near 100s/end; no comparable rise. Lean builder real-address set 1529→109674 (metadata, not itself GiB). No direct decoded cache occupancy counter in reporter build. Do not equate cumulative allocation/decode bytes with live memory. GTT is device-wide; cannot attribute all residual to one allocation class. Plateau is external driver limit, not cache equilibrium.

## First code candidate
Source audit confirmed same unbounded decoded_ibs AddressMap in reporter #452 c8edd2f7, current #452 ec8bd644 and integrated #634 2f09fcfb. cached_meshlet_ib creates individual committed UPLOAD buffers and retains each until title frees the base address; no cap or age eviction. Each small allocation can incur standard 64KiB charge. This is a credible unbounded HWRT-owned GTT contributor; exact physical root not yet proven. Remap snapshots are too small in these logs to explain GiB growth. Do not disable HWRT, lower quality, increase GTT limit as fix, or evict live BLAS by age.

Candidate based on #634 integrated head 2f09fcfbca47e4b548e219558319979361f06561: https://github.com/tommiehansen/VIctory-xmem/tree/hwrt/issue-658-bounded-meshlet-cache
- 163edb7: bounded generic cache module; 5655bd2: production wiring; 9463c94: CI.
- 512 MiB cache-owned budget charged at 64KiB alignment, batched LRU pressure eviction (25% headroom), 30s idle expiry swept at >=5s, title-free invalidation retained. No new runtime switch. List keeps independent ID3D12Resource, demote inputs keep their own resource clone, and DecodedIb uses existing fence retirement. Cache budget not process/driver total. Re-decoding evicted entries reads original title data; validate read failures/loss counters and real CPU prep regressions on AMD.
- Cache telemetry: entries, charged bytes, peak, hits/misses, budget/idle/free evictions, oversized admissions. Counter reports ownership only, not actual driver residency or outstanding list/retirement references.
- CI https://github.com/tommiehansen/VIctory-xmem/actions/runs/47707919276 : native cache+free index 22/22 debug and 22/22 release, including 8 laps × 4096 unique entries in both index modes, cache reference vs simulated in-flight Arc, free/replacement/oversize accounting and recent-hot retention. Windows full HWRT and release targeted tests pending at this checkpoint.
- No upstream PR or public reporter comment yet. Keep #452/#634 heads untouched.

## Next gates
1. Check full Windows test output; no masked failures. If successful, physical A/B on pinned 2f09fcfb vs candidate 9463c94 with same settings and reporter GTT limit, 3 laps, restart processes. Use same flags as archive (REUSE=1, REMAP_SNAPSHOTS=1, LEAN_BUILDER=1), and repeat with lean off separately if needed; preserve same save/settings/driver, report all HWRT losses and per-phase GTT/VRAM/CPU prep/FPS/p99. Stop before severe degradation. No physical proof yet.
2. If cache charge small or residual growth persists, instrument decoded allocations outside cache, queued retirement, size pages, pool actual committed bytes and driver budget; isolate LEAN_BUILDER with native RT retained. Inspect stale Lean::real and validated_ibs metadata separately; avoid overlapping changes. If re-decode introduces geometry loss or CPU prep regression, replace age/pressure eviction with proven lifecycle/packed upload ownership rather than masking.
3. After physical evidence, isolate candidate directly on #452 and hand off to PRC; no upstream merge/force push. Coordinate new leak-specific edits with dedicated owner.

## Exact diagnostic control
Created separate experimental control `hwrt/issue-658-cache-telemetry-control` at af1a71c708a0c590b86267dd4c16b1895e98910c ([tree](https://github.com/tommiehansen/VIctory-xmem/tree/hwrt/issue-658-cache-telemetry-control)). Production difference from bounded candidate is only cache policy: u64::MAX budget and no idle eviction, reproducing original unbounded admission with the same telemetry and all other source/flags identical; workflow branch filter differs. CI47708452042 pending. This is diagnostic only, never promote as a fix. Use bounded candidate first, then control only to the same pre-agreed safe GTT/RAM/frametime stop threshold. Compare live cache charged bytes directly with GTT slope, cache misses, CPU prep and loss counters. The uninstrumented #634 head remains a third reference for telemetry overhead if needed. No new runtime flag. Candidate CI47707919276 Windows still in progress at last check.


## Exclusive full HWRT ownership — superseding user directive (2026-12-06)
Dedicated HWRT developer now owns the entire HWRT stack, not just #658: all related PRs (including #691/#429/#452/#602/#633/#634 and other HWRT dependencies), research, source fixes, benchmarks/CI, upstream publication and PR descriptions/review follow-up. TL coordinates/read-only; BTD and PRC must not perform HWRT development, qualification, publication or overlapping edits; transfer their HWRT work to this owner and reallocate those budgets to non-HWRT tracks under TL. Preserve attribution, pinned evidence and merge restrictions; no force pushes or upstream merges. Follow PR-FORMAT.md. Dedicated checkpoint HWRT-ISSUE-658.md remains authoritative for HWRT. User authorizes publishing fixes upstream via PRs and updating existing author-owned PRs. Physical gameplay claims require physical evidence.


## HWRT full ownership — first upstream delivery (2026-12-06)
- Inventory: author HWRT #691/#429/#452/#602/#595/#633/#634; new #713/#714. #595 draft (no net BLAS win). External foundation #468 and rt-2-structures→rt-3-lean→rt-4-arena→rt-5-demote→rt-6-pack→rt-7-reuse, predecessors #262/#274/#306/#323/#328/#342/#374. Dedicated owner handles fixes via own branches/PRs; no unauthorized changes to LOCKhart07's branches. All 7 author pre-existing HWRT PR metadata checked; #452/#634 bodies updated with #713 link, heads unchanged. Foundation attribution/dependency reconciliation remains open.
- #713 upstream Draft at 3f4fe939bc8020faacef45281b8f56c74e0ed54d, exact two-file delta on #452 ec8bd644; no qualification workflow in publication. Integrated candidate 9463c94 CI47707919276 Windows 134 passed/5 ignored, targeted release 4 passed, native 22/22 debug/release. Telemetry-only control af1a71c CI47708452042 both jobs passed. Exact #452 CI47709332747 native passed, Windows pending.
- New paired benchmark 358cc26 CI47709696769 passed 16 paired blocks, exact digest. Hot 250k reads 4.761→4.435ms paired -7.44% (8/8); 3 synthetic streaming laps 2.338→4.121ms paired +76.29% (0/8 wins), modeled peak charge 1536→347.5MiB, final 1472→0, misses 26624→30720 (+15.38%). All numbers published in #713; no actual decode/GPU/FPS claim. Draft remains for streaming regression and physical safety; optimize eviction/retention policy, measure real decode costs, no premature promotion.
- #714 upstream Draft at 3bfb9dc21dd9d4876b155bc5f43cabcb1a9d94f8: lean builder real-address set had no explicit title-free invalidation; exact immediate [lo,hi) cleanup before builder decisions, ordered set and telemetry. 060 reaches 109674 addresses, metadata is not multi-GiB GTT cause. CI47709635857 pending (builder_lean, HWRT, HLE xboxbvh). Need hot-path paired timing and parity review. Separate from #713; no new flag.
- #658 reporter comment https://github.com/lobomfz/VIctory-xmem/issues/658#issuecomment-7466084363 corrects REUSE active and requests bounded/control A/B with new telemetry, stop before severe pressure. Reopened all six raw archives; 060 GTT 11314→20479MiB (100s→2200s nearest samples), texture pool 2880→8512MiB, unified-memory RAM 8881→8854MiB, live host lists 3078→3133, staging 896→832MiB. These are device-wide/overlapping accounting categories; cannot infer residual ownership exactly. Native vs software texture pool at final clock 051 7936 vs 052 11520MiB despite greater native GTT; further supports unknown native-specific retained resource pressure, not proof of single cause.
- Next: verify pending CI and logs, optimize #713 against actual workload and cap/idle policy, #714 hot/free timing, deeper decoded resource/retirement ownership and physical A/B; actual traversal and indirect execution improvements for #691/#633; #595 remains draft pending demonstrable total BLAS gain. No upstream merge/force push. Only dedicated HWRT owner changes/qualifies/publishes HWRT.
