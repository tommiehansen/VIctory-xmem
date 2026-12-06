# Archived PR descriptions — 2026-12-06

These are the original descriptions before the maintainer-facing consolidation. Historical benchmarks retain their original scope, revisions, and limitations.

# PR #655 — perf(texture): stream proven tight linear uploads directly into staging

## Why
The watched texture refresh path materializes an intermediate CPU snapshot and detiles it even when the guest layout is already identical to the final upload footprint. Avoiding that redundant work reduces CPU preparation time without changing the GPU upload.

## What
Opt-in `VICTORY_LINEAR_TEXTURE_STREAM=1` admits only tightly packed single-mip, single-layer, single-sample 2D linear textures with exactly matching row pitch, zero footprint offset and checked byte extent. Copy directly into mapped staging and preserve the existing dirty flags and GPU copy. Guarded/aliased and unsupported layouts retain their original path.

## Benchmark
Windows D3D12 WARP, eight alternating ABBA/BAAB blocks per size, four arms/block, 96/96 byte-exact actual texture uploads/readbacks. Median per-arm preparation times and median paired block reduction:

| Size | Before | After | Paired reduction | Prep wins |
|---|---:|---:|---:|---:|
| 64x64 | 8.90 us | 2.30 us | 74.45% | 8/8 |
| 256x256 | 35.75 us | 8.50 us | 76.38% | 8/8 |
| 1024x1024 | 420.45 us | 159.95 us | 58.22% | 8/8 |

Paired end-to-end reductions: 1.42%, 6.87%, 12.74% (5/8, 7/8, 6/8 wins). Small case median absolute totals 415.05 vs 421.40 us; timing is noisy. Larger case medians 512.10 vs 469.65 us and 1676.85 vs 1483.60 us. No physical GPU or gameplay FPS claim.

## Why merge
Eliminates a redundant CPU snapshot and conversion on a narrowly proven layout, preserves existing fallback and dirty tracking, and leaves default behavior unchanged.

## Validation
[CI 47589934748](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47589934748): actual texture upload and GPU readback exact; cargo check --locked -p victory-gpu --all-targets passed. [Raw CSV/log](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47589934748/artifacts/15962845409). Earlier buffer-readback fixture [47589319395](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47589319395) independently passed 96 exact arms. This exercises the admission helper and copy mechanism, not full title activation.

## Compatibility and dependencies
Independent of other optimization PRs; base 8c4e663, default off. Physical title activation, alias stress and full-scene timing remain validation gates. Not zero-copy into VRAM.

---

# PR #631 — docs: troubleshoot infinite story loading in Arch Distrobox

Refs #619 and potentially #525.

The reporter of #619 confirmed that missing audio libraries in a minimal Arch Distrobox prevented winepulse.drv from loading and caused an infinite story loading screen. Installing the listed packages restored gameplay.

Document the exact working package list, where to install it, and how to retain Wine diagnostics. Do not treat every loading hang as an audio issue.

Documentation only; no runtime change. Evidence is the reporter's confirmed retest in #619, not an independent hardware test.

AI-assisted: yes.

---

# PR #620 — run: make the per-session swap limit configurable

Addresses the configurable MemorySwapMax request in #451, not the underlying APU GPU-memory pressure.

- Add SWAP_MAX_MB in MiB to run.conf and CLI overrides, default 2048 (same as the existing 2G). Zero disables swap for the scope.
- Validate the input before launching, and use the same validated value for the Proton and system Wine scopes.
- Leave MemoryMax, the GPU guard, and all residency policies unchanged.
- Document the setting; increasing it does not add RAM or GPU memory and can make the game slower.

Example: `./run.sh play SWAP_MAX_MB=6144`.

### Verification
[CI](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47563513273) passed: shell syntax, default/zero/custom/invalid values, both launcher paths, and systemd unit verification. No gameplay or APU fix is claimed.

AI-assisted: yes.

---

# PR #618 — perf: defer immutable geometry generation uploads to first submitted reader

## Change
Explicit immutable owner generations, allocation/alias invalidation and fence-held leases. Publish no longer submits or waits: the first submitted reader records one upload and transition in HostList::prelude; subsequent readers reuse the immutable resource. Keep upload and destination alive through fence retirement. Abandoned and reverse-recorded lists are covered.

## Evidence
[CI 47561238096](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47561238096) Quick and Standard passed exact GPU readback, lifecycle and actual copy counts. Standard 32/32 paired blocks faster; median paired wall-time changes for 64 KiB/1 MiB and 4/16 reads per generation: −33.20%, −41.48%, −36.62%, −46.60%. Uploads reduced 16→4/1. This compares repeated explicit uploads, not the existing title streaming cache; no title FPS claim.

## Remaining gate
Production command-list prelude is integrated, but an actual title streaming owner must be identified and lifecycle-proven before activation. Existing mutable Shadow path unchanged. Compare against production caching before claiming real savings. Draft for review, no default activation.

**Upstream synchronization:** 13c5f7c8 merges current upstream a5c6484f without changing the five-file candidate diff. Mergeable confirmed. Fresh [CI 47562191998](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47562191998) passed both jobs. Standard median paired wall-time changes: −33.56%, −40.28%, −36.57%, −46.18%; all 32 paired blocks improved (independent recalculation).

### Existing Shadow-cache comparison (2026-12-05)
[f55d377 / CI 47568554198](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47568554198): exact GPU readback, 16 reads per arm, write-watched production Shadow refreshes and uploads, fence wait included. Both arms upload identical bytes. Median paired wall-time changes (positive is slower):

| Size / reads per generation | Quick | Standard | Standard wins |
|---|---:|---:|---:|
| 64 KiB / 1 | +70.96% | +64.83% | 0/8 |
| 64 KiB / 4 | +18.59% | +20.78% | 0/8 |
| 64 KiB / 16 | -0.15% | +3.03% | 2/8 |
| 1 MiB / 1 | +7.44% | -0.10% | 5/8 |
| 1 MiB / 4 | +3.47% | +0.61% | 4/8 |
| 1 MiB / 16 | -0.18% | +0.74% | 3/8 |

Both actual Rust tests passed (288 exact timed samples across Quick/Standard); CI log-count gate failed on the prefixed first line, corrected in 2bbf09d ([fresh CI](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47569273124)). This comparison supersedes the repeated-upload fixture as the more representative baseline. No meaningful net gain demonstrated. Keep draft; park this mechanism until a proven title ownership path can avoid material work that the existing cache does not already avoid.

---

# PR #610 — fix(setup): recognize distro WIDL tools and explain missing dependencies

Refs #479, #208 and #388.

- Match the pinned vkd3d-proton Meson logic: accept widl, widl-stable or x86_64-w64-mingw32-widl rather than requiring an unnecessary symlink.
- Distinguish missing pkg-config modules from installed versions that fail the minimum requirement.
- Document the Debian/Ubuntu package names, LLVM binary directory and Rust setup; correct the Mesa development-package suggestions.
- Add a shell regression test for all three WIDL names, missing WIDL, old Wayland protocols and missing XCB modules.

Both [CI jobs](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47549403786) passed: shell regression tests and installation/command discovery of the documented packages on Ubuntu 24.04, including the LLVM bin directory. The initial package check found the LLVM aliases were outside PATH, which the updated instructions cover. This does not lower Mesa's minimum requirements or claim that all dependencies are available on every older distro.

AI-assisted: yes.

---

# PR #609 — fix(vkd3d): build with older MinGW PathCch headers

Fixes #453.

The current pinned vkd3d-proton revision (`71cae091`) uses `PATHCCH_NONE` four times in `platform.c`. Some older MinGW headers declare PathCchCombineEx but not this constant, causing the reported build failure.

Use zero flags at those four calls, equivalent to PATHCCH_NONE (0). No change to path handling, dependency versions, or runtime settings. The existing patch stamp makes setup reapply the updated patch.

Thanks to the reporter for identifying the missing constant.

Verification:
- [x] Full production patch applies to pinned vkd3d-proton (`71cae091`).
- [x] Ubuntu 24.04 / MinGW 11.0.1 reproduces the missing PATHCCH_NONE symbol before the patch; all four extracted call sites compile with `-Werror` after the patch.
- [x] Verified no other change to platform.c.

[Passing CI](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47549307308). The full vkd3d build and reporter's machine have not been retested.

AI-assisted: yes.

---

# PR #608 — perf(gpu): prototype event-driven resident shadow dirty queue

## Scope
Opt-in `VICTORY_EVENT_DIRTY_SHADOWS=1` (default off). Use the existing dirty-range publication lock to enqueue weak shadow owners once per dirty generation; drain only pending shadows, preserving the existing upload, staging and fence lifetime path. No new residency policy; no migration or readback elimination claimed.

## Validation
Head `d916b93d5d4fc9875c2fe6f1f41547d525b73d17`, [CI 47546793728](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47546793728): concurrent generation oracle, paired CPU benchmark and all-target compile passed. Eight paired blocks per workload.

| Total/dirty buffers | Median paired change |
|---|---:|
| 64/1 | -60.0% (8/8) |
| 1024/1 | -96.9% (8/8) |
| 8192/1 | -99.7% (8/8) |
| 64/16 | +23.2% |
| 1024/256 | +7.3% |
| 8192/2048 | +6.2% |
| 64/64 | +36.3% |
| 1024/1024 | +34.3% |
| 8192/8192 | +32.6% |

These are CPU model timings using the same queue helpers, not full production upload or frame times. Baseline model uses Arc traversal, candidate model omits final ordering sort. Dense regressions are real in the model. Draft blocker: adaptive sparse/dense admission and representative actual upload scheduling, with independent bytes/waits/output verification; no default enablement. Follow-on work: streamed immutable generation/alias/fence integration and elimination of redundant refresh/migration.

### Adaptive sparse/dense admission and actual upload audit — 2026-12-05
Head [fe17d1f](https://github.com/tommiehansen/VIctory-xmem/commit/fe17d1f361d4a45e93b27ef8f0552897917d5ed4) caps pending weak entries at max(4, registry size / 8), switches to a full scan for dense epochs, and resets admission before draining so writes racing the scan remain visible. Non-opt-in path remains the original scan. The benchmark now uses actual two-sided shadows, weak registry traversal, ordered dirty drains, upload preludes and synchronous fence completion, exact GPU buffer readback, 64/256/1024 buffers with sparse/quarter/dense changes, and four successive submissions per sample. [CI 47549087814](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47549087814) is in progress; the earlier model results are not evidence of this revision's net upload benefit.

### Attribution and scope
Independently implemented XMEM dirty-queue/admission logic, inspired by CNF/Larp's explicit resource-generation and write lifecycle design by gamingwithhomie ([source revision 85b5b41](https://github.com/gamingwithhomie/larp/commit/85b5b41a99d7685823ce43854b5f524f3109f536), [finals.rs](https://github.com/gamingwithhomie/larp/blob/85b5b41a99d7685823ce43854b5f524f3109f536/crates/larp-gpu/src/finals.rs), [streamed.rs](https://github.com/gamingwithhomie/larp/blob/85b5b41a99d7685823ce43854b5f524f3109f536/crates/larp-gpu/src/streamed.rs), [bufobj.rs](https://github.com/gamingwithhomie/larp/blob/85b5b41a99d7685823ce43854b5f524f3109f536/crates/larp-gpu/src/bufobj.rs)). No CNF source or assets copied. This change retains XMEM's existing Shadow and upload infrastructure; it does not yet infer final placement, skip write-watch, or eliminate migrations. Those require lifecycle proof, write/alias invalidation and independent differential verification; coordinate with #368 and #596 rather than replacing their changes.

### Completed production-path synthetic WARP benchmark (fe17d1f)
[CI 47549087814](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47549087814) passed the generation tests, 288 exact upload samples, and diagnostic all-target check. Each sample contains four fenced submissions; table shows median of per-block A/B means in ms and median paired change (negative is faster).

| Buffers/active | Baseline ms | Adaptive ms | Paired change | Wins/8 |
|---:|---:|---:|---:|---:|
| 64/1 | 0.4167 | 0.39935 | -2.94% | 6 |
| 64/16 | 0.63935 | 0.6424 | +0.72% | 3 |
| 64/64 | 0.8625 | 0.880975 | +2.85% | 3 |
| 256/1 | 0.408225 | 0.405925 | +1.46% | 3 |
| 256/64 | 0.9307 | 0.923125 | -0.80% | 4 |
| 256/256 | 1.88805 | 1.92035 | +1.16% | 4 |
| 1024/1 | 0.5002 | 0.430375 | -15.53% | 8 |
| 1024/256 | 2.200775 | 2.1681 | -0.99% | 5 |
| 1024/1024 | 6.847175 | 6.8302 | +0.37% | 4 |

Large sparse workload wins; dense effects are now small on this different, end-to-end software workload, not a directly matched comparison against the earlier non-adaptive model. No real-game FPS inference. Follow-up [cfc4b93](https://github.com/tommiehansen/VIctory-xmem/commit/cfc4b932a6cf0beddbc656479905327bb3b800aa) preserves registry insertion order rather than allocation ID (concurrent construction may reorder registration), [CI 47549854007](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47549854007) running. Keep draft until latest revision and representative benefit/ordering gates verified.

### Ordering follow-up — current head cfc4b93
[CI 47549854007](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47549854007) passed the concurrent-generation oracle, adaptive dense-transition oracle, 288 exact production upload samples (8 ABBA/BAAB blocks per workload), and diagnostic all-target check.

| Buffers/active | Baseline ms | Adaptive ms | Paired median change | Wins/8 |
|---:|---:|---:|---:|---:|
| 64/1 | 0.8523 | 0.8232 | −2.94% | 6 |
| 64/16 | 1.2522 | 1.2420 | −0.74% | 4 |
| 64/64 | 1.7009 | 1.6862 | +0.79% | 3 |
| 256/1 | 0.8648 | 0.8383 | −3.50% | 6 |
| 256/64 | 1.6619 | 1.6447 | −0.95% | 5 |
| 256/256 | 3.0824 | 3.0990 | +2.20% | 2 |
| 1024/1 | 0.9086 | 0.8413 | −7.57% | 7 |
| 1024/256 | 3.1895 | 3.1570 | −0.47% | 4 |
| 1024/1024 | 9.2404 | 9.4511 | +2.02% | 2 |

The large sparse benefit repeats, with about 0.067 ms saved across four fenced submissions in this fixture. Small dense net regressions remain (up to 2.2% paired); the older CPU-only non-adaptive model still exhibits substantial dense overhead and is not equivalent to this adaptive production upload test. Ready for review as an opt-in experimental path, not a recommendation to enable by default. Larger production registries, native AMD timing, immutable ownership/migration elimination and actual gameplay impact remain unverified. No FPS claim.


### Independent RDNA4 gameplay follow-up
[fsrajner, RX 9070 XT](https://github.com/lobomfz/VIctory-xmem/pull/608#issuecomment-7444535802): matched intro snapshot, two interleaved repetitions, 4K FSR Quality, HWRT, FG off. Baseline 40/42 ms per frame vs enabled 42/41 ms; slow windows 22/36 vs 28/36; long frames 262/249 vs 268/270. No errors, no demonstrated gain in this GPU-bound scene; potential regression/noise requires further repetitions. Keep opt-in, no default enablement.

---

# PR #602 — perf(hwrt): avoid temporary layout allocations during refits

## Scope and stack
Depends on #429 (`b07015e`); review only the incremental geometry changes on top of that commit, not inherited HWRT changes. Preserve #429 → #452 ordering; compatibility with #452 must be checked before merging. Do not merge independently of the HWRT foundation and #429; preserve #452 ordering.

Compact full builds retain Vec storage; updatable layouts share Arc<Vec> and compare normalized geometry keys. No geometry semantics or quality changes intended.

## Current head `8941adb`
[Native CI 47536751725](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47536751725) passed correctness, all-targets and 160 ABBA/BAAB benchmark blocks. CPU layout microbenchmark, not GPU BLAS time or gameplay FPS. Median paired changes:

| Geometries | Refit | Full compact build | Mixed 0% refit | Mixed 25% | Mixed 75% | Mixed 100% |
|---:|---:|---:|---:|---:|---:|---:|
| 8 | -69.1% | +1.9% | +8.9% | -24.5% | -58.7% | -68.8% |
| 64 | -55.0% | +2.1% | +14.7% | -21.8% | -47.0% | -54.6% |
| 256 | -58.8% | -5.6% | +5.6% | -28.8% | -54.1% | -59.4% |

Earlier ~28% compact-build regression is no longer observed, but build-only mixed workloads still regress when creating updatable layouts; retain draft and investigate deferred sharing. All eight blocks improved in every 25–100% refit case. Physical AMD/gameplay performance and stack compatibility not yet established.

### Follow-up `2a002f1`
Replaced Arc-based layout storage with the original Vec allocation on all full builds. In-place refits compare normalized geometry keys directly and retain the existing layout without cloning; out-of-place refits copy the layout once. New mixed benchmark models 25% out-of-place refits. [CI 47538596673](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47538596673): exact layout/refit tests passed; paired cost and all-targets subsequently passed (see below). Earlier table remains historical and is not evidence for the new head.

### Completed native validation — `2a002f1`

[CI 47538596673](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47538596673) passed exact tests and all-targets checks. Median paired changes across eight ABBA/BAAB blocks per row (CPU layout microbenchmark, not GPU build time):

| Geometries | Refit | Full build | Mixed 0% | Mixed 25% | Mixed 75% | Mixed 100% |
|---:|---:|---:|---:|---:|---:|---:|
| 1 | -79.7% | -2.5% | — | — | — | — |
| 8 | -67.8% | -1.0% | +0.8% | -22.0% | -45.9% | -53.4% |
| 64 | -43.4% | +3.2% | +0.8% | -18.2% | -34.0% | -37.6% |
| 256 | -52.0% | -0.4% | -1.9% | -26.9% | -43.8% | -49.3% |

All 32 isolated refit blocks and 72 mixed refit-containing blocks improved. The previous material build-only regression is not reproduced; small build-only differences remain inconclusive on eight blocks. Both #602 and #452 change `hwrt.rs` relative to #429; combined-stack compatibility was the remaining readiness gate; see the completed validation below.

### Combined #452 stack validation — passed

[Native CI 47540461759](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47540461759) at `fcf944a` (exact geometry change replay on #452 `4bd7270`): layout/refit tests, 12 remap tests (one ignored), 18 freed tests, live BLAS remap test, both paired benchmarks and all-targets compilation passed. Median paired CPU layout changes:

| Geometries | Refit | Full build | Mixed 0% | Mixed 25% | Mixed 75% | Mixed 100% |
|---:|---:|---:|---:|---:|---:|---:|
| 1 | -76.3% | +2.8% | — | — | — | — |
| 8 | -71.7% | +1.1% | +0.9% | -25.4% | -53.6% | -62.0% |
| 64 | -55.9% | +2.9% | -6.7% | -27.4% | -43.6% | -47.6% |
| 256 | -59.7% | -3.9% | +0.9% | -27.1% | -48.6% | -54.6% |

All 104 refit-containing paired blocks improved. Small full-build overhead at n=1/8 is repeatable in this combined fixture but limited to +2.8%/+1.1%; no material mixed-build regression. Ready for review on CPU preparation evidence, not a GPU/actual FPS claim. Keep the prerequisite order and recheck when foundation lands. No changes to #429/#452.

---

# PR #601 — perf(gpu): resolve eligible copied compute texture records at bind time

## Scope

Experimental opt-in `VICTORY_RECORD_RESOLVED=1`, default off. Resolve one statically known compute texture SRV in a copied descriptor table, using the existing canonical key lookup and resource readiness path. Dynamic/indexed, changed, unready, unavailable or exhausted records use the original shader lookup. Canonical slot and snapshot table leases are kept until the recording's last submission lands. The candidate reserves a fence-held 16 MiB subarena within the existing 64 MiB aside arena when enabled.

This is bind-time resolution for the eligible copied-table case, not a general submission snapshot or a direct-index table replacement. No HWRT stack dependency.

## Pinned evidence

| Evidence | Revision | Result |
| --- | --- | --- |
| Synthetic Standard slot lookup, 16 steps, mixed divergent | `16323cf` | 59.321 → 19.220 ms, WARP |
| Synthetic snapshot CPU prep, 256 KiB | `16323cf` | 0.519–0.613 ms |
| Actual translated shader, original/updated/unknown generation, baseline/resolved/fallback | `6d64f21` | 9/9 exact WARP outputs |
| Shader lowering, key validation, GPU crate compile | `6d64f21` | Pass |
| Fence-held table pool and exhaustion fallback | `bb6b9c3` | [Current CI](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47536982279) |

[Synthetic Standard](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47530656944) · [Native shader CI](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47535701868). Synthetic bulk table construction is **not** the production path's net cost or a physical GPU measurement.

Draft for external testing. Production draw binding activation, end-to-end net CPU/GPU cost, real late updates and resource lifetime under concurrent submissions still need measurement. No FPS claim; no merge recommendation until correctness/benefit are established. Warm shader cache when switching modes.

### Current head — lifetime repair verified

[CI 47536982279](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47536982279), `bb6b9c3`: original structural assertion, 9 exact WARP shader output arms, record-key oracle, fence-held range allocator exhaustion/coalescing test and GPU crate all-targets compilation all passed. Physical hardware skipped. Host binding activation and net production costs remain open; the draft is not awaiting physical AMD evidence alone.

### Production snapshot reuse — `20f151b`

Reuse the already pinned descriptor table and canonical slot for matching read-only, non-indexed table scans in the same list epoch. Otherwise retain the original copy/lookup path. Diagnostics count actual recorded root-constant bindings and host `record_tables` time (not GPU execution).

[CI 47543359927](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47543359927): lowering/fallback, 9 exact WARP shader output arms, record-key oracle, fence-held allocator test and GPU all-targets compilation passed. Physical SM6.6 device unavailable. Still need actual title binding coverage, concurrent submission/later updates and paired net production costs.

[Six-method Quick/Standard comparison](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47542038788): snapshot won all 96 paired blocks against carried lookup; Standard mixed divergent 16-step median paired improvement 62.9%. This is isolated WARP evidence, not gameplay FPS. Generic canonical hints regressed divergent mixed-key cases and are not being enabled.

**Prepared-table expansion:** production lowering and draw binding now support up to four distinct static texture records from one fence-held table snapshot, preserving fallback for unresolved/dynamic cases. Single-record reuse rechecks copied words; fresh captured tables cannot reuse stale scan offsets. Cache identity v2. Two-texture WARP oracle added, CI [47562474906](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47562474906) pending. This does not yet establish native hardware timing, dynamic index/direct CBV support, or net draw cost.

### Four-record reuse validation (766cd787)
[CI 47563663535](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47563663535): all 18 single-/two-texture WARP cases exact, including late updates and unknown-generation fallback, plus snapshot allocator and key checks. Production net bind/dispatch cost still needs representative comparison; keep draft.

### Canonical slot lifetime and allocation follow-up
`d51fac9`: exclude concurrent rest/reclaim while a lease is acquired; failed acquisition no longer modifies BUSY; avoid common-path request/capture allocations and reject ambiguous table entries. [CI 47567185441](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47567185441): 18 exact WARP outputs, concurrent atomic refcount test, allocator, table reuse and production compilation passed. `c564f11` additionally rechecks the key under exclusion and pins remirror; [fresh CI 47567632219](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47567632219) pending. Atomic correctness tests are not full concurrent GPU-resource lifetime or net draw timing. Keep draft until representative production binder net benefit is established.

### Production binder follow-up
[c564f11 CI](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47567632219) passed all 18 exact shader outputs, atomic leases, key, allocator, reuse and production compilation. `e4fa3e7` adds an actual State::bind + Dispatch fixture with 1–4 textures and stable/late updates, GPU output checked after the fence. [ABI/compile CI](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47569351888) pending. Full test requires the title's patched AMD RADV/vkd3d UM environment, not WARP. On that environment, pin this commit and build the release diagnostics victory-gpu lib test. Execute `resolved_records_production_binder --ignored --nocapture --test-threads=1` in separate processes with `VICTORY_RECORD_PLACES=1` and `VICTORY_RECORD_RESOLVED=0/1`, four Quick or eight Standard ABBA/BAAB blocks. Retain all `RESOLVED_BIND_EXACT` rows, adapter/driver and revision. No actual binder timing or GPU-resource lifetime result yet.

**2026-12-05:** ABI/compile [CI 47569351888](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47569351888) passed. Pinned external runner with exact gates and ABBA/BAAB logs: [amd-production-gates.sh](https://github.com/tommiehansen/VIctory-xmem/blob/tracking/phases-8-10/validation/amd-production-gates.sh). Requires patched AMD environment; not executed here. No new hosted substitute benchmark.

### Current upstream reconciliation — 1f3f689 (2026-12-05)

Static binder reconciliation preserves the newer upstream resource tests. Exact WARP single/two-texture shader output, record keys, held ranges, lease/reclaim exclusion, late updates/cache identity, static fixture ABI, and production compile passed. The actual patched-AMD UM production binder test is compiled, not executed; activation/lifetime/net timing on that path remain open. No draft promotion yet. [CI](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47577257669).

Current merge base: `8c4e663`. GitHub reports mergeable/clean. [Unchanged upstream Windows control](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47577277910) reproduces the existing descriptor PSO failure. No force-push or upstream merge.

---

# PR #599 — perf(gpu): parallelize translation of eligible large thin command lists

## Scope

Opt-in `VICTORY_THIN_SPLIT=1`. Split only queued, closed, eligible large recordings (at least 32 chunks), preserving ordered state checkpoints and refusing unsupported commands, including indirect/compute, copies and uploads. Smaller or unsupported lists follow the existing path.

## Pinned native benchmark

Candidate and disabled baseline: `6f1d0d36b4342e3294b1940ffa7a82e53b508641`, same binary, flag 0 vs 1. Windows WARP, four ABBA/BAAB blocks, 8 measured repetitions per arm within each trial, 4 workers. Exact thin-list job: [145692035029](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47525827524/job/145692035029), artifact `thin-split-evidence`.

4096 draw workload, median across 8 trial medians per arm:

| Metric | Baseline | Enabled | Change |
|---|---:|---:|---:|
| Translation total | 2.287 ms | 1.838 ms | -19.6% |
| Translation tail | 1.945 ms | 0.767 ms | -60.6% |
| Submit | 75.412 ms | 72.193 ms | -4.3% |

All four paired blocks improve translation; 10 splits per enabled large trial and exact pixel oracle. Smaller lists do not show a reliable benefit and are conservatively gated. WARP submission times are not physical GPU timing or gameplay FPS. Further title traces, concurrency and hardware testing remain useful; ready for review as an opt-in, gated implementation.

## Production eligibility census
Head `a494f84` adds independent opt-in `VICTORY_THIN_SPLIT_CENSUS=1` counters for closed graphics lists, compatible lists, large lists, queued eligible lists and actual splits. The census works with splitting disabled; it does not assert gameplay frequency. [Current native verification (passed)](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47536772033). Pinned timing above applies to the earlier head; additional mixed-state and title replay coverage is still required.

### Current head `4e6dfd6`
Native checkpoint tests 2/2; WARP exact pixel oracle passes at 256, 1500 and 4096 draws. At 4096 draws, 10 splits, 1.840 ms total translation, 0.756 ms tail, 77.858 ms submit (8 measured samples; enabled-only run, not a paired comparison). At 256 draws, no split; at 1500, two splits. All-target diagnostic build passed. Previous paired results above remain pinned to the original implementation; census is opt-in. Actual title eligibility and AMD gameplay FPS are not established.

### Independent RDNA4 gameplay follow-up
[fsrajner, RX 9070 XT](https://github.com/lobomfz/VIctory-xmem/pull/599#issuecomment-7444535346): matched intro snapshot, two interleaved repetitions, 4K FSR Quality, HWRT, FG off. Baseline 40/42 ms per frame vs enabled 40/41 ms; worst 5 s window 50.1/59.7 vs 46.5/49.3 ms. No errors. Average improvement within noise, not native-resolution evidence. Keep opt-in; promising tail behavior requires further repetitions/CPU-bound scenes.

---

# PR #595 — perf(hwrt): decode eligible quant24 vertex snapshots on GPU

## Scope

Experimental opt-in `VICTORY_HW_RT_QUANT24_GPU=1`. Reuses the existing sanitize pipeline and fence-tracked work leases to decode non-widened quant24 geometry on the GPU. The CPU still snapshots the exact title bytes at the original read point, so this is not a GPU-direct guest-memory read optimization. Small, unaligned, widened or unavailable inputs retain the CPU path.

The production decoder and native parity fixture share one HLSL kernel. NaN classification, axis permutations, original conservative demotion exclusions and fallback are retained. The isolated candidate includes byte-exact WARP tests.

## Evidence

[Native parity CI](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47527297744) at `6f71dae`: exact GPU decoder fixture passed, CPU quant24 tests passed, all-targets cargo check passed. WARP is software execution, not physical AMD performance evidence. No gameplay FPS or net BLAS build speedup is claimed. Actual activation, GPU timing, FMA/subnormal parity on GFX11/GFX12, lifetime and cumulative stack checks remain required.

### Latest pinned validation

[Windows native CI](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47529024322), candidate `4b1733b8c2d3a4440e9b9f661cbb1787ec04b179`: exact WARP parity, both CPU quant24 tests and all-targets checks passed. This is correctness evidence only; no measured production activation or timing improvement yet. Remains draft for external testing.

## Dependencies

**Draft; do not merge independently.** Current HWRT replacement foundation `621120b` and #429 `b07015e`; #452 compatibility remains to be tested. [Isolated change](https://github.com/tommiehansen/VIctory-xmem/compare/b07015e...4b1733b8c2d3a4440e9b9f661cbb1787ec04b179). Main-based diff includes unmerged prerequisites. Strip those when the foundation lands.

### Follow-up `c726fd6`
Read the header and packed vertex bytes directly into private mapped list scratch at the same read point, avoiding two temporary Vec allocations and copies. Failed reads leave unused scratch and return to the existing CPU fallback. New exact WARP parity fixture uses 257 vertices and 24 paired mapped-read blocks at 2 KiB, 64 KiB and 1 MiB. [CI 47538902255](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47538902255) passed (see below). Earlier parity is pinned to 4b1733b; no new performance claim. Preserve stack dependencies.

### Completed mapped-scratch validation — `c726fd6`

[CI 47538902255](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47538902255) passed exact 257-vertex WARP parity and all 24 paired mapped-read blocks. Median of per-block A/B means and paired median change:

| Input | Baseline | Mapped scratch | Paired change |
|---:|---:|---:|---:|
| 2 KiB | 6.4 µs | 2.4 µs | -63.0% |
| 64 KiB | 193.925 µs | 74.5 µs | -61.6% |
| 1 MiB | 3.733 ms | 1.582 ms | -59.0% |

This measures the isolated CPU snapshot copy, not end-to-end GPU decode + BLAS execution. Actual production BLAS activation, net cost, and cumulative stack compatibility remain concrete blockers; no physical AMD/FPS claim.

### Combined-stack verification (2026-12-05)
Audit revision `8e3a40a13e21b9d8086fe63a774ccdec69dd40aa` combines #429, #452, #602 and #595. [CI 47543601838](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47543601838) passed 34 CPU tests, exact WARP decoder execution and all-target compilation. This validates the tested stack, not end-to-end BLAS performance. Retain draft until representative net preparation/build cost is established.

### End-to-end BLAS audit — 2026-12-05
[Audit revision 5c73b86](https://github.com/tommiehansen/VIctory-xmem/commit/5c73b868c16d826a5e66b980c78e5d3281dbf3c4) extends the validated combined stack with paired production `execute_blas_batch` / synchronous submission timings, eight geometries (including small CPU fallback), 0/4/8 refits, activation and build/refit counter assertions, and independent analytic ray-query hit/miss/primitive/distance verification. [CI 47548814056](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47548814056) is in progress. Explicit DXR capability skip is not performance evidence. No repeated decoder-only validation or modifications to #429/#452/#602. Retain draft pending actual representative results.

[CI 47548814056](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47548814056) compiled the full release test but the native process exited with STATUS_INTEGER_DIVIDE_BY_ZERO (0xc0000094) before reporting any timing or oracle result. No benchmark claim. Audit revision [7d09f47](https://github.com/tommiehansen/VIctory-xmem/commit/7d09f47a73287b907fa633fe67b702edf9b5f8c4) adds stage diagnostics around host/manager initialization, empty TLAS, batch recording/execution and oracle. [CI 47549794652](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47549794652) running; root cause remains unconfirmed.
### Mixed BLAS benchmark diagnosis
[Diagnostic run](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47549794652) localized the integer divide-by-zero to initial empty-TLAS construction before Quant24 decoding. [Isolated test head](https://github.com/tommiehansen/VIctory-xmem/commit/3b449bf958c3748bd9be0813891e700ff103abec) compares original zero-instance TLAS with a test-only valid mask-zero BLAS sentinel and requires exact empty-scene 24-ray correctness plus all 96 paired BLAS measurements. [CI](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47551107994) pending. No production workaround, no waived failure, no net timing claim.

### Indirect signature isolation
[Independent WARP reproduction](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47554602083) isolates the initialization failure: dispatch-only, constant+dispatch and SRV+dispatch pass; SRV+constant+dispatch fails E_INVALIDARG at both 24- and 32-byte stride; constant+SRV+dispatch succeeds. The audit stack now changes the signature and both packed writers together (`8c365b9`), preserving the full manager initialization and exact 24-ray/96-sample gates. [New CI](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47559915336). No net BLAS result yet; original zero-instance TLAS crash remains a separate issue.

### Production BLAS follow-up (2026-12-05)
[CI 47559915336](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47559915336): masked empty TLAS + reordered indirect signature, 96 exact measurements with ray-query oracle. Median paired CPU prep reductions 90.60%, 89.68%, 89.38%; total time regressions +0.41%, +0.91%, +1.63% (full/half-refit/all-refit). No net speedup claim. Original zero-instance TLAS still fails. [CI 47561328086](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47561328086) evaluates 4096/16384 vertex admission cutoffs, retains the original negative control; audit branch only, not a production default change.

**Admission follow-up:** 16384 cutoff failed exact mixed CPU/GPU BLAS oracle (instance 2 ray 0 missed, expected hit) in CI 47561328086. Keep draft; no threshold selected or production defaults changed. Original empty TLAS remains broken. 4096 arm pending at this checkpoint.

### Mixed CPU/GPU staging follow-up (2026-12-05)
[CI 47564079355](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47564079355): 16384 cutoff passed all 96 normal exact arms; diagnostic job passed 12 exact BLAS arms and 30 CPU staging readback assertions. Earlier oracle miss not reproduced; root cause remains unproven. Standard median paired CPU preparation reductions 55.90%, 56.85%, 54.86%, but total time regressions +0.74%, +1.51%, +0.34% (0/4/8 refits; 7/24 total wins). Diagnostic timing excluded. Original zero-instance TLAS still fails. 4096 pending; no threshold promotion.

**4096 cutoff follow-up:** job 145811755992 in CI 47564079355 was canceled, not passed. A rerun was requested. Original zero-instance TLAS still reproduces `STATUS_INTEGER_DIVIDE_BY_ZERO` during ExecuteCommandLists (prebuild result 16, scratch 24 bytes). The masked sentinel is audit-only. No production TLAS fix or net benefit claimed.

### PRC isolated oracle diagnosis
[CI 47564079355](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47564079355) 4096-cutoff rerun was canceled after ~36 min stalled at `oracle_begin` (GPU=true, 4 refits, block 3), after BLAS submission had completed. The zero-instance TLAS control still fails before Quant24 on WARP. [Diagnostic 21ac5e2](https://github.com/tommiehansen/VIctory-xmem/commit/21ac5e293c16f95262227ae69a32a008f5608580) isolates the four-refit workload in fresh processes and separates synchronized TLAS construction from the exact ray query in a diagnostic-only arm, retaining the original unsplit control and independent output oracle. [CI 47575159839](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47575159839) has a bounded execution timeout. No production fix or net benefit inferred; remains draft and default off.

### PRC follow-up (2026-12-05)

Corrected pinned [diagnostic CI 47575975359](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47575975359) passes both isolated split/unsplit ray oracle runs, 4096 vertices, four refits, eight paired blocks each. Median preparation time −82.57% / −81.62%, but total time +0.83% / +1.95% (3/8 and 2/8 wins). Earlier ray failure was not reproduced in these diagnostic cases; this is not proof of a production fix or net benefit. Keep original draft and foundation ordering.

---

# PR #585 — perf(gpu): experiment with opt-in priority for large refresh copy parts

## Change
Experiment: when explicitly enabled, prioritize inner worker-pool copy drainers for refresh batches of at least 4 MiB; smaller batches retain FIFO. Outer refresh concurrency and the existing join are unchanged. Inspired by [RDNA3 refresh work](https://github.com/VGLALALA/ReVictory-RDNA3/commit/ef81a86f62bcf59e094970272c1a136c82893397). Complements #308/#313; does not change submission planning or texture budgets. Native paired worker-pool model includes dominant, balanced and clean controls. No established performance benefit or actual GPU-copy/game FPS claim. Keep draft until ordering and regression checks are reviewed.

## CI
[Pinned native and Benchmark Suite audit](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47516766019). Draft for independent testing; no merge recommendation until relevant evidence is reviewed.

### Initial benchmark and replacement (2026-12-05)
At `150d5e34`, native worker model (16 runs/arm, 8 alternating blocks) showed dominant 1.1924 → 1.27015 ms, paired **+6.85%** (all eight blocks slower); balanced +0.60%, clean −1.38% (descriptive). Reject the serial dominant-first approach. Revision `9a8f087` restores concurrent outer refreshes and instead queues disjoint large inner copy parts with priority. Join/lifetime contract retained. Replacement correctness and performance pending; original timing is historical, not evidence for the new head. [Original job](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47516766019/job/145663935348).

### Replacement scheduling benchmark (9a8f087)

| Worker model | Baseline median | Candidate median | Paired median change |
|---|---:|---:|---:|
| Dominant | 1.55565 ms | 1.64670 ms | +0.25% |
| Balanced | 3.04495 ms | 3.02995 ms | −2.06% |
| Clean | 0.48290 ms | 0.47785 ms | +0.11% |

All correctness tests passed, eight alternating paired blocks per workload. The earlier consistently slower dominant result (+6.85% across eight blocks) is not reproduced consistently; the new dominant runs split four faster/four slower, with substantial variability and a higher pooled median. No confirmed improvement. Keep draft and do not recommend enabling the new scheduling approach until repeatable performance evidence exists. [Native job](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47517950486/job/145667597988). Generic sync benchmark still pending at this observation.

### Standard sync regression control (9a8f087)
[Standard CI](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47517950486/job/145667597972) passed, with all measured output digests identical and no statistically classified regression. Worker pool +1.19% is inconclusive; this generic fixture does not establish activation of priority scheduling. Keep draft until a targeted repeatable gain is demonstrated.

### Review follow-up (`cf961138`)

Default scheduling restored; `VICTORY_REFRESH_PRIORITY=1` is now required for priority on refreshes >=4 MiB. The checksum fixture shares the production priority predicate, with explicit below/at/above-threshold tests. Outer jobs still run concurrently, and large balanced batches can also receive priority when enabled. The external review found no repeatable gain; the PR remains draft. Production copy timing and interaction with #368/#308 remain to be tested. Historical timing above is not a measurement of this new head.

### Completed corrected-threshold validation

[CI 47540548290](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47540548290) passed threshold/output checks, all-targets and eight paired blocks per workload. Median paired changes: dominant −1.58% (6/8 wins), balanced −4.73% (8/8), clean −0.29% (5/8). This is a checksum worker model, not actual take_all/copy timing; external measurements on the previous revision did not establish a repeatable gain. Keep default off and draft pending representative real-copy timing and #368/#308 interaction.
### Real mapped-copy validation
Head `7f43982ab89c518c82a9e67106ee93c8c2e503d7`: fixture uses the actual take_all/copy_mapped path and mapped upload buffers, with independent byte comparison, dominant/balanced/clean workloads and 8 ABBA/BAAB blocks each. [CI 47547263862](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47547263862) in progress at review. This measures CPU mapped-copy scheduling, not GPU transfer time. Keep draft until results establish repeatable benefit.

### Completed mapped-copy evidence
[CI 47547263862](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47547263862), `7f43982a`, passed exact byte oracle and 96 samples (eight paired blocks per workload).

| Workload | Baseline median | Candidate median | Paired median change | Wins |
|---|---:|---:|---:|---:|
| Dominant | 296.60 µs | 264.60 µs | −4.63% | 6/8 |
| Balanced | 487.20 µs | 484.80 µs | −3.92% | 7/8 |
| Clean | 67.25 µs | 71.40 µs | +8.02% | 3/8 |

Absolute medians are block-arm medians; paired percentages are not the ratio of pooled medians. Actual mapped CPU copy path, not GPU transfer. The clean control also fluctuates and priority cannot activate in that workload. Keep draft: modest absolute gains, noisy control, and production interaction with #368/#308 outstanding; no material frame-time gain established.

### PRC follow-up — `cc602bf`
Bounded priority policy promotes at most one helper ahead of short queued backlog; no jump on empty or congested queue. Preserves FIFO for other helpers and opt-in switch. [CI 47580764265](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47580764265) pending; no verified incremental gain or #308/#368 combined result yet.

**Current-upstream validation:** bounded-priority change c416f5e replayed at 0e3a891 on main 8c4e663, [47581078678](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47581078678) passed 96 exact arms; paired medians dominant -0.51% (4/8), balanced -3.66% (6/8), clean +0.68% (4/8). No robust overall gain. Combined #308/#368 worker integration audit 5b9e3c8 [47581516790](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47581516790) pending; fixture tests mapped take_all + wide_each, not full Batch-path activation. Remains opt-in/draft.

**Combined #308/#368 incremental validation:** [47581516790](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47581516790) PASS at 5b9e3c8, 96 exact mapped-copy arms, actual priority promotions dominant 16 / balanced 18 / clean 0. Paired elapsed medians dominant +6.87% (1/8), balanced -13.06% (7/8), clean +4.34% (3/8); tail +4.10% / -13.66% / +3.40%. No robust cross-workload net win; park current policy, retain draft/default off. Reopen only with measured admission that avoids dominant regressions and full Batch-path activation. Do not enable broadly.

---

# PR #584 — perf(shader): exact integer DXIL simplifications

## Change
Fold integer x-x/x^x, masks redundant after logical right shift, and inverted i1 select guards. No fast-math or precision changes. Inspired by [RDNA3 exact folds](https://github.com/VGLALALA/ReVictory-RDNA3/commit/91ba689490f565ab710e60663c35bc07f097e736). Complements existing FOLD/DEAD passes; unlike #399/#547, targets emitted operations rather than translator allocation. Targeted unit assertions and paired shader corpus benchmarks pending. Semantic execution coverage still required.

## CI
[Pinned native and Benchmark Suite audit](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47516766019). Draft for independent testing; no merge recommendation until relevant evidence is reviewed.

### Initial native + Standard CI (2026-12-05)
Debug and release exact-fold tests passed, including retention of a necessary mask, canonicalized select and removal of self-subtract/XOR. Standard CPU corpus output digests match; guard-run structurisation 27.662 → 26.489 ms (paired −3.94%). This workload does not establish activation of the new module folds. Other rows were inconclusive or no detected difference. Keep draft until a targeted execution/benchmark fixture exercises the folds. [CI](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47516766019).

### Isolated new-fold execution (`43e85d3`)
[CI 47566991168](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47566991168) passed Quick and Standard: four new-rule activations, zero in baseline; 144 timed WARP dispatches exact against independent CPU output. Both arms use the existing optimizer, toggling only the new folds.

| Seed | Quick paired change | Standard paired change | Standard wins |
|---|---:|---:|---:|
| 0 | +3.35% | −0.58% | 4/8 |
| 2134484001 | −1.07% | +6.33% | 2/8 |
| 4294967295 | +2.79% | +3.68% | 3/8 |

No consistent net benefit; keep draft. Next isolate longer dependent arithmetic workloads and compare final compiler ISA rather than promoting instruction count alone.

**Rule isolation (`026efb9`):** separate paired execution of redundant post-shift mask (rule 1), self subtraction/XOR (rule 2), and inverted select (rule 4), keeping all other optimization passes identical. [Quick/Standard CI 47569469590](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47569469590) pending. Do not select or enable a rule based on instruction count alone.

### Completed rule isolation — CI 47569469590

| Rule | Standard paired time changes (three seeds) | Winning blocks |
|---|---|---:|
| 1 — redundant mask | +4.50%, +5.14%, +3.26% | 7/24 |
| 2 — self-sub/XOR | +0.92%, +1.01%, −3.23% | 11/24 |
| 4 — inverted select | −1.06%, −3.18%, −3.17% | 16/24 |

Quick and Standard exact oracles passed ([CI](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47569469590)). Commit `8103eb8` retains only rule 4 in normal production; rules 1/2 remain available to explicit historical test overrides, not runtime. Rule 4's small directionally positive WARP result is not physical AMD evidence. New CI [47571772491](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47571772491) running; keep draft.

### Final narrowed-rule recheck — 2026-12-05
[CI 47571772491](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47571772491), `8103eb8`: Quick and Standard passed 108 paired blocks (432 exact WARP dispatch arms). Only inverted-select (rule 4) remains in production; rules 1/2 are isolated test overrides.

| Seed | Standard pooled median baseline → candidate | Median paired change | Winning blocks |
|---|---:|---:|---:|
| 2134484001 | 121.85 → 118.00 µs | −2.72% | 5/8 |
| 0 | 120.05 → 119.90 µs | −0.69% | 6/8 |
| MAX | 119.85 → 120.55 µs | +0.30% | 4/8 |

Quick paired changes: −6.22%, −3.64%, +1.85% respectively. Correctness passed, but the narrowed rule has no consistently material net benefit. Keep draft; defer further repeated WARP timing until representative final-ISA or workload evidence is available. No gameplay or physical GPU performance claim.

---

# PR #582 — perf(hle): avoid remap run allocations inside mapping locks

## Change
Borrow consecutive compatible operations directly from the existing slice instead of allocating a Vec for every remap run. Prepare alias-operation groups before acquiring the physical mapping lock. Mapping order and compatibility checks remain unchanged; each run is evaluated against current mapping state. The original slice retains its references until apply returns.

## Related work
Distinct from #392 (UMA pool lock granularity), #334 (guard remap splitting), and #217 (mapping cursor). This reduces work inside existing locks without claiming to replace global PHYSICAL/MAPPING locking or implement Mandy's full scoped remapping.

## Validation
Tests cover contiguous, nonconsecutive and repeated addresses. A/B benchmark retains the original grouping implementation and compares 4096 nonconsecutive empty-unmap groups, with 8 alternating blocks, 32 iterations per sample and 16 samples per arm. Per-run allocation count is structurally 4096 → 0; actual timing pending CI. This is native CPU grouping, not a driver mapping or game FPS benchmark.

CI: [native A/B and Quick + Standard mapping benchmark](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47514963984). Pinned base and candidate revisions; native timing reported separately from generic CPU regression coverage.

### Native Windows CI result (2026-12-05)

| Empty-remap grouping (32 iterations/sample) | Baseline | Candidate |
|---|---:|---:|
| Group allocations per iteration | 4,096 | 0 |
| Median CPU time | 1.9218 ms | 1.07955 ms |
| Paired median change | — | **−44.22%** |

Eight ABBA/BAAB blocks, 16 samples per arm; native debug/release tests and benchmark passed. Generic mapping suite passed but did not cover the changed HLE path. This measures grouping overhead only, not driver mapping, GPU or gameplay. [Native CI](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47514963984/job/145658338903).

---

# PR #581 — perf(gpu): avoid known cross-reservation write-watch queries

## Change
Record conservative full-page bounds of successful MEM_WRITE_WATCH reservations. Grouped write-watch queries are split at a known reservation boundary before making a syscall which would otherwise fail. Missing or stale hints only influence splitting; every successful answer still comes from the kernel. Existing split-on-failure and singleton fallback remain. Free/unmap invalidates overlapping hints. An explicit stack preserves ascending query order without pathological recursion depth.

## Related work
Inspired by [ReVIctory's reservation indexing](https://github.com/ReTerryDavis/ReVIctory/commit/627da7748bd19da947268e15d8f498c0794898e6). #312 scopes the range lock around standalone batches; this changes `ask_run` below that layer, rather than duplicating the lock/planner work. #381 accelerates clean bitmap checks, #513 addresses guard-lock contention, #580 caches placeholder queries; separate mechanisms. No runtime switch.

## Verification
The synthetic planner fixture asserts identical successfully queried ranges and written page records with four reservations; expected simulated kernel calls 7 -> 4. It also checks overlap invalidation and a partial/unknown failed query. A paired release benchmark records planner CPU timing, not Windows kernel timing. Native write-watch and HLE compile tests will be run separately. No claimed in-game FPS improvement or measured speedup yet. Draft pending CI.

### Pinned CI
[Native + benchmark suite audit](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47514526067). Added a native benchmark on two independently reserved write-watched ranges separated by an unmapped gap. The timed candidate uses the actual registered reservation index and kernel query path; verifies exact written pages and 3 -> 2 query attempts. Synthetic planner timing is reported separately. The existing benchmark tool also runs Quick and Standard CPU-only comparisons against `8bf4878`; these are generic regression coverage, not proof of changed Windows-path activation. Results pending.

### Native Windows CI result (2026-12-05)

| Workload | Baseline median | Candidate median | Paired median change |
|---|---:|---:|---:|
| Native GetWriteWatch (32 iterations/sample) | 51.95 µs | 43.85 µs | **−15.55%** |
| Synthetic planner (2,000 iterations/sample) | 591.70 µs | 615.15 µs | +3.47% |

Actual kernel query attempts 3 → 2 with matching written-page records; synthetic attempts 7 → 4. Eight alternating ABBA/BAAB blocks, 16 samples/arm. Debug/release correctness and both benchmarks passed; generic CPU regression suite passed. Synthetic planner overhead is a regression candidate, not established statistical significance; the native fixture saves time despite it. Optimize the no-boundary/hint lookup path and remeasure before changing defaults. No game FPS inference. [Native CI](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47514526067/job/145656986471).

### Planner follow-up
Revision `6a30af9` avoids repeated BTreeMap lookups after a known split and skips binary search when the last piece starts within the same reservation. A regression test requires four hint lookups for four reservations (while retaining kernel fallback and matching query records). New native and synthetic A/B pending; original −15.55% native / +3.47% planner figures remain historical.

### Reservation lookup repair — verified (6a30af9)

| Workload | Baseline median | Candidate median | Paired median change |
|---|---:|---:|---:|
| Native GetWriteWatch (32 iterations/sample) | 51.65 µs | 43.35 µs | **−16.52%** |
| Synthetic planner (2,000 iterations/sample) | 616.65 µs | 601.10 µs | **−3.41%** |

Eight ABBA/BAAB blocks (16 runs/arm). All eight native blocks faster; seven of eight synthetic blocks faster. Exact queried ranges/written pages and 3→2 native attempts verified. Previous +3.47% synthetic overhead was not reproduced after reducing redundant reservation lookups. Generic sync suite shows no detected regression (worker-pool +2.15% inconclusive, unrelated to changed path). Native correctness and both benchmarks passed. [Native](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47517950486/job/145667597948) · [Standard](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47517950486/job/145667597930). No gameplay FPS claim.

### Independent native review and reservation-lifetime follow-up
[Kal0s-design](https://github.com/lobomfz/VIctory-xmem/pull/581#issuecomment-7437585071) tested `56953ee`: native GetWriteWatch rejects cross-reservation queries without consuming tracked writes; randomized 20,000 layouts preserved query ordering/coverage invariants and true hints cut calls by ~27%. Their native benchmark reproduced 1.16× speedup; original synthetic planner 1.06–1.09× slower (addressed in `6a30af9`, see above). Partial hints occasionally increase query count, so not every layout wins.

Revision `3aebe86` records the actual rounded UMA reservation size and discards hints on the ALLOC_32BIT free path without altering guard bookkeeping. Decommit continues to invalidate hints conservatively. [Fresh pinned CI](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47519705785).

### Final reservation-lifetime review follow-up (2026-12-05)

[Native paired audit at `3aebe86`](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47519705785/job/145673066156) passed targeted debug/release correctness and both ignored benchmarks. Medians (16 samples per arm): native kernel queries 3→2, 67.80→57.55 µs (−15.12%); simulated planner 7→4 queries, 860.10→840.55 µs (−2.27%). [Independent current-head review](https://github.com/lobomfz/VIctory-xmem/pull/581#issuecomment-7438202975) confirms reservation rounding and ALLOC_32BIT free cleanup, and reports the same known native suite failures as main. The unchanged decommit path can discard a live reservation hint, reducing optimization coverage but not certifying an invalid query. No gameplay timing.

---

# PR #580 — perf(gpu): avoid repeated placeholder queries within uncommitted regions

## Change
`protect_mapped` already obtains a `VirtualQuery`-bounded uncommitted run, but calls `NtQueryVirtualMemory` separately for every block to classify placeholders. Reuse the classification only within the intersection of that run and the returned allocation-region bounds. Failed/inconsistent region queries do not get cached beyond one block. The original protection and absent/held bookkeeping remains unchanged.

## Related work
Inspired by [ReVIctory's VAD query optimization](https://github.com/ReTerryDavis/ReVIctory/commit/627da7748bd19da947268e15d8f498c0794898e6), but deliberately retains xmem's existing `VirtualQuery` determination of uncommitted memory instead of inferring commitment from VAD-level aggregate counts. #513 changes lock scope/claim chunking, #334 splits the remap guard walk, #381 accelerates clean-range bitmap checks; none caches this classification. No new switch.

## Verification
Native Windows tests compare per-block and region-cached answers on split placeholders. An ignored benchmark exercises 512 blocks in a real unsplit placeholder, checks exact parity and actual query counts, then measures alternating ABBA/BAAB samples. Expected 512 -> 1 queries on the contiguous fixture; actual results pending. No gameplay FPS or measured speedup claim. Draft until CI confirms parity/activation.

### Pinned CI
[Native + benchmark suite audit](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47514526067). Added a mixed placeholder/private-allocation boundary regression test. The native paired benchmark verifies the exact classification and syscall count. The existing benchmark tool also runs Quick and Standard CPU-only comparisons against `8bf4878`; these are generic regression coverage, not proof of changed Windows-path activation. Results pending.

### Native Windows CI result (2026-12-05)

| Contiguous uncommitted placeholder (512 blocks) | Baseline | Candidate |
|---|---:|---:|
| Actual classification queries | 512 | 1 |
| Median elapsed CPU time | 159.45 µs | 1.05 µs |
| Paired median change | — | **−99.34%** |

8 alternating ABBA/BAAB blocks (16 samples per arm); split and private-replacement correctness tests 2/2 in debug and release. This is native syscall-path timing on a contiguous synthetic reservation, not end-to-end frame time. Generic CPU regression suite passed without observing activation. [Native job](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47514526067/job/145656986532).

### Independent native verification
[Kal0s-design](https://github.com/lobomfz/VIctory-xmem/pull/580#issuecomment-7437584839) reports the same 512→1 query reduction and roughly 200× faster classification loop across three release runs on `e35ac10`. A separate fragmented real allocation test compared 48 windows with fresh per-block native answers: all classifications and absent/held sets matched main. Across those windows, queries fell 222→108 (−51.35%). Full library suite had the same five existing failures as main, no new failures. The fragmented result is a more representative control than a single contiguous placeholder; no gameplay FPS claim.

---

# PR #579 — perf(gpu): reclaim resources held by released dynamic descriptor slots

## Change
Released dynamic table slots can keep host resource references indefinitely until reuse. Add an opt-in bounded sweep (`VICTORY_RECLAIM_DYNAMIC=1`) before shadow reclamation. Claim only free slots under the existing allocator lock, null their descriptors/raw twins outside it using the existing path, retire through the existing submission-lag queue, then return the slots. Limit each sweep to 8,192 examined / 128 reclaimed slots, with a rotating cursor. The largest registered view heap is covered initially.

## Related work / duplicate check
Inspired by [ReVIctory's reclamation](https://github.com/ReTerryDavis/ReVIctory/commit/627da7748bd19da947268e15d8f498c0794898e6). Unlike its atomic COM-pointer layout, this preserves xmem's existing per-slot mutexes and retirement semantics. #572 addresses false sharing, #509 addresses held-slot touches/record statistics, #364 addresses texture-pool pieces; none clears references in released dynamic table slots. #558 concerns resource destruction correctness. This does not change those paths.

## Validation and cost
Native tests cover bounded selection, wraparound, live-slot exclusion, and on an available D3D12 device the actual released/live resource references and free count. Benchmark evidence is pending: measure released references and sweep cost separately from game FPS. No claim of a speedup or VRAM reduction yet; resource retirement still waits for the existing fence/lag policy. Opt-in because replaying a list after its slots have already been returned is an existing unsupported shortcut and the effect needs gameplay testing. Opt-in; current-head validation below.

### Pinned CI
[Native + benchmark suite audit](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47514526067). Targeted native benchmark checks 128 released slots retain references before the sweep and none afterward, measuring sweep cost; if a D3D12 device is unavailable this is explicitly unsupported. The existing benchmark tool also runs Quick and Standard CPU-only comparisons against `8bf4878`; these are generic regression coverage, not proof of changed Windows-path activation. Results pending.

### Native Windows CI result (2026-12-05)

| Targeted fixture | Before | After |
|---|---:|---:|
| Retained resource references in released slots | 128 | 0 |
| Median bounded sweep cost (16 runs) | — | 16.6 µs |

Debug and release correctness tests: 2/2 each; native device benchmark: 1/1. This measures actual descriptor references retired, **not freed VRAM bytes** or FPS. Generic CPU suite passed but did not exercise the changed path. [Native job](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47514526067/job/145656986462).

### Independent native review and backlog follow-up
[Kal0s-design](https://github.com/lobomfz/VIctory-xmem/pull/579#issuecomment-7437440897) reports actual device reclamation on NVIDIA and WARP, 36–46 µs per 128-slot batch, approximately 20k–35k reclaimed/reallocated slots per concurrency run with no lost live references, final free count restored and no D3D12 debug-layer errors. No VRAM or gameplay measurements. The original once-per-second 128-slot cap limits backlog throughput; a clean 8,192-slot scan took ~76 µs on their machine.

Revision `cc192f2` retains the 128-slot claim/null batch and releases the allocator mutex between batches, with a soft 1 ms maintenance budget, 32-batch maximum and stop after eight consecutive empty windows. Up to 4,096 references per sweep, not a measured throughput claim. Adds bounded-budget tests, native 4,096-slot backlog benchmark and a debug count/time line for gameplay validation. Still opt-in, largest view heap only. [Fresh CI](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47519705785).

### Backlog throughput and allocator contention follow-up (2026-12-05)

[Native audit of `cc192f2`](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47519705785/job/145673066196) passed 3 targeted tests in each profile, with device reclamation executed. Dense backlog median: 128→4096 slots per sweep, 22.45→487.00 µs; time per reclaimed slot 175.39→118.90 ns (−32.21%). [Independent current-head review](https://github.com/lobomfz/VIctory-xmem/pull/579#issuecomment-7438242501) reports 2432–3584 slots/sweep on the card, safe concurrent reclamation and a real concern: 530–560 µs clean-ring scans under the allocator lock across batches, with occasional 567–890 µs allocator waits. Experimental [scan-budget candidate `faa01a8`](https://github.com/tommiehansen/VIctory-xmem/commit/faa01a83874aa2731593f8ea223d9b4763fd3d9f) limits each scan to 2048 slots, unproductive scans to 8192 per sweep, and skips initial claims when the allocator is busy; retains the 4096 dense cap and logs clean sweeps. [Paired native audit](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47522354356) tests clean, sparse, dense and contended heaps. The candidate is not yet incorporated; sparse reclamation throughput and contention improvements must be measured, not assumed.

### Scan budget follow-up — published `38018ad`
[Matched native ABBA audit](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47524939503): 32 sweeps and 4,096 allocations per sample, eight samples per arm (32,768 allocations each). Allocator waits >400 µs: 240 → 0; worst wait 742.8 → 153.0 µs. Clean scan median ~679 → 83.6 µs; sparse ~904 → 118.9 µs, same 128 references reclaimed; dense ~489 → 493 µs, same 4,096 references. Correctness passed; dense change is small and the cap is unchanged. No gameplay or freed-VRAM claim.

### Current upstream sweep reconciliation — 2026-12-05
Merged current main `8c4e663` while preserving upstream's staggered sweep, texture-lap bookkeeping and default five-step cadence. When opted in, descriptor reclamation runs as its own sixth timed step rather than being added to another expensive step. Existing claim/null/retirement logic is unchanged.

[Final-head CI 47573674184](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47573674184) at `19c66a6` passed production all-targets, switch checks, four native correctness tests (device reclamation executed), and paired clean/sparse/dense/contended tests.

| Scan policy workload | Previous scan median | Bounded scan median | References reclaimed |
|---|---:|---:|---:|
| Clean | 368.75 µs | 45.50 µs | 0 / 0 |
| Sparse | 434.95 µs | 63.75 µs | 128 / 128 |
| Dense | 529.75 µs | 515.40 µs | 4096 / 4096 |

Across 32,768 allocator operations per arm, waits >400 µs: 228 → 0; worst wait 537.7 → 169.9 µs. This is native descriptor-maintenance fixture evidence, not gameplay or freed VRAM measurement. Default off; GitHub mergeable=true, draft=false.

---

# PR #568 — feat(tools): integrate Benchmark Suite with production Vulkan and Nextgen CI

## Upstream CI — all seven active jobs passed

| Validation | Result |
|---|---|
| Linux CPU and Windows native smoke | Passed |
| macOS ARM64 smoke | Passed |
| Repository policy | Passed |
| Vulkan software correctness | Passed |
| Nextgen subgroup and bindless controls | Both executed and passed |
| Production Vulkan | 4/4 exact raw arms; corrupted oracle rejected |

[Smoke](https://github.com/lobomfz/VIctory-xmem/actions/runs/47506591579) · [Nextgen](https://github.com/lobomfz/VIctory-xmem/actions/runs/47506591531) · [Production](https://github.com/lobomfz/VIctory-xmem/actions/runs/47506591620).

This validates the upstream PR integration (production job reports test merge revision `88ecf1c`). Self-hosted hardware GPU job skipped. Software Vulkan does not establish physical AMD performance.

---

## Purpose

Bring the validated optional Vulkan execution path, Nextgen CI and Production Vulkan CI into upstream. This is an integration alternative built directly on the review-scoped #322 head `cde5334`; it consolidates the implementation from fork #6–13 at `cf40ea3` and includes the scoped source-policy compatibility from #539. Review #322 separately if a smaller first merge is preferred. Do not merge overlapping versions blindly.

The 61-file incremental change from #322 consists of benchmark sources, three CI workflows and scoped policy compatibility. Repository-wide agent instructions are intentionally excluded. No new gameplay defaults or title assets.

[Incremental review diff](https://github.com/tommiehansen/VIctory-xmem/compare/cde5334d1976e57824369d0a852ccf24c9360ede...b538c2fc85762339dc6180ea8873432428a1861a)

## What is actually executed

| Validation | Evidence |
| --- | --- |
| Nextgen subgroup arithmetic | Synthetic shader executed; passed |
| Nextgen bindless storage array | Synthetic shader executed; passed |
| Production Root-UAV | Production guest shader translated to DXIL, converted to two distinct SPIR-V programs, executed; 4/4 raw arms verified against independent bytes |
| Deliberately corrupted oracle | Explicitly rejected, no successful timing report |
| Guest paging (#467, separate audit) | Both original divergent fixtures executed; 8/8 raw arms exact |
| Native hardware GPU | Optional; not exercised by hosted software CI |
| Mesh / HWRT | Static tooling and capability checks; complete production execution not yet established |

Hosted CI uses software Vulkan, not physical AMD silicon. No GPU-performance or gameplay FPS claim.

## Recorded validation of source implementation

The fork implementation at `cf40ea3` passed seven active jobs (Windows, Linux CPU/native, macOS ARM64, software Vulkan, production Vulkan and repository policy). Hosted Nextgen logs report 74 portable and 78 nextgen Python tests, with both execution controls complete.

- [Benchmark smoke](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47503521113)
- [Nextgen](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47503521097)
- [Production Vulkan](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47503521093)
- [Exact paging audit](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47503537144)

The integration head `b538c2f` has now passed all seven active upstream CI jobs (see above). Unsupported controls are reported as incomplete, not successful execution. Normal CPU-only operation remains available.

## Merge plan

Either land this integration alternative after review, or land #322 first and reconcile the incremental diff and #528/#539 policy changes against the resulting main. Maintainer approval is required; no direct upstream merge requested.

### Follow-up: CPU report gate (2026-12-05)
The PR queue Standard artifacts show `rounds=8`, 16 schedule entries (four ABBA blocks), and eight raw run medians per arm. `portable-gpu/auto_pr.py` currently interprets `rounds` as the number of blocks (`['A','B','B','A'] * n` and `2*n` arm medians). It therefore rejects valid CPU timing reports as missing ABBA schedule. Independently verified all 16 checkpoints and raw samples on eight completed comparisons; preserve strict validation but derive blocks from the schedule and verify `rounds` as runs per arm. Add Quick/Standard positive and missing-arm negative regression tests before enabling automatic timing verdicts. Separate #467 fallback-equivalence failure remains unresolved; do not bypass it. [Queue evidence](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47512649200).

### Report gate fix
Commit `418c017` now interprets `rounds` as runs per arm and checks exact four-entry ABBA blocks, sample counts and minimum block count before publication. Test fixtures follow the Rust protocol; negative tests reject inconsistent, odd and truncated schedules. Fresh CI pending.

### ABBA repair validation
At `418c017`, Python regression suite completed: 75 tests run, 1 skipped, 74 passed, including actual runs-per-arm schedule and incomplete-schedule rejection. [CI](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47517950486/job/145667597679). Nextgen native and Production Vulkan checks also passed; Benchmark Smoke still running at this check.

### ABBA review fix verified
Revision `418c017` passes the dedicated portable Python test suite: 75 tests run, 74 passed and one skipped, including actual runs-per-arm schedule and truncated-schedule rejection. [CI](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47517950486/job/145667597679). This verifies the reporting fix, not GPU performance.

### Reconciled integration validation
Current head `0b9da4d` is mergeable. All seven active jobs passed: [Benchmark Smoke](https://github.com/lobomfz/VIctory-xmem/actions/runs/47554483608), [Nextgen](https://github.com/lobomfz/VIctory-xmem/actions/runs/47554483627), [Production Vulkan](https://github.com/lobomfz/VIctory-xmem/actions/runs/47554483583). Self-hosted GPU skipped. The consolidated fork delta retains all 62 paths, 59 byte-identical; the other three are documentation and the ABBA report fix/tests. This is CI/functional validation, not physical AMD performance.

### Upstream reconciliation
`e8134b5` reconciles with #322 and preserves all 61 incremental paths. `53e7ddc` adds review-branch push triggers so current-head validation runs in the fork: [Smoke](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47567740696), [Nextgen](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47567740702), [Production Vulkan](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47567740735). Pending at review.

**Current-head CI follow-up (`53e7ddc`):** [47567740696](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47567740696) passed macOS ARM64, Windows native, CPU/policy and software Vulkan correctness; self-hosted GPU skipped. [47567740702](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47567740702) passed Linux/policy, and [47567740735](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47567740735) passed the scoped production compute translation/execution with a rejected wrong-oracle negative control. No physical AMD or broader title execution claim.

---

# PR #565 — perf(formats): port packed BMI2 BC7 reconstruction with xmem rotation fix

## ARM64 follow-up

[Native macOS ARM64 fallback CI](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47505026465/job/145627244303) completed: **52 passed, 0 failed, 7 ignored** in release at `5ae3c1b` with the x64 optimization switch requested. The scalar fallback is therefore verified on this ARM64 runner. The originally cancelled macOS job is superseded by this targeted run; x64 measurements below remain unchanged.

---

## Summary

Port the packed BMI2 BC7 reconstruction from [SovietBearz0r's ReVIctory #55](https://github.com/ReTerryDavis/ReVIctory/pull/55) (09478adbb0557afeee874a2a79c42b79e7805f42), identified in VGLALALA/ReVictory-RDNA3.

- Keep xmem's existing rANS lane decoder and dictionary policy unchanged.
- Preserve xmem's mode-specific rotation fix: only modes 4 and 5 interpret rotation bits.
- Runtime BMI2 detection and the original scalar fallback; non-x86_64 builds do not compile the intrinsic module.
- Opt-in via `VICTORY_BCPACK_FAST_BC7=1` for now; no launcher-default change. A CPU-feature check alone does not establish a performance win on all BMI2 CPUs.

## Verification

Head: `5ae3c1b26f715a039482bff5202e0c08c205bd9e`. [Pinned CI](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47504804406).

| Check | Linux x64 | Windows x64 |
| --- | ---: | ---: |
| Debug, fallback default | 54 passed | 54 passed |
| Release, fast path enabled | 54 passed | 54 passed |
| All shipped valid control codes, both dictionary modes | Exact bytes | Exact bytes |
| Unused control codes | Same rejection | Same rejection |

The differential test visits all 285 valid shipped codes repeatedly: 9,120 records per dictionary mode, including history references. Existing rotation and synthetic stream tests are also executed with the opt-in path enabled. The original macOS job was cancelled; the subsequent native ARM64 fallback job passed (see above).

### Synthetic reconstruction-only benchmark

72,960 records per invocation; 8 balanced ABBA/BAAB blocks (16 timings per arm), warmed tables, medians:

| Platform | Scalar | Packed BMI2 | Time change | Speedup |
| --- | ---: | ---: | ---: | ---: |
| Linux x64 | 12.437 ms | 2.441 ms | -80.4% | 5.10x |
| Windows x64 | 11.479 ms | 2.459 ms | -78.6% | 4.67x |

This measures block reconstruction, not rANS unpacking, complete streaming, GPU execution, or FPS. End-to-end AMD testing remains needed before making the path default. No RT or image-quality settings change.

### Independent native review and follow-up
[Kal0s-design's native Windows review](https://github.com/lobomfz/VIctory-xmem/pull/565#issuecomment-7436289078) reports zero mismatches or panics across millions of generated records, including dictionary references, all shipped controls, errors and synthetic controls. The original reconstruction benchmark reproduced 5.06×, 5.22× and 5.12× speedups (three release runs, 16 samples/arm). These are block reconstruction timings, not end-to-end decoding or FPS.

Follow-up `aa7ab3b` adds a direct dictionary-reference test (records at index zero with both references nonzero, both dictionary modes) and a runtime BMI2 fallback inside the safe packed entry point; `9bbb2dd` tidies formatting. [Fresh pinned CI](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47519705785) runs native, Linux and ARM64 tests plus paired benchmarks. Historical results refer to `5ae3c1b`; keep opt-in until streaming evidence exists.

Rustfmt follow-up: `5e91341` applies all six remaining hunks from the actual [rustfmt CI diff](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47519892128), with exact resulting blob `deeb1938`; formatting only. Final-head format/test recheck started.

### Final review follow-up (2026-12-05)

[Native paired reconstruction](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47519705785/job/145673066062), `9bbb2dd` (16 samples per arm; 72,960 records): median 13.532 → 2.659 ms (**5.09×**, −80.35%); debug/release targeted correctness 3 passed each. [Independent follow-up](https://github.com/lobomfz/VIctory-xmem/pull/565#issuecomment-7438202716) confirms the new dictionary test fails under three deliberately broken dictionary implementations, 55 passed / 0 failed / 8 ignored and zero differential mismatches. Final head `5e91341` is formatting-only relative to `9bbb2dd`; [format audit](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47520037270) passed. This measures BC7 CPU reconstruction, not gameplay.

### Current upstream SIMD reconciliation — 2026-12-05
Merged current main `8c4e663` into the PR branch without rewriting history. Retains [#363](https://github.com/lobomfz/VIctory-xmem/pull/363)'s AVX2 lane decoder and SIMD BC1–BC7 packing. The BMI2 alternative replaces only BC7 reconstruction when `VICTORY_BCPACK_FAST_BC7=1`, the existing accelerated path is supported, and BMI2 is available. The forced scalar setting retains precedence.

[Final-head CI 47574629850](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47574629850) at `11197f4`: **6/6 jobs passed**, including native ARM64 fallback, format, public decode activation (default/packed/forced scalar), and 864 exact paired Quick/Standard timings. Current SIMD rather than the old scalar implementation is the performance baseline.

| Standard workload | SIMD median | BMI2 median | Paired change |
|---|---:|---:|---:|
| Linux, 72,960 records, dictionary on | 6.093 ms | 2.868 ms | −52.31% |
| Windows, same | 5.112 ms | 2.468 ms | −51.98% |
| Linux, full synthetic 16,384-block decode | 6.808 ms | 6.298 ms | −7.49% |
| Windows, same | 3.909 ms | 3.548 ms | −10.45% |

All 144 Standard paired blocks faster. Reconstruction covers all 285 shipped control codes in both dictionary modes; full decode uses synthetic mode 6 with identical accelerated lanes. Prior 5× result was against the historical scalar baseline. Opt-in remains; no streaming/gameplay FPS claim. GitHub mergeable=true, draft=false.

---

# PR #539 — fix(xtask): admit portable Vulkan benchmark sources

## Motivation

The optional Benchmark Suite Vulkan runner and original GLSL fixtures are reviewable source, but upstream's allowlist rejects their filenames. This standalone policy change can land before the benchmark stack.

## Scope

Allow CMake files, C++ and the three original GLSL source types only within `tools/benchmark-suite/portable-gpu/`. Preserve all content, binary-signature, size and encoded-data checks. Generated SPIR-V, opaque assets and these source extensions elsewhere are still rejected.

## Validation

- `cargo test --locked -p xtask -- policy::tests` passed eight tests on current upstream main.
- `cargo xtask policy` passed on the upstream-based branch.
- Regression tests cover the path boundary, compiled shader files, binary magic, encoded data and oversized source.

Follow-up to the benchmark stack in #322. This is separate from the documented-switch scanner in #528.


---

# PR #469 — perf(shader): experiment with fixed mesh output limits and index initialization

## What this does

experiment with fixed mesh output limits and index initialization.

## Checks

- [ ] Off-by-default and main parity: Off by default (`VICTORY_MESH_OPT=0`); earlier external byte comparisons support default parity; cache invalidation in mode 0 remains a concern.
- [x] Docs move with code: Documented modes and added menu entry with default 0.
- [x] No unrelated cleanup: Mesh metadata and initialization are separately selectable experiments in one mesh-output subject.
- [ ] A test must exercise the change: `mesh_metadata_uses_proven_allocation_and_preserves_fallback_limits` and seven targeted tests; final-head rerun and pre-change failure pending.
- [x] Queue checked on 2026-12-04: #467 shares lowering/cache; #518 changes other shader defaults. Independent intent.
- [ ] Run `cargo xtask policy` on the final revision; no new game assets or build output intended.

## Verified

Existing measurements and commands are retained below at their original revisions. No fresh compile, policy or hardware test is claimed by this metadata review.

## Cost

CPU translation +6.7% in one fixture; [RX 6700 XT test](https://github.com/lobomfz/VIctory-xmem/pull/469#issuecomment-7425056098) found no gain with RT off. No target AMD RT-on result.

---

## Detailed implementation and historical validation

## Purpose

Two independent, opt-in mesh shader optimizations that target recurring GPU work:

- **Output counts (mode 1):** recover fixed vertex/primitive counts from a proven entry-block GFX10 `GS_ALLOC_REQ` and its reaching constant M0 definition in a single-wave group. Update DXIL mesh metadata, PSV0 limits, `SetMeshOutputCounts`, export guards and connectivity bounds together. Unproven allocations retain upstream behavior.
- **Index initialization (mode 2):** skip redundant degenerate index writes when a straight-line, unmasked export is proven to cover every declared primitive. Masked, missing or control-dependent exports retain initialization.

Both are disabled by default (mode 0); mode 3 enables both. The translator version and mode participate in the translation cache key and native pipeline fingerprint.

**Why this matters on AMD:** RDNA geometry engines reserve export storage based on declared mesh output maxima. Smaller maxima may allow more mesh groups in flight when export storage limits occupancy. [AMD GPUOpen: output array size and occupancy](https://gpuopen.com/learn/mesh_shaders/mesh_shaders-optimization_and_best_practices/#output-array-size)

## Synthetic benchmark

| Mode | Static vertex / primitive limits (DXIL + PSV0) | Initial index writes / group | DXIL bytes | CPU µs / translation |
| --- | ---: | ---: | ---: | ---: |
| 0 — Baseline | 32 / 32 | 32 | 2,168 | 40.06 |
| 1 — Counts | 3 / 1 | 1 | 2,200 | 44.22 |
| 2 — Init elision | 32 / 32 | 0 | 2,152 | 39.70 |
| 3 — Both | 3 / 1 | 0 | 2,176 | 42.76 |

**Combined result (mode 3 vs 0):** 90.6% fewer declared vertex slots, 96.9% fewer primitive slots and 100% fewer logical prologue index writes. CPU translation costs 6.7% more in this fixture; translations are cached, whereas the intended GPU savings recur during rendering.

Measured on one synthetic 32-thread triangle shader, Apple M5, eight samples of 2,000 translations per mode with rotated/reversed order. Output limits and logical writes are derived from emitted code, **not measured GPU instructions, occupancy or FPS**. Real shader coverage and hardware benefits remain unknown.

## Verification

Seven targeted mesh tests and Windows-target compilation passed on `0ddf76c`. Windows framebuffer fixtures compiled but still require execution on a mesh-capable device.

```sh
cargo test --locked -p victory-shader --lib mesh
cargo test --release --locked -p victory-shader --lib mesh_translation_variants -- --ignored --nocapture
cargo check --locked -p victory-shader --target x86_64-pc-windows-msvc --lib --tests --examples --features blake3/pure
```

## Community testing welcome — all AMD GPUs

Results from any mesh-capable AMD GPU are welcome, including RX 6000, RX 7000 and RX 9000 series (RDNA 2–4), on Linux/RADV or Windows. Other compatible GPUs and configurations are welcome too.

Prefer RT enabled, native resolution and no frame generation or upscaling for direct comparisons. Other settings are useful as long as they are reported and kept identical between runs. Warm each mode's shader and pipeline caches first.

```sh
VICTORY_MESH_OPT=0 ./run.sh play
VICTORY_MESH_OPT=1 ./run.sh play
VICTORY_MESH_OPT=2 ./run.sh play
VICTORY_MESH_OPT=3 ./run.sh play
```

Compare **0 vs 1**, **0 vs 2** and/or **0 vs 3** on the same save and route, preferably repeated in A/B/B/A order. Even a single comparison is useful. Please report GPU, driver, build, settings, average FPS, 1% lows, frame times (median/P99 where available) and visual or stability issues. An AMD ISA/resource report or capture is especially helpful. **Positive, neutral and negative results are all valuable.**

### Follow-up review fixes (2026-12-04)

Head: `61a10f575609a89ac565657ea141077bddbc92e4`.

Preserve the merge-base translator version (20) and append a separate mesh experiment cache namespace only for nonzero modes. This addresses the unnecessary default-mode cache invalidation reported in the independent review. The previous DXIL parity/device results apply to the earlier translator revision; no new native GPU measurement is claimed.

Pinned [CI audit](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47438443784) started for this revision. Final-head compilation, tests and policy results are pending; historical measurements have not been relabelled.


### Queue refresh — 2026-12-05

Merged upstream main `b581f7e0a8086158953a64068ba29305d5450d68` into the existing branch without rewriting history. New head: `9469e2a82fdecc53e77e99c8a2de492e652a359e`. The Windows mesh fixture now includes the no-allocation fallback and a 3v/2p allocation, across all four modes. Physical GPU execution of the expanded test remains outstanding.

[Fresh pinned CI audit](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47466412636) is the verification record for this revision; previous tests apply to the previously stated heads. #528 remains a separate policy prerequisite, not a runtime dependency. No new gameplay or GPU timing claim.



### Benchmark Suite follow-up

The reviewed Benchmark Suite can now export this exact head (9469e2a). Twelve production mesh variants and one pixel shader passed static DXIL-to-SPIR-V conversion and validation. Vulkan mesh execution and timing remain unverified.


### Current upstream reconciliation — 755d41d (2026-12-05)

Preserves the original mesh modes and newer upstream page-reuse/cache/test helpers. Complete Linux suite, Windows focused debug/release tests, mesh translation variants and production compile passed; complete Windows only fails the independently reproduced upstream descriptor PSO test. Historical hardware results remain bound to their tested revision; no new physical AMD timing. [CI](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47577544858).

Current merge base: `8c4e663`. GitHub reports mergeable/clean. [Unchanged upstream Windows control](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47577277910) reproduces the existing descriptor PSO failure. No force-push or upstream merge.

---

# PR #452 — perf(hwrt): reuse immutable BLAS remap snapshots

> **Stacked PR — ready for review and community testing, not independent merge.** Do not merge before LOCKhart07's replacement HWRT stages 1–7 (starting with #468) and #429 have landed and the isolated change has been reconciled and revalidated against main. The main-based diff includes borrowed prerequisite commits. See the isolated review diff and outstanding checks below.

## Final Standard benchmark — latest HWRT foundation (2026-12-05)

[CI: all 6 jobs passed](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47526488261) · head `4bd7270` · #429 `b07015e` and LOCKhart07 `621120b` · [paired CPU Standard](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47526488261/job/145694064575), eight ABBA blocks.

| Workload | Baseline (ms) | Candidate (ms) | Time change |
|---|---:|---:|---:|
| Unchanged remaps | 2.831 | 0.178 | **−93.71%** |
| Overlapping submissions | 2.757 | 0.380 | **−89.75%** |
| Sparse changes | 3.053 | 0.935 | **−69.54%** |
| Growth/shrinkage | 1.580 | 0.700 | **−67.15%** |
| Sustained streaming | 16.375 | 12.742 | **−19.72%** |
| Streaming invalidations | 2.356 | 2.890 | −7.01%, inconclusive |

Paired percentages are block-level estimates and can differ from raw medians, especially for noisy streaming workloads. Identical correctness digests; native remap and freed tests passed in debug and release, shader checks passed. [Isolated current comparison](https://github.com/tommiehansen/VIctory-xmem/compare/b07015e...4bd7270). These are CPU benchmark results, not gameplay FPS. Still stacked; do not merge independently.

## Historical Standard benchmark — 2026-12-05

[Reproducible CI result](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47503640056/job/145622974581) · head `c8edd2f74d4e` · Linux hosted CPU-only, Standard, four ABBA blocks (8 runs per arm).

| Workload | Baseline (ms) | Candidate (ms) | Time change | Verification |
|---|---:|---:|---:|---|
| Unchanged remaps | 2.079 | 0.138 | **−93.37%** | Identical |
| Overlapping submissions | 2.868 | 0.509 | **−82.17%** | Identical |
| Sparse changes | 2.261 | 0.746 | **−66.97%** | Identical |
| Growth/shrinkage | 2.128 | 1.010 | **−54.66%** | Identical |
| Sustained streaming | 16.183 | 13.867 | **−10.25%** | Inconclusive |
| Streaming invalidations | 2.345 | 2.360 | +0.77% | Inconclusive |

Same head; `VICTORY_HW_RT_REMAP_SNAPSHOTS=0` → `1`. No GPU hardware performance measurement.

Negative values indicate reduced CPU time. Synthetic workloads, not gameplay FPS.

---

## Needs merged first

- [ ] #468
- [ ] Remaining replacement HWRT stages 2–7 (as specified in #429).
- [ ] #429

Strip all borrowed HWRT commits after the prerequisites land; rebase onto main before merging.

## What this does

reuse immutable BLAS remap snapshots.

## Checks

- [ ] Off-by-default and main parity: Snapshot switch defaults off; both modes change some lifetime/binding paths. Prove disabled-path equivalence and resolve exceptions after rebasing.
- [ ] Docs move with code: Snapshot flag documented; menu decision and final policy checks pending.
- [ ] No unrelated cleanup: Own remap change is isolated in the linked diff; main-based diff still carries prerequisite HWRT commits.
- [ ] A test must exercise the change: Native remap tests passed in debug and release on `4bd7270`; rerun after final rebase.
- [x] Queue checked on 2026-12-04: Follows #429 and replacement HWRT stages 1–7 (#468 begins the stack); not independent of these.
- [ ] Run `cargo xtask policy` on the final revision; no new game assets or build output intended.

## Verified

Current review head: `4bd7270a084338685af38f96a434951567eaac4a`. Final six-job stack audit passed; historical measurements retain their original revision.

## Cost

Historical unchanged-remap CPU time −87.66%; retained snapshots capped at 16 MiB per allocation. GPU timing and exceptional hit parity unverified.

---

## Detailed implementation and historical validation

## Historical integration — proposed HWRT stage 9

| Dependency | Pinned revision |
| --- | --- |
| LOCKhart07's replacement stack (starting at #468) | [rt-7-reuse @ `c3a0500`](https://github.com/LOCKhart07/VIctory-xmem/tree/c3a0500cd519885aa1ff71ee6a91641cc1fbb25f) |
| #429 — batched RT invalidation | `750e9b7` |
| This PR — BLAS remap snapshots | `c8edd2f` |

**[Isolated diff: 3 files, +1,920 / −90](https://github.com/tommiehansen/VIctory-xmem/compare/750e9b7441eceda2c54409e409d03c9ee7d5e7c6...c8edd2f74d4e48133f84c4f6c6955104fe5a2411)**. The actual PR head contains the integrated revision (`455dfdb`) and two diagnostic-only follow-ups (`dbf61f4`, `c8edd2f`), on top of #429. The historical revision pinned `c3a0500`; current head includes `621120b` and #429 `b07015e`. The old head is [archived](https://github.com/tommiehansen/VIctory-xmem/tree/archive/pr452-pre-rt7-c49d34b). [LOCKhart07 agreed to this integration order](https://github.com/lobomfz/VIctory-xmem/pull/429#issuecomment-7415988700); upstream merge approval and subsequent foundation updates remain separate.

## What changes

Reuse immutable GPU-readable BLAS remap snapshots rather than uploading an unchanged console-to-host BLAS table for every TLAS remap.

- **Unmarked path:** cache by `Ledger::version` when no BLAS is unmade and the upload allocation is at most 16 MiB. Incomplete and oversized tables are not retained in the snapshot cache. Free invalidation and overwrite reclamation advance the ledger version.
- **Marked path:** retain exclusive uploads with per-remap stamps and slot indices. Snapshot reuse is disabled when named diagnostics are active. The packing helper preserves the logical table/indices/stamp layout; padding is zero.
- **Lifetime safety:** production uses non-blocking `bind_no_wait()`, preserving old arguments and references on unexpected in-flight reuse or allocation failure. No lock-held wait for submission completion. Retains the new stack's lease-aging policy.

Opt in with `VICTORY_HW_RT_REMAP_SNAPSHOTS=1` under `VICTORY_HW_RT=1`; default is off. To measure snapshot reuse, keep `VICTORY_HW_RT_NAMED=0`.

### Default path and exceptional cases

Disabling snapshot reuse does **not** revert every code change. Both modes use the revised binding/lifetime handling, retirement and telemetry; unmarked incomplete CPU tables rebuild rather than reusing a potentially incomplete table. Identical TLAS reference sets avoid redundant replacement/retirement. Marked tables use the new packing/upload path in both modes.

Duplicate execution of the same list within one submission retains the first table. Unexpected prior in-flight reuse asserts in debug; release preserves the existing table and extends its tracked lifetime. OOM also preserves an existing binding (a fresh cell has no previous refs). These fallbacks protect resource lifetimes but can retain stale mappings; they do not prove hit correctness under exceptional conditions. In-flight violations and OOM are counted.

## Historical benchmark — integrated revision `455dfdb`

Apple M5, Benchmark Suite #322, CPU-only Standard, four A/B/B/A blocks (eight runs per arm), snapshot reuse off vs on at the same revision.

| Synthetic workload | Off (ms) | On (ms) | Paired change (95% CI) |
| --- | ---: | ---: | --- |
| Unchanged remaps | 0.124 | 0.015 | **−87.66%** [−87.87%, −87.46%] |
| Overlapping submissions | 0.194 | 0.059 | **−69.27%** [−69.45%, −69.09%] |
| Sparse changes | 0.179 | 0.094 | **−47.69%** [−47.90%, −47.47%] |
| Growth/shrinkage | 0.172 | 0.106 | **−38.25%** [−38.50%, −38.01%] |
| Streaming invalidations | 0.321 | 0.323 | +1.05% [−0.55%, +2.68%], inconclusive |
| Sustained streaming | 3.357 | 3.358 | −0.02% [−0.58%, +0.55%], not significant |

All six remap correctness digests matched; no statistically significant regression in these workloads. The paired percentages are reported by the harness, not recalculated from rounded medians. The same run's comparable `rt_freed_*` workloads also matched digests without significant regressions.

These are CPU timings per synthetic workload, not FPS or GPU frame times. The harness executes `TableCache` and `RemapRun::bind()` with modeled upload resources; it does not exercise production `bind_no_wait()` under live submission locks. That path has portable unit coverage. The marked path has payload/lifetime tests and a separate CPU timing fixture, but no reported paired comparison against the original marked uploader.

Run from a separate checkout of the Benchmark Suite (#322). The reported run used the local harness (`53cc1a6`, including corrected retired-buffer accounting); this local harness revision is not confirmed available on the published #322 branch. Exact timing reproduction with a different harness revision is not guaranteed.

```sh
./tools/benchmark-suite/run compare 455dfdb 455dfdb --cpu-only --offline --suite raytracing --profile standard --blocks 4 \
  --base-env VICTORY_HW_RT_REMAP_SNAPSHOTS=0 \
  --cand-env VICTORY_HW_RT_REMAP_SNAPSHOTS=1 \
  --out local/benchmarks/rt9-integration/final-standard
```

## Verification and limitations

The reported tests and benchmarks apply to `455dfdb`. The follow-ups `dbf61f4` and `c8edd2f` change only reporting in `report_line()`. Their isolated diffs were reviewed; the current head has since passed the final six-job audit above.

- Portable remap tests: debug 12 passed, release 11 passed, zero failures; one ignored timing test in each configuration, run separately in release.
- Windows MSVC-target GPU all-targets cargo check passed with the local check-only mimalloc shim. Clippy reported no diagnostics in modified Rust files; the strict whole-crate run failed on pre-existing unrelated lints. No native GPU execution was performed.
- Switch-policy test still fails on four pre-existing guard variables; the snapshot switch is recognized.
- [Kal0s-design's earlier independent review](https://github.com/lobomfz/VIctory-xmem/pull/452#issuecomment-7414341339) had no blocking concerns on archived revision `c49d34b`, not the new integration.
- **Diagnostics:** `dbf61f4` selects the active cache for `left_out` (`mgr.marks.is_some()`). `c8edd2f` also emits the remap report for marked-only uploads, using copied bytes as the activity signal and labelling the unmarked upload counter separately. Copied bytes and allocation/retention totals cover both paths. The production wait counter should remain zero. Loss counters do not establish hit-for-hit correctness.

## Community testing welcome

All compatible AMD GPUs (RDNA 2–4) and other compatible hardware are welcome. Test the current PR head with RT enabled, warmed caches and identical settings/save/route. Prefer native resolution, no frame generation or upscaling; other consistently reported configurations are useful too.

| Test | `VICTORY_HW_RT_NAMED` | `VICTORY_HW_RT_REMAP_SNAPSHOTS` |
| --- | ---: | --- |
| Unmarked baseline | 0 | 0 |
| Unmarked candidate | 0 | 1 |
| Marked compatibility | 1 | 0 vs 1 (reuse bypassed) |

Keep the other HWRT switches fixed in each comparison; report whether `VICTORY_HW_RT_REUSE` is enabled. Record average FPS, 1% lows, frame times, VRAM and remap telemetry (particularly retained bytes, copied bytes, in-flight violations and OOM), visual parity and stability during extended streaming. For marked-path performance overhead specifically, compare against parent `750e9b7` with the same marked settings. Positive, neutral and negative results are all valuable.

Credit: HWRT foundation by @LOCKhart07; thanks to @Kal0s-design for reviewing synchronization and lifetime behavior.

### Updated #429 prerequisite — 2026-12-05
[Six-job pinned stack audit](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47524529854) passed, including native correctness. Same-head snapshots off/on: unchanged −93.41%, overlapping submissions −90.18%, sparse changes −67.49%, sustained streaming −11.54%, growth/shrinkage −65.30%; streaming invalidation −9.60% inconclusive. All correctness digests identical. Versus the previous snapshot stack, index churn −54.77%, dense refill −26.56%, iteration −6.12%; sparse invalidation +2.25%, batched invalidation +2.60% (roughly 1 and 8 µs per synthetic case respectively). Remap timing comparisons between revisions were inconclusive; remap implementation is unchanged. The merge dependency on #429 and the replacement HWRT foundation remains. No gameplay FPS claim.

---

# PR #429 — perf(hwrt): batch structure invalidation and adapt address indexing

> **Stacked PR — ready for review and community testing, not independent merge.** Do not merge before LOCKhart07's replacement HWRT stages 1–7 (starting with #468) have landed and the isolated change has been reconciled and revalidated against main. The main-based diff includes borrowed prerequisite commits. See the isolated review diff and outstanding checks below.

## Final Standard benchmark — latest HWRT foundation (2026-12-05)

[CI: all 6 jobs passed](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47526488261) · head `b07015e` · LOCKhart07 `rt-7-reuse @ 621120b` · [paired CPU Standard](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47526488261/job/145694064518), eight ABBA blocks.

| Workload | Baseline (ms) | Candidate (ms) | Time change |
|---|---:|---:|---:|
| RT invalidation | 5.179 | 0.378 | **−92.73%** |
| Index churn | 0.008 | 0.004 | **−44.65%** |
| Sparse invalidation | 0.100 | 0.021 | **−78.75%** |
| Dense aliased | 0.078 | 0.014 | **−81.83%** |
| Dense refill | 0.092 | 0.010 | **−89.20%** |
| Empty overlap | 0.544 | 0.038 | **−93.04%** |
| Iteration | 0.016 | 0.015 | −0.35%, inconclusive |
| Contended gate | 0.550 | 0.542 | −0.99%, inconclusive |
| Pending gate | 0.106 | 0.106 | +1.35%, inconclusive |

All correctness digests identical. Native debug and release: 18/18 tests each. Shader checks passed. The [foundation-only control](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47526488261/job/145694064558) found no significant regressions. #452 also passed its paired and native remap tests on this stack. The previous churn regression is resolved; marginal gate changes are inconclusive. Absolute costs above are per synthetic workload, not per gameplay frame.

[Isolated current comparison](https://github.com/tommiehansen/VIctory-xmem/compare/621120b...b07015e). Still stacked: do not merge independently. Physical AMD gameplay timing remains unverified for this exact revision.

## Historical Standard benchmark — 2026-12-05

[Reproducible CI result](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47503640056/job/145622974701) · head `750e9b7441ec` · Linux hosted CPU-only, Standard, four ABBA blocks (8 runs per arm).

| Workload | Baseline (ms) | Candidate (ms) | Time change | Verification |
|---|---:|---:|---:|---|
| RT invalidation | 3.470 | 0.247 | **−93.38%** | Identical |
| Dense aliased index | 0.073 | 0.017 | **−77.17%** | Identical |
| Empty overlap | 0.435 | 0.033 | **−92.43%** | Identical |
| Index churn | 0.011 | 0.012 | +12.31% | Regression |
| Contended gate | 0.233 | 0.242 | +4.76% | Regression |

Same head; `VICTORY_HW_RT_FREED_GATHERED` and `VICTORY_HW_RT_FREED_INDEX` both 0 → 1. Dense and invalidation cases improve substantially, but churn and gate contention need attention. No hardware RT timing.

Negative values indicate reduced CPU time. Synthetic workloads, not gameplay FPS.

---

## Needs merged first

- [ ] #468
- [ ] Remaining replacement HWRT stages 2–7 (upstream PR numbers not yet published; pinned `rt-7-reuse @ 621120b`). Strip borrowed commits and rebase onto main before merge.

## What this does

batch structure invalidation and adapt address indexing.

## Checks

- [ ] Off-by-default and main parity: Parent `VICTORY_HW_RT` is opt-in; both sub-controls default on within HWRT. Verify disabled-path equivalence against landed foundation and decide sub-control defaults before merge.
- [ ] Docs move with code: Both controls are documented; reconcile menu/defaults after prerequisite stack lands.
- [ ] No unrelated cleanup: Own invalidation/index change is isolated; main-based diff contains borrowed HWRT foundation.
- [ ] A test must exercise the change: 18/18 native debug and release tests at `b07015e`; `joined_eviction_matches_single_spans_on_randomized_registries` and index boundary tests. Rerun after dependency rebase; fail-before evidence pending.
- [x] Queue checked on 2026-12-04: Follows replacement HWRT stack beginning at #468; #452 follows this. Replaces old #342-based integration.
- [ ] Run `cargo xtask policy` on the final revision; no new game assets or build output intended.

## Verified

Current review head: `b07015e14a5de5a51a16e207532525c61507644d`. Final pinned six-job CI passed, including Windows all-targets checks. Historical measurements retain their original revisions. Physical gameplay timing and final rebase/policy checks remain outstanding.

## Cost

Current Standard CPU invalidation −92.73% (5.179 → 0.378 ms), churn −44.65%; older insertion regression superseded. Current physical GPU and gameplay effect remains unknown.

---

## Detailed implementation and historical validation

## Historical integration — proposed HWRT stage 8

**The updated implementation targets LOCKhart07's replacement HWRT stack starting at #468, not the retired integration plan in #342.**

| | Revision |
| --- | --- |
| New foundation | [`rt-7-reuse @ c3a0500`](https://github.com/LOCKhart07/VIctory-xmem/tree/c3a0500cd519885aa1ff71ee6a91641cc1fbb25f) |
| Updated optimization | [`codex/rt-8-freed-integration @ 750e9b7`](https://github.com/tommiehansen/VIctory-xmem/tree/750e9b7441eceda2c54409e409d03c9ee7d5e7c6) |
| Review | **[Isolated diff: 4 files, +1,320 / −71](https://github.com/tommiehansen/VIctory-xmem/compare/c3a0500cd519885aa1ff71ee6a91641cc1fbb25f...750e9b7441eceda2c54409e409d03c9ee7d5e7c6)** |

**Historical integration heads: `750e9b7`, `2eb4706`. Current head: `b07015e`.** The previous implementation (`bb184d8`) is preserved in [an archive branch](https://github.com/tommiehansen/VIctory-xmem/tree/archive/rt-freed-gathered-bb184d8). Review the isolated diff above: GitHub's main-based diff includes the prerequisite HWRT stack until it lands. [LOCKhart07 agreed to the proposed order](https://github.com/lobomfz/VIctory-xmem/pull/429#issuecomment-7415988700): `rt-7-reuse` → #429 → #452. #452 is now integrated directly on this PR (benchmarked revision `455dfdb`, current diagnostic follow-up `c8edd2f`). This is coordination with the stack author, not maintainer merge approval. This historical comparison pinned `c3a0500`; the current head includes `621120b` and its shader-cache fixes.

## Why this matters

Each guest page free can scan the RT registry, decoded and validated index caches, and the submission ledger. During world streaming, repeated frees and build-overlap queries can make this expensive.

- **Batched frees:** join overlapping and adjacent half-open ranges within a serialized mapping group, reducing repeated registry scans. Isolated frees retain the single-range path.
- **Adaptive address index:** retain a flat hash table for dispersed workloads; clustered addresses can use direct 16 MiB partitions across two adjacent 256 MiB bands. Fully covered partitions can be drained in bulk, while sparse operations skip unrelated keys.
- **Synchronization:** an atomic activity gate avoids taking the free-queue mutex when no batch is pending. Observers flush pending frees before accessing affected state; earlier submissions retain their ordered ledger view.

The updated integration preserves the replacement stack's lease-aging policy, overwrite reclamation and named diagnostics. `reuse_step` is a flush boundary, and registry, named and reuse invalidation use matching half-open ranges. BLAS removals advance the remap generation.

### Controls

Both optimizations default to enabled when `VICTORY_HW_RT=1` is requested. They can be disabled independently:

| Variable | Disable |
| --- | --- |
| `VICTORY_HW_RT_FREED_GATHERED` | `0` |
| `VICTORY_HW_RT_FREED_INDEX` | `0` |

## Historical benchmark — replacement stack (`750e9b7`)

Apple M5, CPU-only, Benchmark Suite #322, Standard, four paired A/B/B/A blocks. Both controls off vs both on at the same integrated revision.

| Workload | Both off | Both on | Paired change |
| --- | ---: | ---: | ---: |
| Invalidation | 1,959.459 µs | 201.292 µs | **−89.94%** |
| Dense eviction + refill | 66.459 µs | 10.291 µs | **−83.70%** |
| Disjoint dense ranges | 129.521 µs | 126.876 µs | −2.05% |
| Phased churn | 6.375 µs | 6.334 µs | −0.49% (not significant) |
| Scattered churn | 6.417 µs | 6.375 µs | −0.48% (inconclusive) |

All listed correctness digests matched. The invalidation fixture saves approximately 1.76 ms of CPU time per synthetic sample; this is not a measured per-frame saving. The direct comparison against `c3a0500` cannot run a common production freed workload because the foundation lacks the planner module. These results isolate the controls, not whole application builds.

Run from a checkout of the Benchmark Suite (#322), not the game PR branch itself. The command records the comparison used for the reported results.

```sh
./tools/benchmark-suite/run compare 750e9b7 750e9b7 --cpu-only --suite raytracing --profile standard --blocks 4 \
  --base-env VICTORY_HW_RT_FREED_GATHERED=0 --base-env VICTORY_HW_RT_FREED_INDEX=0 \
  --cand-env VICTORY_HW_RT_FREED_GATHERED=1 --cand-env VICTORY_HW_RT_FREED_INDEX=1 \
  --out local/benchmarks/rt8-integration/toggle
```

## Previous gameplay evidence

[An RX 7900 XTX Linux tester](https://github.com/lobomfz/VIctory-xmem/pull/429#issuecomment-7406799062) reported approximately **15–25 → 25–40 FPS while driving** after adding the earlier #429 implementation to #374. This was a qualitative report, not a controlled benchmark, and does not establish FPS gains for the new integration. Exact graphics settings and the tested #429 revision were not reported.

## Verification and limitations

- Updated integration: 16 portable freed-module tests passed, including randomized differential and concurrent observer tests.
- Windows MSVC-target checks for `victory-gpu` and `victory-hle` with tests passed using the local check-only allocator shim.
- [Earlier independent native Windows review](https://github.com/lobomfz/VIctory-xmem/pull/429#issuecomment-7399091729) reported approximately 90,000 differential comparisons without mismatch using the earlier production data structures with a single-threaded test copy of the integration glue. This was not a live GPU test. Its empty-queue synchronization and diagnostic feedback were addressed in subsequent revisions and retained in this integration.
- Earlier Full-profile testing at `bb184d8` found a clustered insertion/replacement regression of 5.209 → 7.667 µs (+46.22%). That result is historical and has not been remeasured on the replacement stack.
- Native GPU execution, real workload distribution, live resource retirement and gameplay performance of `750e9b7` remain unverified.

[Historical benchmark details and reproduction commands](https://github.com/tommiehansen/VIctory-xmem/blob/3efbed0/tools/benchmark-suite/PROGRESS.md#429-default-on-layout-and-regression-checks).

## Community testing welcome

Tests from **all compatible AMD GPUs (RDNA 2–4)** and other compatible hardware are welcome. Use the PR head (`b07015e`), set `VICTORY_HW_RT=1`, and keep all other HWRT switches and graphics settings fixed. Baseline: `VICTORY_HW_RT_FREED_GATHERED=0 VICTORY_HW_RT_FREED_INDEX=0`; candidate: set both to `1`. Separate batching/index tests are also useful.

Prefer native resolution, no frame generation or upscaling, warmed caches and repeated A/B/B/A runs. Other configurations are welcome if settings remain consistent. Report GPU/driver, revision, graphics settings, average FPS, 1% lows, frame times, memory usage, RT loss counters and any visual or stability issues. Positive, neutral and negative results are equally useful.

Credit: batching adapted from [Darner's range-collection implementation](https://github.com/tyr0nsur/Darner/commit/775a0c7f36adfa2049820fc540a9d98fb632e7f4); HWRT foundation by @LOCKhart07.

### Regression audit follow-up
The +4.76% contended gate row compared `750e9b7` against itself with two feature switches toggled. Raw reports show the same `atomic` Gate on both sides; gate_benches does not read those switches. Therefore that result is a same-code noise/control measurement, not an established switch-induced regression (repeat control pending). Index churn +12.31% (CI +11.17% to +13.46%) is a genuine measured microbenchmark regression candidate. Experimental `ffcbb94` reduces direct partition lookup to one bounds check with address-boundary parity tests. Testing on a separate branch to preserve the #452 dependency stack; not yet integrated.

### Repeated Standard control (2026-12-05)
Eight-block switch-off/on comparison on the original `750e9b7` head: invalidation −92.07%, dense index −99.68%, sparse index −78.81%, empty overlap −91.71%, with identical output digests. Index churn +12.69% reproduces the previous +12.31%; index iteration +8.45% is an additional regression candidate. Gate contention +0.85% is inconclusive (same gate implementation in both arms); earlier +4.76% is not reproduced. The separate `ffcbb94` repair comparison is still pending. [Raw CI](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47517950486/job/145667598026). CPU microbenchmarks, not gameplay FPS.

### Index regression follow-up (2026-12-05)

| Workload | Original indexed vs flat (`750e9b7`) | First repair indexed vs flat (`ffcbb94`) |
|---|---:|---:|
| Index churn | +12.69% | +4.83% |
| Index iteration | +8.45% | +1.58% (no significant difference) |
| Phased churn | +0.42% | +0.26% |
| Scattered churn | +0.76% | −0.15% |
| Invalidation | −92.07% | −92.26% |
| Dense index | −99.68% | −99.77% |

These are two separately paired 8-block comparisons, not a direct measurement of improvement across hosts. The direct original-index→first-repair comparison shows +2.17% churn, +9.56% phased churn and +7.34% scattered churn, so do not adopt that revision. [Original control](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47517950486/job/145667598026) · [First repair direct comparison](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47517950486/job/145667598004) · [First repair flat control](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47517950486/job/145667597985).

Second experimental revision `e8e025d` starts from the original PR head, isolates direct index insertions from cold layout transitions and overflow handling, and traverses direct and overflow shards separately. Added exact mutation/eviction/visit parity test. [New three-way paired + native audit](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47518839487). Neither repair is merged into this PR or #452 pending regression-free evidence.

### Second index repair results (e8e025d)
All four audit jobs completed successfully. Correctness tests pass, but the performance gate remains open. Against the original indexed revision, churn −8.98%, phased churn −14.28%, scattered churn −15.98%, iteration −2.79%; dense aliased refill +2.01% (reported regression). Against the original flat revision, churn +3.66%, invalidation −92.22%, dense −99.69%. The same-revision flat/index control instead reports churn +16.30%, iteration −1.72%, invalidation −92.72%, dense −99.78%. Do not combine independent hosts' ratios or adopt the repair as regression-free. [Audit](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47518839487). Both experimental revisions remain separate from #429/#452.

### Third compact-index repair results (`4fbc8c9`)

[Completed audit](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47521053601): all 5 jobs passed, including 17/17 native tests in debug and release. Four independent 8-block ABBA comparisons, identical correctness digests.

| Workload | Original indexed → compact | Original flat → compact | Compact flat → compact indexed | Previous indexed → compact |
|---|---:|---:|---:|---:|
| Index churn | −4.43% | +7.03% | +18.51% | +1.17% |
| Index iteration | −1.65% | +6.84% | +4.66% | −0.43% |
| Dense refill | −18.21% | −87.07% | −87.36% | −6.15% |
| Empty overlap | −17.59% | −93.14% | −93.06% | −13.05% |
| Invalidation | −5.05% | −92.48% | −92.32% | −1.91% |
| Dense aliased | +2.03% | −80.45% | −81.76% | −0.79% |
| Phased churn | −10.84% | −11.09% | +0.46% | +4.01% |
| Scattered churn | −11.19% | −11.13% | +0.26% | +3.77% |

The same-head churn and iteration regressions remain; phased/scattered churn also regress against the preceding experimental candidate. A +6.42% gate contention result in the original-flat comparison is a same-code control and does not reproduce in the compact same-head comparison (−0.17%, inconclusive). Do not combine independent host ratios or integrate as regression-free. Current PR and #452 heads remain unchanged. CPU microbenchmarks, not gameplay or physical GPU timings.

### Fourth repair — current head `2eb4706` (2026-12-05)

[Eight-job Standard/native audit](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47523266492) passed. 18/18 native tests in debug and release; [72 composite-key cases](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47523511681) exact. Direct partitions use seeded integer hashing; flat and overflow maps retain their original hashing. Same-head off/on, eight paired blocks:

| Workload | CPU time change |
|---|---:|
| Index churn | −44.63% |
| Index iteration | +0.33% (not significant) |
| Dense index | −99.74% |
| Dense refill | −89.15% |
| Empty overlap | −93.08% |
| RT invalidation | −92.70% |
| Sparse index | −78.73% |
| Dense aliased | −81.80% |
| Contended gate | −0.37% (not significant) |
| Phased churn | −0.55% |
| Scattered churn | +0.26% (not significant) |

Identical correctness digests. Direct comparison with the third indexed candidate: churn −50.35%, refill −20.54%, iteration +2.95% (~0.6 µs per synthetic sweep). The fifth folded traversal candidate was rejected because iteration regressed +5.09% against its own flat control. Explicit registry maintenance visits are conditional, with 250 ms scan intervals; their microbenchmark cost is not a measured frame-time regression. Fourth repair is now published here; #452 integration is being independently tested on [this audit](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47524529854). No gameplay or hardware RT performance claim. Prerequisite/merge restrictions remain unchanged.

---

# PR #408 — perf(gpu): forward texture enhanced barriers as resource-scoped host barriers

## Standard benchmark — 2026-12-05

[Reproducible CI result](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47503640056/job/145622974702) · head `79ab07813d43` · Linux hosted CPU-only, Standard, four ABBA blocks (8 runs per arm).

| Workload | Baseline (ms) | Candidate (ms) | Time change | Verification |
|---|---:|---:|---:|---|
| Texture barrier planning | 0.009 | 0.046 | +406.28% | Identical; regression |

Baseline `b581f7e`; `VICTORY_TEXTURE_BARRIERS=0` vs candidate `1`. Approximately 37 µs additional synthetic planning cost; intended GPU barrier savings not tested. No clear gameplay improvement established.

Negative values indicate reduced CPU time. Synthetic workloads, not gameplay FPS.

---

## What this does

forward texture enhanced barriers as resource-scoped host barriers.

## Checks

- [ ] Off-by-default and main parity: Off by default; disabled path retains original recording route. Native parity still unverified.
- [x] Docs move with code: Added settings documentation and F1 menu entry, default unset.
- [x] No unrelated cleanup: Scoped barrier recording/replay, validation and documentation only.
- [ ] A test must exercise the change: `plan_rejects_ineligible_texture_barriers_into_global_asked` and parser tests; no native D3D12 calls in author validation. Fail-before and final-head tests pending.
- [x] Queue checked on 2026-12-04: Related to #510/#511 GPU recording/state paths; independent of their changes, compare overlap before landing.
- [ ] Run `cargo xtask policy` on the final revision; no new game assets or build output intended.

## Verified

Current review head: `7a516fed95ea9cf464ef8ae2f4316e4f992b8c51`. Existing measurements and commands are retained below at their original revisions. No fresh compile, policy or hardware test is claimed by this metadata review.

## Cost

CPU planning +676.38% in synthetic case; RX 9070 XT and RX 6700 XT reports found no measurable gameplay gain. Keep experimental.

---

## Detailed implementation and historical validation

## Scope

Opt-in with `VICTORY_TEXTURE_BARRIERS=1`. Replaces a broad global barrier only when a guest call consists entirely of eligible, whole-resource texture dependencies. The whitelist covers named shader synchronization from UAV to shader-resource state and UAV to UAV. Discard, partial subresources, unsupported layouts or syncs, and mixed global or buffer calls use the original global path.

## Correctness

The host preflight requires already-made, full-mip committed textures without aliases or twins. It rejects duplicate host copies and validates every legal before/after pair against the list's current tracked state before changing any entry. An untracked, missing or incompatible copy sends the whole call down the original global path. Thin recording retains guest references through translation. Replay checks headers, exact payload sizes, state and stage encoding, and ownership of each referenced guest object before dereferencing it. Malformed records request a conservative global wait. The disabled switch uses the original recording path.

## Verification so far

Commit `a56159f` passed six portable parser and decoder tests, targeted formatting, and Windows-target Cargo check and diagnostics Clippy using software BLAKE3 and the existing check-only allocator shim. The shim verifies Rust types and ABI assertions. No D3D12 calls were executed. The focused Benchmark Suite smoke test also passed.

## Production-planner CPU comparison

The [fixture in Benchmark Suite #322](https://github.com/tommiehansen/VIctory-xmem/commit/7e01a88ee5527ef2e9e5f28df5c685ddae173987) compiles the baseline parser and the candidate parser, scope preflight, host-state predicate and thin decoder from their production sources. Resource availability and tracked states are supplied by the fixture. The timed portion builds direct CPU plans. Thin replay is a separate correctness check.

| Synthetic result | Upstream `dc9b7b5` | `a56159f`, switch on |
|---|---:|---:|
| Global barriers planned per 16 calls | 16 | 13 |
| Resource transitions / resource UAV barriers | 0 / 0 | 2 / 2 |
| Median planning time per 1,024 calls | 4.980 µs | 37.959 µs |

The optimizer removed global synchronization from **3 of 16 synthetic calls (18.75%)**. Thirteen stayed global: five genuine, mixed or ineligible dependencies, three unresolved copies representing alias, twin and missing cases, three failed tracked-state or legal-state checks, one duplicate copy, and one legacy host-list case. The global masks for those cases matched the legacy parser, and direct/thin results matched on masks and scoped counts.

Apple M5, CPU only, four paired A/B/B/A blocks. CPU planning cost increased by **676.38% paired** (95% CI +505.69% to +895.19%, baseline drift −9.3%). These costs exclude native state locks, actual host resource lookup and execution. The case mix determines the measured narrowing rate.

```sh
./tools/benchmark-suite/run compare dc9b7b57794b5fc74e18cece2430799f9e85f04c a56159fceb65adca62f288def04da1b43becdd45 \
  --cpu-only --suite sync --profile standard --blocks 4 \
  --base-env VICTORY_TEXTURE_BARRIERS=0 --cand-env VICTORY_TEXTURE_BARRIERS=1 \
  --out local/benchmarks/pr408-barrier-planning
```

## Hardware validation

Please A/B the same RT-enabled route with the switch off and on under Windows D3D12 and Linux/vkd3d-proton on RDNA 3/4. Use the D3D12 debug layer and GPU-based validation for state and dependency checks, and capture image parity and barrier counts. GPU or gameplay performance has yet to be measured.

### Final-head CI update

At `7a516fed95ea9cf464ef8ae2f4316e4f992b8c51`, Windows MSVC `cargo check --locked -p victory-gpu --all-targets --features diagnostics` and 5 targeted tests (waits::tests (one ignored)) passed, with zero test failures ([audit](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47438443784)). The upstream merge snapshot also passed asset policy; with the independent repository-wide policy fix #528 applied, all four switch tests pass ([verification](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47440075807)). No dependency on #528 for runtime behavior. Hardware/gameplay verification and any remaining checklist items are still open for review. Ready for review does not imply those are completed.


### Queue refresh — 2026-12-05

Merged upstream main `b581f7e0a8086158953a64068ba29305d5450d68` into the existing branch without rewriting history. New head: `79ab07813d4365f833b3e152db88c1aec81dab5a`. No statistically established gameplay improvement.

[Fresh pinned CI audit](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47466412636) is the verification record for this revision; previous tests apply to the previously stated heads. #528 remains a separate policy prerequisite, not a runtime dependency. No new gameplay or GPU timing claim.


### Current upstream reconciliation — fd5767f (2026-12-05)

Preserves upstream CountBatch and batched translation statistics as well as scoped texture lifetime checks. Ten focused Windows wait/thin-list tests pass (one additional test ignored) and production all-targets diagnostics compilation passes. This is a conflict resolution, not new performance acceptance: the previous CPU planning regression and lack of demonstrated gameplay gain remain blockers. Keep opt-in and hold performance integration pending a measured net win. [CI](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47577257669).

Current merge base: `8c4e663`. GitHub reports mergeable/clean. [Unchanged upstream Windows control](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47577277910) reproduces the existing descriptor PSO failure. No force-push or upstream merge.

---

# PR #402 — perf(shader): eliminate duplicate idoms, hash lookups, and BDD scratch allocations

## What this does

eliminate duplicate idoms, hash lookups, and BDD scratch allocations.

## Checks

- N/A: intended behavior-preserving compiler optimization, not new runtime behavior; keep parity checks explicit.
- N/A: no new or changed switch.
- [x] No unrelated cleanup: Single structure/BDD optimization file.
- [ ] A test must exercise the change: `bdd_work_reuse_and_given_if_not_implied_match_reference` and wave/WQM regression tests; 299 previously passing. Pre-change comparison pending.
- [x] Queue checked on 2026-12-04: #468 adds a structure module; #399/#404 optimize adjacent stages. Check rebase and parity.
- [ ] Run `cargo xtask policy` on the final revision; no new game assets or build output intended.

## Verified

Existing measurements and commands are retained below at their original revisions. No fresh compile, policy or hardware test is claimed by this metadata review.

## Cost

CPU-only results below; no GPU or gameplay result.

---

## Detailed implementation and historical validation

## Summary

Eliminates redundant dominator recomputation, hash lookups, and per-call BDD scratch allocations in `victory_shader::structure` (`crates/victory-shader/src/structure.rs`) while producing **byte-for-byte identical structured output, raw BDD node tables, and DXIL** (`equivalence = identical` across all `shaders/*` and `descriptors/*` workloads).

### Changes (`crates/victory-shader/src/structure.rs`)

- **Single `ir::idoms` pass in `Lanes::new()`:** Reuses the immediate dominator tree computed by `crate::ir::idoms` for both the reducibility check (`dominates` / `lca_idom`) and `compute_active`, eliminating the duplicate `compute_idoms` fixed-point pass.
- **Direct-indexed `DefLoc` table (`Lanes::locs`):** Replaces `defs: Map<Value, (usize, usize)>` and `phis: Map<Value, (usize, usize)>` hash maps with a single dense `Value`-indexed `Vec<DefLoc>` (`Inst(u32, u32)` / `Phi(u32, u32)`).
- **`Fx`-hashed sets & dense block flags:** Replaces internal SipHash `HashSet`s (`within`, `unresolved`, `derived_phis`, `phi_join_ids`, `scc_every`, `check_joins::seen_derived`, `finish::split`) with `Set<T>` (`BuildHasherDefault<Fx>`), and stores dense `wide_flags`/`helped_flags: Vec<bool>` on `Lanes` so `edge()` and `compute_active()` avoid repeated hash probes.
- **Reusable BDD scratch buffers (`BddWork`):** Carries reusable `memo_pair`, `memo_node`, `assign`, generation-stamped `seen_nodes`/`seen_atoms`, and `vars`/`stack` across `paths` (`forget_with`), `check_joins` (`implies_with`/`disjoint_with`), `join`, `helped_now` (`alone_with`), `step`, and `finish` (`given_if_not_implied`/`given_with`), eliminating per-call `HashMap` allocations and avoiding duplicate `implies` evaluation per guard transition in `finish()`.
- **Consecutive `EXEC` cache (`masks_in_order`) preserving exact semantics:** Caches `last_exec: Option<(Key, Bool)>` within each block and deduplicates consecutive identical `runs` entries while keeping `inst.read(Reg::S(EXEC)).is_some()` as the outer gate (`None => Bool::TRUE` for wave64 partial `exec_lo` reads such as `s_wqm_b32`). Removes `args.clone()` in `check_joins()` and `runs.clone()` in `helped_now()`.
- **Fresh BDD state after WQM discovery (`structure_wide`):** Retains fresh `L = Lanes::new(program)` reconstruction after WQM discovery completes (`l.add_helped(&helped); l.whole = !helped.is_empty()`), guaranteeing identical raw BDD tables and `Bool` IDs on kept-`s_wqm` shaders with empty or nonempty `helped` sets.
- **Unit & regression tests:** Added `bdd_work_reuse_and_given_if_not_implied_match_reference`, `wave64_partial_exec_read_after_non_true_mask_tracks_active`, `wave32_and_full_wave64_exec_reads_track_masks_and_guards`, `kept_wqm_with_empty_helped_uses_fresh_bdd_state`, and `kept_wqm_with_nonempty_helped_marks_whole_and_helped`.

## Benchmarks (CPU-Only Synthetic Suite, Apple M5 macOS)

Paired A/B/B/A (`1152b9c` vs `b988f16`, `--offline --cpu-only --profile standard --blocks 4 --suite shaders,descriptors`, 8 runs/side) via `tools/benchmark-suite`:

| Benchmark | `1152b9c` (ms) | `b988f16` (ms) | Change | p-value | 95% CI | Equivalence | Classification |
|---|---:|---:|---:|---:|---|---|---|
| `descriptors/shader_resource_tracking` | 1.137 | 1.079 | **−5.19%** | 0.0010 | [−6.42%, −3.95%] | `identical` | Improvement |
| `shaders/structurise_guard_runs` | 9.496 | 9.223 | **−3.06%** | 0.0171 | [−5.04%, −1.05%] | `identical` | Improvement |
| `descriptors/copy_span_index` | 0.022 | 0.022 | −1.19% | 0.0125 | [−1.89%, −0.49%] | `identical` | No significant difference |
| `shaders/guest_load_clusters` | 6.966 | 6.885 | −1.19% | 0.0110 | [−1.85%, −0.52%] | `identical` | No significant difference |
| `shaders/guest_load_clusters_extended` | 5.175 | 5.096 | −1.48% | 0.0013 | [−1.88%, −1.08%] | `identical` | No significant difference |
| `shaders/uniform_smem_and_wide_loads` | 4.155 | 4.110 | −1.19% | 0.0001 | [−1.33%, −1.06%] | `identical` | No significant difference |
| `shaders/node_probe_emit` | 1.086 | 1.084 | −0.18% | 0.5736 | [−1.07%, +0.72%] | `identical` | No significant difference |
| `shaders/uniform_guest_loads` | 1.445 | 1.430 | −1.13% | 0.0319 | [−2.06%, −0.19%] | `identical` | Inconclusive |
| `shaders/translate_corpus` | 2.640 | 2.564 | −0.73% | 0.7060 | [−6.17%, +5.02%] | `identical` | Inconclusive |
| `descriptors/d3d12x_heap_and_copy`, `shaders/gpu_execute` | - | - | - | - | - | n/a | Unsupported in `--cpu-only` |

*Note:* `shaders/structurise_guard_runs` measures `spill::build` (`ir::build`) and `structure::structure` together, so `ir::build` dominates wall time on flat guard sequences.

## Verification & Reproducibility

- **Unit & regression tests (`victory-shader`):**
  ```sh
  cargo test --offline -p victory-shader
  ```
  `299 passed; 0 failed; 2 ignored` (on macOS; Windows D3D12 emit tests are Windows-only).
- **Differential verification vs `1152b9c`:** Canonical dump comparison of raw `bools.nodes`, `bools.atoms`, `Bool` IDs (`exits`, `guards`, `masks`, `highs`, `paired_masks`, `phi_masks`, `scc_some`), `active`, `wide`, `helped`, and `wave_any` across wave64 partial `exec_lo` reads, wave32/wave64 full `EXEC` reads, consecutive identical `EXEC` reads, and kept `s_wqm` with empty and nonempty `helped` sets matched **byte-for-byte**.
- **Benchmark Suite command:**
  ```sh
  ./tools/benchmark-suite/run compare 1152b9c b988f16 --offline --cpu-only --profile standard --blocks 4 --suite shaders,descriptors
  ```

## Known Limitations

- CPU-only benchmarks on Apple M5 macOS measure shader translation/structuring and descriptor tracking; native Windows D3D12 shader translation and GPU execution are not exercised by `--cpu-only` runs.
- Structured output and DXIL are unchanged relative to `1152b9c`, so steady-state GPU runtime of cached shaders is unchanged.


### Follow-up review fixes (2026-12-04)

Head: `4b33fe65beecbc75f378b71f4888a7d994a788f2`.

Include live-in SSA values in the definition table's domain and document the block-local lifetime of the last EXEC memo relative to BDD garbage collection. The requested mechanical/memo split and differential real-shader evidence remain separate review work.

Pinned [CI audit](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47438443784) started for this revision. Final-head compilation, tests and policy results are pending; historical measurements have not been relabelled.


### Queue refresh — 2026-12-05

Merged upstream main `b581f7e0a8086158953a64068ba29305d5450d68` into the existing branch without rewriting history. New head: `182e47869d0430cac3f3fb879693255eddbfc35b`. Review split staged separately at `a6ca7d39ce62871b8acaf7623b0eba989d9435c1` (mechanical-only). The original PR remains intact until the isolated candidate is validated.

[Fresh pinned CI audit](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47466412636) is the verification record for this revision; previous tests apply to the previously stated heads. #528 remains a separate policy prerequisite, not a runtime dependency. No new gameplay or GPU timing claim.



### Review follow-up

The mechanical split is now open as #545. It passed 298 shader tests; two were ignored. The audit’s inherited launcher documentation failure is tracked in #528.


### Post-review follow-up — 2026-12-05

Head: `e4391d3a3c2238e6c074910755b58f537f2eec22`.

The sparse SSA fallback from the mechanical split #545 is now also applied here: unreachable blocks and the NONE sentinel use separate instruction/phi maps, with two targeted regressions. Ordinary SSA retains dense lookup. Historical timings and DXIL comparisons do not describe this new head.

[Fresh pinned debug/release CI](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47499397549) started. The isolated review alternatives remain #545–547; do not merge overlapping original and split changes blindly.


### PRC follow-up (2026-12-05)

The mechanical structural-table/dominator slice #545 is merged. I isolated only the remaining BDD scratch changes on [8e7bcc4](https://github.com/tommiehansen/VIctory-xmem/commit/8e7bcc48aae1db3ea00d08754c596db2add38e53) against current main. Two Standard paired comparisons found no significant gain (structurisation +1.44% and +0.85%; supported output digests identical). [CI](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47577544858). Parking the residual rather than duplicating merged code or recommending a no-gain change. Original PR remains unchanged at source level.

---

# PR #381 — perf(gpu): check clean guard ranges one bitmap word at a time

## Follow-up — clean-range benchmark coverage restored

[Standard comparison](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47507523617/job/145635097937) at `b581f7e` vs `f66910f` (four ABBA blocks, Linux CPU-only):

| Workload | Base (ms) | Candidate (ms) | Paired time change | Equivalence |
|---|---:|---:|---:|---|
| Clean ranges | 0.070 | 0.005 | **−93.29%** | Identical |
| Mixed ranges | 0.070 | 0.004 | **−94.80%** | Identical |

The adapter now recognizes the production `covers_or_empty` predicate. The comparison completed successfully, but the separate coverage assertion failed because it used the unqualified workload name; this is a harness-check failure, not a production correctness failure. Follow-up audit corrects the identifier and additionally verifies implementation identity and correctness digests. These are synthetic bitmap predicate timings, not frame-time savings.

---

## Standard benchmark — 2026-12-05

[CPU-only Standard audit](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47503640056/job/145622974695) · `b581f7e` vs `f66910f`.

| Workload | Baseline (ms) | Candidate (ms) | Result |
|---|---:|---:|---|
| Clean watch ranges | 0.084 | — | Candidate unsupported |
| Mixed watch ranges | 0.085 | — | Candidate unsupported |
| Asking ranges | 0.017 | 0.017 | No significant difference |

The job passed, but the relevant optimized clean/mixed range workloads were not measured on the candidate. No new performance claim; harness coverage must be fixed.

---

## What this does

check clean guard ranges one bitmap word at a time.

## Checks

- N/A: equivalent clean-range predicate optimization; boundary oracle matched both measured revisions.
- N/A: no new or changed switch.
- [x] No unrelated cleanup: Single watch predicate subject.
- [ ] A test must exercise the change: Boundary oracle deliberately passes both implementations; need performance/work-count sensitivity test on current head.
- [x] Queue checked on 2026-12-04: #312 scopes separate write-watch queries; #513 changes watch lock contention. Review integration.
- [ ] Run `cargo xtask policy` on the final revision; no new game assets or build output intended.

## Verified

Existing measurements and commands are retained below at their original revisions. No fresh compile, policy or hardware test is claimed by this metadata review.

## Cost

Synthetic predicate −94.89% to −95.94%, with drift; no live guard/FPS timing.

---

## Detailed implementation and historical validation

## Problem

The write-watch guard checks whether a view range is already clean before taking the more expensive path. The current predicate walks every set bit to count it. Upstream documents workloads with about 150,000 view blocks queried in a frame, nearly all clean.

## Change and correctness

Reuse the existing masked bitmap-word scan, with the same sequentially consistent word loads as the set-bit iterator. A covered word needs one comparison, and a missing bit can send the request to the existing slow path immediately. The scan preserves partial-word masks, missing-piece behavior and the empty-range result. The shared guard lock and subsequent `BESIDE` check remain in their original order. No shader, mapping, reset, protection or queue behavior is changed. The implementation is derived from the existing in-tree bitmap and guard code.

## Validation

Apple M5, macOS ARM64, Bench Suite Standard, four paired A/B/B/A blocks. Each timed sample checks 64 ranges of 2,784 blocks. The fixture extracts the corresponding production bitmap and the predicate called by `guard` from each revision.

| CPU predicate | `45591b0` | `19f71f9` | Paired change (95% CI) |
|---|---:|---:|---:|
| All ranges clean | 64.833 µs | 3.000 µs | −94.89% (−96.44% to −92.66%) |
| One quarter of ranges contain a missing bit | 64.251 µs | 2.375 µs | −95.94% (−97.45% to −93.53%) |

Both result digests matched. The exhaustive local boundary oracle passed for both revisions, including empty ranges, missing bits and word and bitmap-piece boundaries. The production snapshots compiled the relevant portable code. Asset policy and Git whitespace checks passed. Candidate microseconds had high relative variance, and clean baseline drift was +5.5%.

```sh
./tools/benchmark-suite/run compare 45591b0f6daf6f5d2a738307d72713428c958633 19f71f969f227fb2505797a9109b0642ba47d6f5 \
  --cpu-only --suite sync --profile standard --blocks 4 \
  --out local/benchmarks/phase7-watch-clean-bitmap
```

The two workloads are provided by Benchmark Suite PR #322. They time the clean-range predicate and exclude the rest of `guard`, lock contention and Windows write-watch calls. Hardware benchmarking was unavailable. Please test matched RT-enabled native routes on RX 9060 XT 16 GB at 1080p and RX 9070 XT at 1440p, with frame generation off, and compare guard CPU time, copy correctness and P99. No gameplay FPS change is inferred.

The benchmark workload is committed at [`7d2ad97`](https://github.com/tommiehansen/VIctory-xmem/commit/7d2ad97) in PR #322. Upstream `1152b9c` still has the benchmarked baseline `watch.rs`, and GitHub reports a clean merge against that revision.


### Follow-up review fixes (2026-12-04)

Head: `4634589b6be95cc5f67336663f64109042a13170`.

Name the empty-range semantics explicitly (`covers_or_empty`). Added `clean_range_word_scan_matches_set_bit_count`, comparing against the original set-bit count across word and piece boundaries, absent pieces, holes and empty ranges.

Pinned [CI audit](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47438443784) started for this revision. Final-head compilation, tests and policy results are pending; historical measurements have not been relabelled.


### Queue refresh — 2026-12-05

Merged upstream main `b581f7e0a8086158953a64068ba29305d5450d68` into the existing branch without rewriting history. New head: `f66910f888999fc362a73b11fa7df368783eb535`. Live before/after watch tally still needed.

[Fresh pinned CI audit](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47466412636) is the verification record for this revision; previous tests apply to the previously stated heads. #528 remains a separate policy prerequisite, not a runtime dependency. No new gameplay or GPU timing claim.


---

# PR #356 — feat(gpu): adapt guest VRAM room with hysteresis and delayed-release damping

## Standard benchmark — 2026-12-05

[Reproducible CI result](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47503640056/job/145622974553) · head `7be46b2cdadc` · Linux hosted CPU-only, Standard, four ABBA blocks (8 runs per arm).

| Workload | Baseline (ms) | Candidate (ms) | Time change | Verification |
|---|---:|---:|---:|---|
| VRAM pressure budget | 0.003 | 0.052 | +1697.20% | Structurally valid; regression |
| Migration planning | 0.143 | 0.143 | +0.00% | Identical; no significant difference |

Baseline `b581f7e`; `VICTORY_POOL_PRESSURE_BUDGET=0` vs candidate `1`. Roughly 49 µs additional cost in the synthetic budget workload; this is not a frame-time estimate. Adaptive policy benefit needs hardware testing.

Negative values indicate reduced CPU time. Synthetic workloads, not gameplay FPS.

---

## What this does

adapt guest VRAM room with hysteresis and delayed-release damping.

## Checks

- [ ] Off-by-default and main parity: Off by default; reviewer-reported alternating-tick telemetry mismatch and zero usage corrected; controller regression passed, live telemetry validation remains.
- [ ] Docs move with code: settings documentation is present; F1 menu exposure is deferred until the upstream menu reorganization is incorporated. The experimental switch remains available via the command line.
- [x] No unrelated cleanup: Controller and its residency wiring only.
- [ ] A test must exercise the change: Six controller tests passed, including the new interpass/zero-usage regression; explicit fail-before and live integration evidence remain.
- [x] Queue checked on 2026-12-04: Supersedes fork tommiehansen/VIctory-xmem#3; independent of #303. Overlap with #398/#522/#369 residency policies.
- [ ] Run `cargo xtask policy` on the final revision; no new game assets or build output intended.

## Verified

Current review head: `1aaf0304bf81ec31ca2dbe5aa7500c0b79058267`. Existing measurements and commands are retained below at their original revisions. No fresh compile, policy or hardware test is claimed by this metadata review.

## Cost

Synthetic trace reductions in evictions; live VRAM pressure, frame timing and integration correctness remain open.

---

## Detailed implementation and historical validation

## Problem
On unified-memory RADV GPUs, `um.vram` currently sets a static `baseline_room` (`(reached - 12 GiB).max(1 GiB)`), which leaves usable guest VRAM unpromoted when host memory usage drops (for example under compaction/tight placement in #342/#306/#323/#328) and relies strictly on the fixed `LOW` (384 MiB) emergency threshold when RT structures or textures spike.

A stateless adaptive loop (such as the earlier fork experiment `tommiehansen#3`) also has three failure modes:
1. **Cut/grow oscillation** during alternating RT/texture bursts.
2. **Double-cutting under delayed GPU release**, where eviction has already lowered guest `LIVE_VRAM` while DXGI/driver residency telemetry still reflects unretired allocations.
3. **Oversized-cap lag**, where `old_room - 256 MiB` idles far above `LIVE_VRAM` if competition arrives before the guest working set fills `old_room`.

## Changes
- `crates/victory-gpu/src/um/pressure_budget.rs`: Add pure-Rust `PressureController` and `PressureSample`, gated behind opt-in **`VICTORY_POOL_PRESSURE_BUDGET=1`** (off by default):
  - **Independent headroom (`min`, never sum):** Uses `min(total_vram - physical_used, process_budget - process_usage)`, honoring `VICTORY_VRAM_BUDGET_MB`.
  - **Hysteresis & cooldown:** Cuts refresh `CUT_COOLDOWN = 8` waves and reset `healthy_streak`; growth (`+64 MiB`, up to `baseline + 1024 MiB`) requires `cooldown == 0`, `GROW_STREAK = 4` consecutive waves above `RESERVE + 1024 MiB`, and live utilization within `128 MiB` of `room`.
  - **Delayed-release damping:** When `free` is in `[LOW, RESERVE)` and `live` already dropped by at least `64 MiB` since the last wave during cooldown, hold `room` steady for driver retirement instead of double-cutting; hard pressure below `LOW` still cuts immediately.
  - **Live-anchored bounded eviction:** Clamps cuts relative to `live.saturating_sub(256 MiB)` and `[baseline.saturating_sub(2048 MiB).max(baseline.min(256 MiB)), baseline + 1024 MiB]`.
  - **Safe telemetry fallback:** Resets cleanly to fixed `baseline_room` whenever adapter/process telemetry is `None` or zeroed.
- `crates/victory-gpu/src/um/residency.rs`, `crates/victory-gpu/src/um.rs`, `docs/SETTINGS.md`: Wire `PressureController` into `govern()`/`tick()` and document `VICTORY_POOL_PRESSURE_BUDGET`.

**Independence & interactions:** Branched cleanly from `main` without requiring #303 (CPU-aware page ranking) or the #342 RayQuery stack (#262/#274/#306/#323/#328). Complementary to #342: when #306/#323/#328 reclaim host/BVH VRAM, sustained headroom can lift guest residency room; when RT/textures expand temporarily, adaptive cuts leave room ahead of `LOW`.

## Verification & Deterministic Multi-GPU Traces (8 / 12 / 16 / 24 GiB)
### 1. Unit tests (`rustc --edition 2024 --test crates/victory-gpu/src/um/pressure_budget.rs`)
- **5 passed, 0 failed** covering: 8/12/16/24 GiB floor/ceiling bounds, oscillation resistance across 40 alternating spikes, delayed-release damping vs `< LOW` emergency cuts, oversized-cap immediate response (`4096 -> 2304 MiB` at `live = 2560 MiB`), and missing/zero telemetry resets + `min(physical, process)` headroom.

### 2. Deterministic synthetic traces (comparing Fixed `main`, Fork PR #3 `cfa3bab`, Improved `PressureController`)
- **Trace 1 — Spiky RT + Texture competition (96 waves, periodic 1.4 GiB spikes, metrics: evicted MiB / cut↔grow reversals / waves < LOW):**
  | VRAM | Fixed `main` | Fork PR #3 (`cfa3bab`) | Improved `PressureController` |
  |---|---:|---:|---:|
  | 8 GiB | 0 MiB / 0 / 0 | 2096 MiB / 18 / 1 | **624 MiB / 8 / 1** |
  | 12 GiB | 0 MiB / 0 / 0 | 2096 MiB / 18 / 1 | **624 MiB / 8 / 1** |
  | 16 GiB | 0 MiB / 0 / 0 | 1648 MiB / 17 / 0 | **368 MiB / 8 / 0** |
  | 24 GiB | 0 MiB / 0 / 0 | 112 MiB / 1 / 0 | **112 MiB / 0 / 0** |
- **Trace 2 — Delayed driver release (2-wave GPU retirement lag, 32 waves):**
  | VRAM | Fork PR #3 (`evict / min_room`) | Improved (`evict / min_room`) |
  |---|---:|---:|
  | 8 GiB | 640 MiB / 256 MiB | **480 MiB / 416 MiB** |
  | 12 GiB | 640 MiB / 256 MiB | **480 MiB / 416 MiB** |
- **Trace 3 — Sustained headroom (compaction scenario, 96 waves, Fixed vs Improved):**
  | VRAM | Fixed (`final room / promoted`) | Improved (`final room / promoted`) |
  |---|---:|---:|
  | 8 GiB | 1024 MiB / 256 MiB | **1664 MiB / 896 MiB** |
  | 12 GiB | 1024 MiB / 256 MiB | **1664 MiB / 896 MiB** |
  | 16 GiB | 4096 MiB / 1024 MiB | **4736 MiB / 1664 MiB** |
  | 24 GiB | 12288 MiB / 3072 MiB | **12352 MiB / 3072 MiB** |
- **Trace 4 — Transient telemetry dropout (waves 16..20 `None`):** 0 waves `< LOW` across all 4 sizes; clean reset & recovery.
- **Controller CPU cost (`rustc -O`, A/B/B/A 8 blocks):** `4.14 ns/pass` (`2.12 ns/pass` for stateless PR #3).

### 3. Build & policy checks
- Cross-target `cargo check -p victory-gpu --all-targets --target x86_64-pc-windows-msvc` (standard and `--features diagnostics`, with `libmimalloc-sys` check shim + `blake3/pure`): **passed with 0 errors and 0 warnings**.
- `cargo --offline xtask policy --staged`: **asset policy: 4 files ok**.
- `cargo test --offline -p xtask -- switches`: `VICTORY_POOL_PRESSURE_BUDGET` and `VICTORY_VRAM_BUDGET_MB` clean (only the 4 pre-existing shell-only switches from `main` flagged).

## Limitations
- Verified via pure-Rust controller unit tests, deterministic synthetic residency traces, and Windows cross-target type-checking on Apple M5 (macOS ARM64). Live Windows/RADV DXGI telemetry, unified-memory migration latency, and gameplay frame times (with and without #342 / #303) require external AMD GPU hardware.

### Pass 2B — controller cost and telemetry dropout

Apple M5, CPU only, Standard profile, four interleaved A/B/B/A blocks. The baseline uses fixed room; the candidate enables `VICTORY_POOL_PRESSURE_BUDGET=1`.

| Fixture | Baseline | Candidate | Paired result |
|---|---:|---:|---|
| `residency/vram_pressure_budget`, 8,192 samples per trace | 0.002084 ms | 0.033458 ms | +0.031374 ms per trace; +1530.62% (95% CI +1418.72% to +1650.76%) |
| `residency/migration_planning` | 0.092375 ms | 0.092709 ms | Inconclusive |
| `residency/migration_planning_all_fit` | 0.236250 ms | 0.234125 ms | Inconclusive |
| `residency/um_page_migration` | — | — | Unsupported in CPU-only mode |

The fixed path reads a constant cap. The adaptive path executes the production controller for each synthetic sample. The timing measures that additional CPU work and excludes driver telemetry calls and real migration. Bounds, cut/growth/cooldown behavior and missing-telemetry decisions passed the fixture oracle. The synthetic residency-policy results above are separate from this timing. Live VRAM residency, PCIe traffic, driver retirement and in-game frame-time stability remain unverified.

`8204449` fixes the production early return on missing physical telemetry. With the opt-in switch enabled, failed or zero-total physical samples now clear the adaptive cap and hysteresis and skip that tick's migration. On recovery, the controller starts from the fixed baseline. The controller implementation timed below is unchanged. All five controller tests passed after the fix. The current head's Windows-target Cargo check stopped in `libmimalloc-sys` and `blake3` because the native MSVC SDK/toolchain was unavailable on this macOS host. The earlier type-check above applies to the earlier head.

```sh
./tools/benchmark-suite/run compare 45591b0f6daf6f5d2a738307d72713428c958633 52eba55946a1c1482ed69e32a97b5e0e5ddcbc21 \
  --cpu-only --suite residency --profile standard --blocks 4 \
  --cand-env VICTORY_POOL_PRESSURE_BUDGET=1 --out local/benchmarks/pass2b-356
rustc --edition 2024 --test crates/victory-gpu/src/um/pressure_budget.rs -o /tmp/victory-pressure-tests
/tmp/victory-pressure-tests
```


**Pending:** GitHub reports a merge conflict; resolve against main before ready.


### Follow-up review fixes (2026-12-04)

Head: `1aaf0304bf81ec31ca2dbe5aa7500c0b79058267`.

The pressure controller now accepts zero process usage when the capacity and process budget are present. It retains the last valid process headroom between migration passes, combines it with fresh physical headroom on every tick, and clears cached telemetry on reset. New test: `zero_usage_and_interpass_headroom_remain_consistent`. The historical five-test results above predate this change.

Pinned [CI audit](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47438443784) started for this revision. Final-head compilation, tests and policy results are pending; historical measurements have not been relabelled.


### Final-head CI update

At `1aaf0304bf81ec31ca2dbe5aa7500c0b79058267`, Windows MSVC `cargo check --locked -p victory-gpu --all-targets --features diagnostics` and 6 targeted tests (pressure_budget::tests) passed, with zero test failures ([audit](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47438443784)). The upstream merge snapshot also passed asset policy; with the independent repository-wide policy fix #528 applied, all four switch tests pass ([verification](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47440075807)). No dependency on #528 for runtime behavior. Hardware/gameplay verification and any remaining checklist items are still open for review. Ready for review does not imply those are completed.


### Queue refresh — 2026-12-05

Merged upstream main `b581f7e0a8086158953a64068ba29305d5450d68` into the existing branch without rewriting history. New head: `7be46b2cdadc5b843fbd8bcf53b25a3b25199a90`. 

[Fresh pinned CI audit](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47466412636) is the verification record for this revision; previous tests apply to the previously stated heads. #528 remains a separate policy prerequisite, not a runtime dependency. No new gameplay or GPU timing claim.


---

# PR #352 — perf(shader): prove uniform shifted addresses and share wide SMEM page lookups

## Standard benchmark — 2026-12-05

[Reproducible CI result](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47503640056/job/145622974558) · head `602f4ee56a5b` · Linux hosted CPU-only, Standard, four ABBA blocks (8 runs per arm).

| Workload | Baseline (ms) | Candidate (ms) | Time change | Verification |
|---|---:|---:|---:|---|
| Uniform SMEM and wide loads | 8.645 | 7.699 | −11.04% | Structurally valid; semantics unverified |

Baseline `b581f7e`; uniform and cluster guest loads enabled on both arms. CPU translation only; other measured workloads showed no significant difference or inconclusive results.

Negative values indicate reduced CPU time. Synthetic workloads, not gameplay FPS.

---

## What this does

Prove uniform shifted addresses and share wide SMEM page lookups.

## Checks

- [ ] Off-by-default and main parity: Existing opt-in uniform/clustering flags remain off; rejected cases byte-identical in reported fixture; verify off-path on updated base.
- [x] Docs move with code: Updated existing settings descriptions for uniform shifts and wide loads; upstream already exposes these switches in menu.
- [ ] No unrelated cleanup: Two related scalar guest-load improvements; consider splitting if review requires.
- [ ] A test must exercise the change: `only_a_proven_user_buffer_can_supply_uniform_guest_addresses`, `wide_smem_and_uniform_shifted_guest_loads`; prior 295 tests passed; rerun and explicit fail-before pending.
- [x] Queue checked on 2026-12-04: #351/#467 touch same lowering/cache; #518 proposes cluster default-on. Independent branch, reconcile before landing.
- [ ] Run `cargo xtask policy` on the final revision; no new game assets or build output intended.

## Verified

Current review head: `25a11376ea1eade215584ca9fb4e78d326446c4d`. Existing measurements and commands are retained below at their original revisions. No fresh compile, policy or hardware test is claimed by this metadata review.

## Cost

Fewer generated handles for wide SMEM; no AMD runtime timing.

---

## Detailed implementation and historical validation

## Problem
1. Under `VICTORY_UNIFORM_GUEST_LOADS=1` (#302), `Module::uniform_user_address` allowed `Add`/`Sub`/`Mul`/`And`/`Or`/`Xor` and `Cmp`/`Cast`/`Select`, but excluded bit shifts (`Bin::Shl`, `Bin::LShr`, `Bin::AShr`). Scalar address expressions built from user-data root constants via `s_lshl_b32`, `s_lshr_b32`, `s_ashr_i32`, or `s_lshl{1..4}_add_u32` fell back to `nonuniform = true`.
2. In `Lower::memory_smem`, wide guest-memory scalar loads (`s_load_dwordx8`, `s_load_dwordx16`) emitted an independent `address_plus` + `memory_view` directory lookup and heap handle for every 4-dword chunk (`2` lookups/handles for `x8`, `4` for `x16`), even when the address alignment proves the entire `count * 4`-byte range fits within a single 64 KiB guest page.

## Changes
- `crates/victory-shader/src/emit/bitcode.rs`: Allow `Bin::Shl | Bin::LShr | Bin::AShr` inside `uniform_user_address` (both operands must still prove dispatch-uniform within the existing walk budget of 32).
- `crates/victory-shader/src/emit/lower.rs`: Under `VICTORY_CLUSTER_GUEST_LOADS=1`, when `count > 4` in `memory_smem` and `one_guest_page(bits, residue, offset, u32::from(count))` proves single-page bounds (after incorporating any `soffset`), emit one shared `address_plus` + `memory_view` (preserving `count.div_ceil(4)` fault notes) and reuse the handle across all 4-dword `rawBufferLoad.f32` chunks. Unproven or page-crossing accesses keep the exact original per-chunk emission.
- `crates/victory-shader/src/emit/mod.rs`: Add `#[cfg(test)] TEST_UNIFORM_GUEST_LOADS` override for deterministic unit testing.
- `crates/victory-gpu/src/shader_cache.rs`: Update the two opt-in cache keys (`uniform guest scalar load handles v2` and `bounded guest global load clusters smem-wide`), leaving default translation and `TRANSLATOR_VERSION` unchanged.

## Verification
### Unit tests (`cargo test -p victory-shader --lib`)
- **Result:** 295 passed, 0 failed, 2 ignored.
- Updated `emit::bitcode::tests::only_a_proven_user_buffer_can_supply_uniform_guest_addresses` to cover `Shl`/`LShr`/`AShr` acceptance for proven user-data operands and rejection when shifted by a non-uniform operand.
- Added `emit::lower::tests::wide_smem_and_uniform_shifted_guest_loads`:
  - Shifted user-data `s_load_dword` (`s_lshl_b32 s6, s0, 4`): `nonuniform_handles` **1 → 0** (`VICTORY_UNIFORM_GUEST_LOADS=1`), while a non-uniform shift stays **1 → 1** with identical DXIL.
  - Aligned `s_load_dwordx8` (`VICTORY_CLUSTER_GUEST_LOADS=1`): `nonuniform_handles` **2 → 1**, smaller DXIL.
  - Aligned `s_load_dwordx16` (`VICTORY_CLUSTER_GUEST_LOADS=1`): `nonuniform_handles` **4 → 1**, smaller DXIL.
  - Page-crossing `s_load_dwordx8`: **2 → 2**, byte-identical DXIL.

### Benchmark Suite (`origin/main` `45591b0` vs `b188fd0`, A/B/B/A 8 runs/side, `--suite shaders --cpu-only`, `VICTORY_UNIFORM_GUEST_LOADS=1 VICTORY_CLUSTER_GUEST_LOADS=1`)
| Benchmark | Baseline (ms) | Candidate (ms) | Change | p-value | Equivalence | Classification |
|---|---:|---:|---:|---:|---|---|
| `shaders/guest_load_clusters` | 5.793 | 5.651 | -2.35% | 0.0275 | identical | Improvement |
| `shaders/node_probe_emit` | 1.099 | 1.094 | -0.49% | 0.0533 | identical | No significant difference |
| `shaders/structurise_guard_runs` | 9.599 | 9.745 | +1.97% | 0.0667 | identical | Inconclusive |
| `shaders/translate_corpus` | 2.269 | 2.238 | -1.27% | 0.5772 | identical | Inconclusive |
| `shaders/uniform_guest_loads` | 1.522 | 1.474 | -3.35% | 0.0044 | identical | Improvement |
| `shaders/gpu_execute` | - | - | - | - | n/a | Unsupported (`--cpu-only`) |

*(Note: Because the candidate changes only DXIL handle/lookup generation on shifted user-data SMEM and `x8`/`x16` guest SMEM, compile-time differences on existing unchanged synthetic fixtures reflect host CPU translation speed only.)*

Reproducible commands:
```sh
cargo test -p victory-shader --lib
./tools/benchmark-suite/run compare origin/main perf/shader-wide-smem-uniform-shifts --suite shaders --cpu-only --base-env VICTORY_UNIFORM_GUEST_LOADS=1 --cand-env VICTORY_UNIFORM_GUEST_LOADS=1 --base-env VICTORY_CLUSTER_GUEST_LOADS=1 --cand-env VICTORY_CLUSTER_GUEST_LOADS=1
```

## Limitations
- Verified in CPU-only mode on Apple M5 (macOS ARM64). Windows target compilation (`victory-gpu`), RADV ISA compilation, AMD GPU execution, and in-game frame times require external Windows/Linux AMD GPU hardware.

### Pass 2B — matched-switch shifted SMEM and wide loads

Apple M5, CPU only, Standard profile, four interleaved A/B/B/A blocks. Both revisions had uniform guest loads and clustering enabled. This isolates the change at `b188fd0`.

| Fixture | Baseline | Candidate | Paired change (95% CI) |
|---|---:|---:|---:|
| `shaders/uniform_smem_and_wide_loads` | 4.403 ms | 3.994 ms | −9.12% (−10.30% to −7.93%) |

Approximate 80% minimum detectable effect was 1.66%. No outlier blocks were flagged. All other CPU shader timing differences were inconclusive. The three qualifying cases emitted 7 → 3 directory loads, 1 → 0 nonuniform heap handles and 249 → 159 DXIL instructions. Guest raw-buffer loads stayed at five. The two rejection cases kept an identical digest. This establishes structural validity and reduced translation cost for the fixture. Shader execution, RADV ISA and frame-time effects remain unverified. The [independent review](https://github.com/lobomfz/VIctory-xmem/pull/352#issuecomment-7390493748) documents separate address-proof coverage and the shared WARP limitation.

```sh
./tools/benchmark-suite/run compare 45591b0f6daf6f5d2a738307d72713428c958633 b188fd09a99d2bbeb28f6741a808c9a9677ffd52 \
  --cpu-only --suite shaders --profile standard --blocks 4 \
  --base-env VICTORY_UNIFORM_GUEST_LOADS=1 --cand-env VICTORY_UNIFORM_GUEST_LOADS=1 \
  --base-env VICTORY_CLUSTER_GUEST_LOADS=1 --cand-env VICTORY_CLUSTER_GUEST_LOADS=1 \
  --out local/benchmarks/pass2b-352-matched
```


### Queue refresh — 2026-12-05

Merged upstream main `b581f7e0a8086158953a64068ba29305d5450d68` into the existing branch without rewriting history. New head: `602f4ee56a5b42ea3d55fafd0f67dfd29aa36ca9`. #351 and #352 still overlap textually; recheck the second against main after the first lands.

[Fresh pinned CI audit](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47466412636) is the verification record for this revision; previous tests apply to the previously stated heads. #528 remains a separate policy prerequisite, not a runtime dependency. No new gameplay or GPU timing claim.


### Standard CI raw-artifact follow-up (2026-12-05)

| Synthetic CPU workload | Base (ms) | Candidate (ms) | Paired time change |
|---|---:|---:|---:|
| Uniform SMEM and wide-load translation | 8.5506 | 7.6992 | −10.00% |

Descriptive CPU translation result only: transformed DXIL is structurally valid but semantic equivalence is unverified for this workload. Four complete ABBA blocks, eight runs per arm. Independently checked all 16 raw checkpoint revisions, per-run sample concatenation, medians and digests against results.json. The Python review gate incorrectly interprets `rounds=8` (runs per arm) as eight ABBA blocks; its automatic verdict remains inconclusive pending a harness fix. The CIs above, where stated, are the Rust report's per-workload estimates. Generic software Vulkan control passed with identical SPIR-V, not activation of this PR. No physical GPU or gameplay FPS claim. [Pinned CI/artifacts](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47512649200/job/145651188789).

### Current upstream reconciliation — 376aa90 (2026-12-05)

Reconciled wide SMEM/uniform shifts with the current guest-address and page-reuse APIs. Two Standard runs: targeted wide SMEM −2.35% (inconclusive) and −4.87% (improvement), changed shader output structurally valid, not semantically verified. Corpus +4.73% regression in first run was not reproduced in the second (−0.71%, nonsignificant). Linux full tests, Windows focused tests and production compilation passed; full Windows only fails the unchanged-main descriptor PSO test. Retain opt-in; further representative verification remains open. [CI](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47577540731) · [first comparison](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47577247764/job/145853300385).

Current merge base: `8c4e663`. GitHub reports mergeable/clean. [Unchanged upstream Windows control](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47577277910) reproduces the existing descriptor PSO failure. No force-push or upstream merge.

---

# PR #351 — perf(shader): cluster shifted, strided, and scalar-base guest loads

## Standard benchmark — 2026-12-05

[Reproducible CI result](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47503640056/job/145622974620) · head `a7cccd128d00` · Linux hosted CPU-only, Standard, four ABBA blocks (8 runs per arm).

| Workload | Baseline (ms) | Candidate (ms) | Time change | Verification |
|---|---:|---:|---:|---|
| Extended guest-load clusters | 10.770 | 8.041 | **−25.31%** | Structurally valid; semantics unverified |
| Guest-load clusters | 11.214 | 11.124 | **−0.91%** | Identical; no significant difference |

Baseline `b581f7e`; clustering enabled on both arms. CPU translation only; execution equivalence remains unverified for changed output.

Negative values indicate reduced CPU time. Synthetic workloads, not gameplay FPS.

---

## What this does

Cluster shifted, strided, and scalar-base guest loads.

## Checks

- [ ] Off-by-default and main parity: Existing opt-in clustering flag remains off; rejected cases were byte-identical in targeted tests.
- [x] Docs move with code: Updated existing settings description; upstream already exposes clustering in menu.
- [x] No unrelated cleanup: Single guest-load clustering expansion.
- [ ] A test must exercise the change: `known_bits_tracks_masked_shifts_lshr_xor_mul_and_sums`, `guest_load_clusters_accept_shifted_multiplied_and_saddr_addresses`; 296 previously passing. Explicit pre-change/final-head rerun pending.
- [x] Queue checked on 2026-12-04: #352/#467 overlap proof/lowering/cache; #518 proposes default-on. Independent branch, reconcile before landing.
- [ ] Run `cargo xtask policy` on the final revision; no new game assets or build output intended.

## Verified

Current review head: `1dd0c125ee735c486dc1d9d98757249871eeb5ac`. Existing measurements and commands are retained below at their original revisions. No fresh compile, policy or hardware test is claimed by this metadata review.

## Cost

4→1 handles in selected synthetic shaders; CPU suite generally neutral, hardware benefit unknown.

---

## Detailed implementation and historical validation

## Problem
Under `VICTORY_CLUSTER_GUEST_LOADS=1` (#305), `Module::low_bits_of` previously checked only single-constant right-hand operands (`v_and_b32`, `v_or_b32`, `v_add_nc_u32`, `v_sub_nc_u32`, direct `Bin::Shl`). Real GFX10 address arithmetic misses that proof in three common cases:
1. `v_lshlrev_b32` (and `v_lshl_add_u32` / `v_lshl_or_b32` / `v_add_lshl_u32`) lowers the shift amount through `m31(Const(k)) = Bin::And(Const(k), Const(31))`, which is not folded prior to clustering, so `low_bits_of` returned `(0, 0)`.
2. Two-operand aligned sums/subtracts (`aligned_base + (idx << 4)`), bit operations (`And`/`Or`/`Xor`/`LShr`), and strided multiplies (`idx * 16`) returned `(0, 0)`.
3. GFX10 `global_load_*` instructions using `saddr` (64-bit SGPR base + 32-bit VGPR offset) were rejected by `try_guest_load_cluster`.

## Changes
- `crates/victory-shader/src/emit/bitcode.rs`: Replace the narrow `low_bits_of` match with `known_bits(&self, v, depth)` propagating per-bit `(known_mask, known_value)` across `And`, `Or`, `Xor`, constant `Shl` (including `And(Const(k), 31)`), constant `LShr`, `Add`, `Sub`, and `Mul`.
- `crates/victory-shader/src/emit/lower.rs`: Extend `try_guest_load_cluster` with `ClusterBase::{V64, Saddr}`, combining the low-bit congruences of the SGPR low word and VGPR offset while preserving every single-page (`one_guest_page`), destination-overlap, guard, and offset-order check. Rejected cases fall back to ordinary lowering with bit-identical DXIL.
- `crates/victory-gpu/src/shader_cache.rs`: Bump the opt-in cluster cache key to `bounded guest global load clusters v3` (leaving default translation and `TRANSLATOR_VERSION` unchanged).

## Verification
### Unit tests (`cargo test -p victory-shader --lib`)
- **Result:** 296 passed, 0 failed, 2 ignored.
- Added `emit::bitcode::tests::known_bits_tracks_masked_shifts_lshr_xor_mul_and_sums` verifying known-bit propagation and brute-force soundness over sample inputs.
- Added `emit::lower::tests::guest_load_clusters_accept_shifted_multiplied_and_saddr_addresses`:
  - `v_lshlrev_b32` + `v_add_nc_u32`: `nonuniform_handles` **4 → 1**, smaller DXIL.
  - `v_mul_lo_u32 v2, v0, 16`: `nonuniform_handles` **4 → 1**, smaller DXIL.
  - `global_load_dword` with aligned `saddr` `s[4:5]` + shifted VGPR offset `v2`: `nonuniform_handles` **4 → 1**, smaller DXIL.
  - Rejected `saddr` cases (stride-crossing base, page-crossing, mismatched `saddr`, overlapping destinations, out-of-order offset): **2 → 2**, byte-identical DXIL.

### Benchmark Suite (`origin/main` `45591b0` vs `c15e194`, A/B/B/A 8 runs/side, `--suite shaders --cpu-only`, `VICTORY_CLUSTER_GUEST_LOADS=1`)
| Benchmark | Baseline (ms) | Candidate (ms) | Change | p-value | Equivalence | Classification |
|---|---:|---:|---:|---:|---|---|
| `shaders/guest_load_clusters` | 5.588 | 5.610 | +0.32% | 0.1776 | identical | No significant difference |
| `shaders/node_probe_emit` | 1.098 | 1.094 | -0.14% | 0.5732 | identical | No significant difference |
| `shaders/structurise_guard_runs` | 9.460 | 9.563 | +1.14% | 0.0849 | identical | Inconclusive |
| `shaders/translate_corpus` | 2.214 | 2.221 | +0.54% | 0.7454 | identical | Inconclusive |
| `shaders/uniform_guest_loads` | 1.459 | 1.462 | +0.13% | 0.5753 | identical | No significant difference |
| `shaders/gpu_execute` | - | - | - | - | n/a | Unsupported (`--cpu-only`) |

Reproducible commands:
```sh
cargo test -p victory-shader --lib
./tools/benchmark-suite/run compare origin/main perf/shader-cluster-shifts-saddr --suite shaders --cpu-only --base-env VICTORY_CLUSTER_GUEST_LOADS=1 --cand-env VICTORY_CLUSTER_GUEST_LOADS=1
```

## Limitations
- Verified in CPU-only mode on Apple M5 (macOS ARM64). Windows target compilation (`victory-gpu`), RADV ISA compilation, AMD GPU shader execution, and in-game frame-time measurements require external Windows/Linux AMD GPU hardware.

### Pass 2B — matched-switch benchmark

Apple M5, macOS ARM64, Standard profile, four paired A/B/B/A blocks. Both sides enabled guest-load clustering. The baseline was `45591b0f6daf6f5d2a738307d72713428c958633` and the candidate was `c15e194d41a2e72ead5188e59c8fa57476a62c35`. The two revisions differ by the change in this PR.

| Workload | Baseline median | Candidate median | Paired duration change | 95% CI |
|---|---:|---:|---:|---:|
| Shifted, strided, and SADDR guest-load clusters | 5.451 ms | 4.211 ms | **−24.31%** | −29.38% to −18.87% |

The three qualifying fixtures reduced directory lookups from 12 to 3, guest raw loads from 12 to 3, nonuniform handles from 12 to 3, and inspected DXIL instructions from 425 to 173. Both rejected fixtures retained the same digest. The timing remained provisional because the changed DXIL was structurally validated on CPU. The other measured workloads were inconclusive. The four-block estimate retained one IQR outlier and had an approximate 80% minimum detectable effect of 9.16%.

Kal0s-design independently reported no mismatch in brute-force known-bit and SADDR-address checks, including carry and single-page bounds. If #352 lands first, the combined translator cache key must identify both changes.

```sh
./tools/benchmark-suite/run compare 45591b0f6daf6f5d2a738307d72713428c958633 c15e194d41a2e72ead5188e59c8fa57476a62c35 --cpu-only --suite shaders --profile standard --blocks 4 --base-env VICTORY_CLUSTER_GUEST_LOADS=1 --cand-env VICTORY_CLUSTER_GUEST_LOADS=1
```

These numbers describe synthetic CPU translation and emitted DXIL. AMD GPU execution, runtime frame time, and gameplay FPS were outside this run.


### Queue refresh — 2026-12-05

Merged upstream main `b581f7e0a8086158953a64068ba29305d5450d68` into the existing branch without rewriting history. New head: `a7cccd128d002f1be1cef9d48b897fe60171baf3`. #351 and #352 still overlap textually; recheck the second against main after the first lands.

[Fresh pinned CI audit](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47466412636) is the verification record for this revision; previous tests apply to the previously stated heads. #528 remains a separate policy prerequisite, not a runtime dependency. No new gameplay or GPU timing claim.


### Standard CI raw-artifact follow-up (2026-12-05)

| Synthetic CPU workload | Base (ms) | Candidate (ms) | Paired time change |
|---|---:|---:|---:|
| Extended guest-load translation | 10.6522 | 8.1541 | −23.26% |

Descriptive CPU translation result only: transformed DXIL is structurally valid but semantic equivalence is unverified for this workload. Four complete ABBA blocks, eight runs per arm. Independently checked all 16 raw checkpoint revisions, per-run sample concatenation, medians and digests against results.json. The Python review gate incorrectly interprets `rounds=8` (runs per arm) as eight ABBA blocks; its automatic verdict remains inconclusive pending a harness fix. The CIs above, where stated, are the Rust report's per-workload estimates. Generic software Vulkan control passed with identical SPIR-V, not activation of this PR. No physical GPU or gameplay FPS claim. [Pinned CI/artifacts](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47512649200/job/145651188657).

### Current upstream reconciliation — 4fcb876 (2026-12-05)

Reconciled the current guest-address API while retaining the wider address proof and separate opt-in shader-cache key. Two Standard paired CPU runs against current main: extended guest clustering −13.88% and −14.03%, with structurally valid but not yet semantically verified changed shader output. Other workloads show no significant change or are inconclusive. Linux full tests, Windows focused tests and production compilation passed. The full Windows suite retains the same descriptor PSO failure as unchanged main; no new failure. [CI](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47577540731) · [first comparison](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47577247764/job/145853300696).

Current merge base: `8c4e663`. GitHub reports mergeable/clean. [Unchanged upstream Windows control](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47577277910) reproduces the existing descriptor PSO failure. No force-push or upstream merge.

---

# PR #322 — feat(tools): add standalone Rust synthetic benchmark suite

## Optional Vulkan and Nextgen integration

**[Upstream integration alternative #568](https://github.com/lobomfz/VIctory-xmem/pull/568)** combines this scoped foundation with the reviewed fork #6–13 and scoped policy compatibility. It preserves this PR as the smaller first-merge option. Do not merge overlapping versions blindly.

| Validation at fork source `cf40ea3` | Result |
|---|---|
| Hosted benchmark/policy jobs | 7/7 passed |
| Nextgen subgroup and bindless execution | Both passed (software Vulkan) |
| Production DXIL → SPIR-V → execution | 4/4 raw arms exact |
| Wrong-oracle negative control | Rejected |
| Separate #467 exact shader audit | 8/8 arms exact |
| Physical AMD performance, complete mesh/HWRT execution | Not established |

[Nextgen](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47503521097) · [Production Vulkan](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47503521093) · [Standard CPU audit across 14 PRs](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47503640056) (13 jobs completed successfully, #467 failed byte equivalence; unsupported workloads are not evidence of correctness).

These are results of the fork implementation, not a new verification claim for this head. The integration alternative has its own CI.

---

## What this does

Add standalone Rust synthetic benchmark suite.

## Checks

- N/A: standalone opt-in development tool; not intended to change normal gameplay. Production adapters still need default-path/build parity.
- N/A: no new gameplay switch; benchmark CLI and usage documented.
- [ ] No unrelated cleanup: Removed root agent guidance to archive branch; benchmark harness, workloads, CI and supporting adapters remain one tool subject. Review policy changes with maintainer.
- [ ] A test must exercise the change: Historical CI and independent results below; 31 Rust tests reported on `5bd5534`. New scope-only head requires CI and explicit policy rerun.
- [x] Queue checked on 2026-12-04: #502 covers agent guidance separately; #361 covers settings benchmarking; fork #6–9 are follow-ups, not prerequisites.
- [ ] Run `cargo xtask policy` on the final revision; no new game assets or build output intended.

## Verified

Current review head: `cde5334d1976e57824369d0a852ccf24c9360ede`. Existing measurements and commands are retained below at their original revisions. No fresh compile, policy or hardware test is claimed by this metadata review.

## Cost

Build/test time, optional benchmark artifacts and dependencies; no intended frame-time cost.

---

## Detailed implementation and historical validation

## Benchmark Suite — test optimizations before launching the game

A standalone Rust benchmark suite for VIctory-xmem and compatible forks. It makes performance experiments repeatable and measurable **without game files, proprietary game assets, recorded gameplay or a dedicated GPU for CPU workloads**.

The goal is to shorten the development cycle: measure a change, refine it, measure again, and reserve expensive in-game testing for promising candidates. This is particularly useful for contributors and AI coding agents that cannot continuously launch and benchmark the game.

## Quick start

```sh
# Run a quick CPU-only benchmark
./tools/benchmark-suite/run --quick --cpu-only

# Compare a pull request against its merge base
./tools/benchmark-suite/run --pr 305 --cpu-only

# Compare two revisions
./tools/benchmark-suite/run compare main HEAD --cpu-only

# Compare compatible forks
./tools/benchmark-suite/run compare-forks /path/to/fork-a /path/to/fork-b

# Discover available workloads and capabilities
./tools/benchmark-suite/run capabilities
```

PR mode resolves the exact GitHub revisions, selects relevant benchmark suites, builds isolated snapshots, detects known opt-in switches and runs interleaved baseline/candidate measurements. Explicit switches and suite selection are also supported.

## Example results

The following examples summarize **actual CPU-only runs on macOS ARM64**, not projected gameplay FPS. They illustrate three different ways to evaluate an optimization: measured execution cost, generated code complexity and avoided work.

### Example 1 — Shader translation and emitted code

[Guest-load clustering (#305)](https://github.com/lobomfz/VIctory-xmem/pull/305), baseline `842767a8e4a5` → candidate `44f5b82d2dff`.

```sh
./tools/benchmark-suite/run --pr 305 --cpu-only --suite shaders
```

| Metric | Baseline | Candidate | Change |
|---|---:|---:|---:|
| CPU translation time (paired estimate) | 100% | 80.69% | **−19.31%** |
| Emitted DXIL instructions | 510 | 180 | **−64.71%** |
| Directory loads | 15 | 3 | **−80.00%** |
| Guest raw buffer loads | 15 | 6 | **−60.00%** |
| Heap handles | 18 | 6 | **−66.67%** |
| DXIL size (bytes) | 10,868 | 8,756 | −19.44% |

Condensed example report (formatted for this description, using recorded results):

```text
Workload       shaders/guest_load_clusters
Timing         -19.31% CPU translation time
95% CI         [-20.01%, -18.60%]
MDE (80%)      1.10%
Replication    4 A/B/B/A blocks
Activation     Verified: 4 eligible, 5 rejected fixtures
Fallback       Byte-identical rejected cases
Correctness    Structurally valid DXIL; GPU semantics unverified
Coverage       Partial
```

The timing is a paired estimate from the Standard profile. Instruction counts describe emitted code, not dynamically executed GPU instructions. The runtime shader-cache path and GPU execution are not covered by this example.

### Example 2 — Avoided work in resource management

| Synthetic workload | Baseline | Candidate | Observed reduction |
|---|---:|---:|---:|
| Texture refresh requests proceeding past the precheck ([#248](https://github.com/lobomfz/VIctory-xmem/pull/248)) | 4,096 | 2,048 | **50.0%** |
| Texture queue slots inspected ([#313](https://github.com/lobomfz/VIctory-xmem/pull/313)) | 28,672 | 13,998 | **51.2%** |

These are operation counts from pinned historical revisions. The refresh fixture exercises the production GPU-written tracker and staging precheck; the queue fixture exercises the scan/order and cursor/budget functions across seven measured passes. Both have partial coverage. Neither measures the GPU time saved, actual present intervals or end-to-end rendering performance.

### Example 3 — An inconclusive result is still useful

[Uniform guest-load handles (#302)](https://github.com/lobomfz/VIctory-xmem/pull/302):

| Metric | Baseline | Candidate |
|---|---:|---:|
| Uniform handles | 1 | 3 |
| Nonuniform handles | 2 | 0 |

CPU translation time was estimated at **−1.39%**, with a 95% confidence interval of **−3.06% to +0.31%**. The suite correctly reports the timing as inconclusive while providing evidence that the emitted-code optimization was activated. Rejected fixtures remain byte-identical; semantic GPU parity is unverified.

## What it can measure

| Area | Workloads and evidence |
|---|---|
| Shader compiler | Production translation, DXIL structure, resource/handle selection, instruction counts, qualifying and rejected cases |
| Textures | Layout calculations at 4,096–50,000 descriptors, bit-exact tile/detile, bake candidate selection, indexed streaming and staging policies |
| Residency and memory | Migration planning, access ranking, adaptive planning budgets, submission front plans, memory throughput, pointer chasing and pipeline cache |
| Descriptors | Resource tracking, incremental span indexing and full-fold reference checks |
| Ray tracing | Synthetic RDNA2 BVH construction and traversal, reference triangle hit checks, optional hardware node probe, freed-index invalidation layouts, and immutable BLAS remap snapshot caching |
| Synchronization and mapping | Worker/fence contention, write-watch interval ranges and clean-bitmap checks, standalone C patch models for RADV `patches/mesa.patch` (`partial` / `cpu_patch_model_only`), and Windows D3D12.X / `XTaskQueue` primitives |
| Synthetic frames | Repeated multi-subsystem CPU workloads, frame-time distributions and explicitly labelled FPS equivalents |
| GPU memory probe | Revision-bound D3D12 dispatch timestamps and reference output checks on Windows hardware, WARP, Wine/Proton, or Lavapipe |

Availability depends on the revision, adapter and host. Unsupported workloads are identified explicitly rather than simulated as successful production execution.

## Reliable comparisons, not just numbers

- **Production fidelity:** use real implementation code, including auditable extraction from historical snapshots where supported.
- **Comparable workloads:** fixed seeds, fixture identities, operation counts and execution-stage plans. Reject incompatible comparisons and suppress misleading aggregate frame deltas.
- **Correctness first:** ordered output hashes, independent references, fallback checks and explicit distinction between structural validity and semantic equivalence.
- **Verified activation and coverage:** identify exercised changed functions where evidence exists; report inferred, partial and missing coverage separately.
- **Statistical confidence:** paired A/B/B/A blocks, 95% confidence intervals, approximate minimum detectable effect, drift and outlier diagnostics. Use `--quick` for smoke/correctness validation (higher run-to-run variance) and `--profile standard` (4 A/B/B/A blocks) or higher for timing conclusions.
- **Fast iteration:** content-addressed CPU snapshots, Cargo build reuse, offline replay, targeted suites, time limits and persistent checkpoints for completed runs.
- **Automation:** optional correctness, regression, verified-coverage and GPU gates with distinct exit codes.

## Reports and AI-assisted development

Each run produces artifacts suitable for both humans and automated analysis:

| Output | Purpose |
|---|---|
| `summary.md` | GitHub-ready benchmark tables |
| `results.json` | Versioned metrics, configuration, correctness, coverage and confidence |
| `frametimes.csv` | Raw synthetic frame samples |
| `analysis.md` | Results, stability, regressions and limitations |
| `report.html` | Standalone visual report |
| `checkpoints/` | Completed comparison rounds retained during failures or interruptions |

The intended development workflow is:

1. Establish a deterministic baseline.
2. Implement a change and run targeted benchmarks.
3. Inspect the results, correctness and coverage; refine and repeat.
4. Validate promising changes on supported GPU hardware.
5. Confirm real FPS, frame times and visual quality in-game.

Project guidance in `AGENTS.md`, `CLAUDE.md` and `GEMINI.md` helps coding agents discover and use the suite during development.

## A shared standard across forks

The benchmark protocol, workload definitions and measurement methodology are separated from fork-specific adapters. Compatible forks can implement `BenchmarkAdapter` against their own production code and compare results when the shared workload contract, toolchain, target and execution evidence match.

The long-term goal is to make optimizations easier to reproduce, compare and combine across the ecosystem. Standardized reports could also support future integration with [PortWatch](https://portwatch-vi.xyz/). Other fork adapters and PortWatch integration are not included in this PR.

## Validation, CI, and current limitations

- **Upstream Actions (at [`0669618`](https://github.com/tommiehansen/VIctory-xmem/commit/0669618)):** [Workflow run 47220897854](https://github.com/lobomfz/VIctory-xmem/actions/runs/47220897854) passed both `CPU Benchmark Smoke & Policy` (`3m30s`: `xtask -- switches`, unit/correctness/smoke tests, release `sensitivity`, quick CPU smoke) and `Windows Native Benchmark Smoke` (`19m16s`: MSVC check/lint/tests, release smoke, `--repo-root . compare HEAD HEAD`, hardware & WARP capability probes, `build-gpu.ps1`).
- **Independent Windows 11 / MSVC + GPU validation ([Kal0s-design](https://github.com/lobomfz/VIctory-xmem/pull/322#issuecomment-7393446352) at `4495c7b`):** 31 passing CPU workloads across two runs with identical correctness digests and 14 GPU workloads marked `Unsupported` in `--cpu-only` mode; 8/8 passing timestamped memory workloads across two runs on a physical NVIDIA GPU; verified process-tree deadline termination and PowerShell GPU probe builds. Follow-ups `ab96332` (explicit Windows root paths without verbatim prefix + `build-gpu.ps1` message), `e3c74d3` (compact Windows snapshot keys for MASM), `0669618` (40-minute Windows job timeout), and `2ef6806` (atomic-PID timeout-test synchronization, redundant `cargo check` removal, README/PROGRESS alignment) resolved the remaining `--repo-root .` comparison and CI timeout issues.
- **RT invalidation layout coverage (at [`3efbed0`](https://github.com/tommiehansen/VIctory-xmem/commit/3efbed0)):** Added `rt_freed_index_phased_churn` and `rt_freed_index_iteration` (using production `AddressMap::visit` when present) in `src/suites/rt_freed_bench.rs` and `build.rs`, recorded paired Standard and Full results for #429 (`bb184d8`) in `PROGRESS.md`, and verified `cargo test --offline -p victory-benchmark-suite` (20 unit, 9 correctness, 1 sensitivity, and 1 CPU smoke test passed).
- **RT remap snapshot reuse coverage (at [`2e57371`](https://github.com/tommiehansen/VIctory-xmem/commit/2e57371)):** Added 6 production-path workloads (`rt_remap_unchanged`, `rt_remap_sparse_changes`, `rt_remap_streaming_invalidations`, `rt_remap_sustained_streaming`, `rt_remap_growth_shrinkage`, `rt_remap_overlapping_submissions`) in `src/suites/rt_remap_bench.rs` validating `BTreeMap` live/removed/replaced key oracles, delayed indirect-arg reads, OOM preservation, and explicit modeled GPU proxy counters (`modeled_gpu_patch_dispatches`, `modeled_gpu_extra_barriers`); recorded Standard and Full opt-in (`VICTORY_HW_RT_REMAP_SNAPSHOTS=1` vs `=0`) results on `c49b6c8` in `PROGRESS.md`, and verified `cargo test --offline -p victory-benchmark-suite --lib --test correctness --test smoke` (20 unit, 9 correctness, 1 CPU smoke passed).
- **Current limitations:** Coverage is not exhaustive: whole-shader GPU execution, live RADV page migration and aliasing, texture uploads, and GPU barrier timing remain unsupported on this harness. Mesa `patches/mesa.patch` benchmarks (`mapping/radv_shown_cursor_model`, `mapping/radv_dirty_range_sort_model`) are standalone CPU patch models explicitly classified `partial` (`cpu_patch_model_only`), not live RADV driver runs. Cross-OS timing and RSS numbers are not directly comparable because Windows links `victory-gpu`'s 8 GiB virtual arena reservation.

**Synthetic results are evidence for choosing and refining optimizations, not substitutes for actual gameplay benchmarks.** No FPS improvement is claimed from instruction counts, avoided work or CPU translation timings alone.

## Documentation

- [Usage, methodology, reports and GPU setup](https://github.com/tommiehansen/VIctory-xmem/blob/tools/benchmark-suite/tools/benchmark-suite/README.md)
- [Detailed validation matrix, historical results and remaining work](https://github.com/tommiehansen/VIctory-xmem/blob/tools/benchmark-suite/tools/benchmark-suite/PROGRESS.md)

## Native Windows quick start

```powershell
cargo run --locked --release -p victory-benchmark-suite -- --repo-root . --quick --cpu-only --out local/benchmarks/windows-cpu
cargo run --locked --release -p victory-benchmark-suite -- --repo-root . compare main HEAD --cpu-only --time-limit 600
.\tools\benchmark-suite\build-gpu.ps1
cargo run --locked --release -p victory-benchmark-suite -- --repo-root . --suite memory --quick --require-gpu
```


### Scope and follow-up stack — 2026-12-05

The current PR contains 68 changed files (not the earlier 110-file diff). Unrelated dead-code/config cleanup and root agent guidance are not part of this diff. The remaining production adapters and feature-gated hooks serve the benchmark harness. The benchmark integration stack is staged in [fork #6–13](https://github.com/tommiehansen/VIctory-xmem/pulls); the current endpoint is [#13](https://github.com/tommiehansen/VIctory-xmem/pull/13). This foundation remains separately reviewable. The portable Vulkan source-policy allowance is upstream #539; the launcher switch checker is #528. Reconcile the stack against the landed foundation in dependency order, preserving tested revision pins and not importing unrelated optimizations.

The 2026-12-05 queue refresh intentionally did not rewrite this foundation or its dependent branches; the scope and integration work above are distinct from a new merge-base verification.


### Reconciled foundation validation
Current head `c5df42b` is mergeable. [Upstream CI 47554282446](https://github.com/lobomfz/VIctory-xmem/actions/runs/47554282446) passed Windows Native Benchmark Smoke and CPU Benchmark Smoke & Policy. Self-hosted GPU skipped. The reconciliation preserves current upstream policy and launcher regression coverage.

### Upstream reconciliation
`d68eb98` merges `8c77ccaf` without rewriting history; preserved the standalone suite and upstream benchmark routes. [Fresh CI 47566675558](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47566675558): CPU/policy job passed, Windows pending at review, hardware job skipped. No hardware evidence implied.

**Current-head CI follow-up:** [47566675558](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47566675558) completed CPU/policy and Windows native benchmark smoke successfully. Self-hosted GPU job skipped; no GPU performance claim.

---

# PR #313 — feat(gpu): adapt the frame budget for background texture streaming

## Standard benchmark — 2026-12-05

[Reproducible CI result](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47503640056/job/145622974687) · head `8627a990a489` · Linux hosted CPU-only, Standard, four ABBA blocks (8 runs per arm).

| Workload | Baseline (ms) | Candidate (ms) | Time change | Verification |
|---|---:|---:|---:|---|
| Stream queue lifecycle | 10.103 | 1.523 | **−84.93%** | Structurally valid; semantics unverified |
| Stream queue policy | 2.990 | 0.028 | **−99.07%** | Structurally valid; semantics unverified |
| Layout thousands | 2.386 | 2.435 | +2.25% | Identical; regression |

Baseline `b581f7e`; `VICTORY_TEXTURE_STREAM_FRAME=0` vs candidate `1`. The queue workload intentionally changes selection behavior; no semantic parity or in-game gain is established by timing.

Negative values indicate reduced CPU time. Synthetic workloads, not gameplay FPS.

---

## What this does

Adapt the frame budget for background texture streaming.

## Checks

- [ ] Off-by-default and main parity: Off by default (`VICTORY_TEXTURE_STREAM_FRAME=1` opts in); disabled path intended unchanged.
- [x] Docs move with code: Settings and F1 entry now document opt-in.
- [x] No unrelated cleanup: One background streaming budget subject.
- [ ] A test must exercise the change: `rejected_recent_probes_do_not_exhaust_due_selection_budget`, randomized oracle and 15 portable tests; final-head rerun and explicit before failure pending.
- [x] Queue checked on 2026-12-04: #496 also addresses frame time for texture work; #501/#355 touch related texture pressure/sweep paths. Compare scope, not assumed dependencies.
- [ ] Run `cargo xtask policy` on the final revision; no new game assets or build output intended.

## Verified

Current review head: `721061a15eca94973fc682b891b4125952705751`. Existing measurements and commands are retained below at their original revisions. No fresh compile, policy or hardware test is claimed by this metadata review.

## Cost

Synthetic queue work −99.18%; live uploads, visual parity and frame-time benefit unverified.

---

## Detailed implementation and historical validation

Frame-budgeted background texture streaming (`VICTORY_TEXTURE_STREAM_FRAME=1`, opt-in; default behavior unchanged when unset).

## Summary

Replaces full-slot queue scans in `TextureQueue` with an indexed `(due_frame, slot)` traversal (`DueCursor`) paired with bounded frame upload counts/microsecond budgets and an overdue/recency index (`ReadyIndex`), eliminating O(total_slots) scans per frame under sparse or backlogged queues.

### Key Mechanism

- **Indexed due cursor (`TextureQueue::by_due`, `DueCursor`):** Resets at the start of each new frame (`DueCursor::begin_frame`) to start from the earliest due `(due, slot)` entries instead of carrying a wrapping cursor across frame boundaries, and advances within a frame past slots currently active on another worker or already selected (`wanted`). Walks at most `STREAM_STEP_MAX` (`32`) entries per short lock acquisition (`DueCursor::next_due`).
- **Bounded backlog sampling (`ReadyIndex`, `sample_due`):** Walks at most `BACKLOG_THRESHOLD` (`1024`) due entries instead of counting the entire queue, and tracks true overdue age (`ReadyIndex` keyed by `(due.max(written), written, slot)`) so rewrites cannot mask the oldest overdue item.
- **Fair recency + skipped-pass protection (`DueCursor::want_recent`, `ReadyIndex::next_recent`):**
  - Interleaves recent ready writes 1:1 per pick with oldest-overdue picks (`want_recent` / `note_recent_pick` / `note_due_pick`, bounded by `RECENT_PROBE_MAX = 8`) instead of capping recent admission to one item per frame. This priority is bounded by the existing `RECENT_WRITE_FRAMES = 4` / `RECENT_MAX_AGE_FRAMES = 16` window (and `prev_active_frame` across skipped passes, starting at `frame.saturating_sub(RECENT_WRITE_FRAMES)` before the first active frame), so bursts inside the window interleave while bursts exceeding the window age into standard `(due, slot)` order.
  - Keeps recent-probe inspection cost separated from the due-selection budget: all `recent_visits` in `next_recent` count against the `STREAM_STEP_MAX` (`32`) per-lock inspection cap (reserving at least one visit for `next_due`), while rejected recent probes (`written < floor`, deferred `later` entries, or already-looked slots with `looks != 0 || mapped != 0`) no longer subtract from `remaining` (`due_selection` budget). Accepted recent picks consume 1 budget unit.

## Benchmarks (CPU-Only Synthetic Suite, Apple M5 macOS)

Paired A/B/B/A (`--profile standard --blocks 4 --suite textures`, 8 rounds/side) using `tools/benchmark-suite`:

### vs `origin/main` (`45591b0` unset vs `500acac` `VICTORY_TEXTURE_STREAM_FRAME=1`)

| Benchmark | `origin/main` (ms) | `500acac` (ms) | Change | 95% CI | Key Metrics (`main` -> `500acac`) |
|---|---:|---:|---:|---|---|
| `textures/stream_queue_lifecycle` | 5.141 | 0.865 | **-83.21%** | [-83.35%, -83.08%] | `slots_inspected`: 1,675,620 -> **5,940** (-99.65%) |
| `textures/stream_queue_policy` | 1.805 | 0.015 | **-99.18%** | [-99.21%, -99.15%] | `slots_inspected`: 495,906 -> **2,028**; `due_sampled`: 16,384 -> **204** |

### Follow-Up Check vs Previous PR Head (`a68af21` vs `500acac`, both `VICTORY_TEXTURE_STREAM_FRAME=1`)

| Benchmark | `a68af21` (ms) | `500acac` (ms) | Change | Equivalence | Lifecycle / Policy Metrics (`a68af21` -> `500acac`) |
|---|---:|---:|---:|---|---|
| `textures/stream_queue_lifecycle` | 0.870 | 0.859 | -0.77% (Inconclusive) | `identical` | `skipped_pass_fresh_delay`: 0 -> **0**; `fresh_burst_within_2_frames`: 7 -> **7**; `slots_inspected`: 5,940 -> **5,940** |
| `textures/stream_queue_policy` | 0.015 | 0.015 | -0.53% (Inconclusive) | `identical` | `slots_inspected`: 3,733 -> **2,028** (recent probes no longer debit due budget) |

## Verification & Reproducibility

- **Unit & differential checks (`500acac`):**
  ```sh
  rustc --edition 2024 --test crates/victory-gpu/src/descriptor/stream_policy.rs -o /tmp/stream_policy_dbg && /tmp/stream_policy_dbg
  rustc --edition 2024 --test -O crates/victory-gpu/src/descriptor/stream_policy.rs -o /tmp/stream_policy_rel && /tmp/stream_policy_rel
  ```
  15/15 tests pass in both debug (`0.26s`) and release (`0.03s`), including the 200-seed randomized queue oracle, 100-seed light-workload zero-left-behind test, rejected-recent-probe regression tests (`later` deferred + `looks == 1` + mixed scenarios), 10-of-10 burst 1:1 interleaving, tiny-budget multi-frame burst anti-starvation, and multi-frame skipped-pass watermark tests.
- **Windows cross-check & Clippy:** `cargo clippy --offline -p victory-gpu --all-targets --target x86_64-pc-windows-msvc --features blake3/pure,diagnostics` clean in `stream_policy.rs` and `stream_next`.
- **Benchmark Suite commands:**
  ```sh
  ./tools/benchmark-suite/run compare 45591b0f6daf 500acac --offline --cpu-only --profile standard --blocks 4 --suite textures --base-env VICTORY_TEXTURE_STREAM_FRAME=0 --cand-env VICTORY_TEXTURE_STREAM_FRAME=1
  ./tools/benchmark-suite/run compare a68af21 500acac --offline --cpu-only --profile standard --blocks 4 --suite textures --base-env VICTORY_TEXTURE_STREAM_FRAME=1 --cand-env VICTORY_TEXTURE_STREAM_FRAME=1
  ```

## Known Limitations

- Benchmarks measure CPU-side queue selection and synthetic multi-frame lifecycle dynamics on Apple M5 macOS; live Windows/D3D12 upload pacing and game frame-time impact require hardware validation.
- Feature remains opt-in (`VICTORY_TEXTURE_STREAM_FRAME=1`) so default runtime behavior on `main` is preserved unless explicitly enabled.

Thanks to @Kal0s-design for reviewing `17af52e` and `a68af21`, surfacing the fresh-burst saturation, skipped-pass aging, rejected-recent-probe `remaining` charge, Clippy nits, and PR description wording issues.


### Queue refresh — 2026-12-05

Merged upstream main `b581f7e0a8086158953a64068ba29305d5450d68` into the existing branch without rewriting history. New head: `8627a990a489e3ccc62879868d30d5662197df54`. 

[Fresh pinned CI audit](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47466412636) is the verification record for this revision; previous tests apply to the previously stated heads. #528 remains a separate policy prerequisite, not a runtime dependency. No new gameplay or GPU timing claim.


---

# PR #312 — perf(gpu): scope standalone ahead queries to covered page ranges

## What this does

Scope standalone ahead queries to covered page ranges.

## Checks

- [ ] Off-by-default and main parity: Off by default; whole-submission queries retain full-range hold.
- [ ] Docs move with code: settings documentation is present; F1 menu exposure is deferred until the upstream menu reorganization is incorporated. The experimental switch remains available via the command line.
- [x] No unrelated cleanup: One scoped write-watch query subject.
- [ ] A test must exercise the change: `asking_ranges_matches_bruteforce_over_randomized_operations` and independent native tests reported; interleaving regression and lock-order invariant added; all five targeted tests passed at current head. Explicit fail-before evidence remains.
- [x] Queue checked on 2026-12-04: #381 and #513 also touch watch, independent intent; review lock interactions.
- [ ] Run `cargo xtask policy` on the final revision; no new game assets or build output intended.

## Verified

Current review head: `31a6bd57c590d6e7758baf0d1b6158c82de258d5`. Existing measurements and commands are retained below at their original revisions. No fresh compile, policy or hardware test is claimed by this metadata review.

## Cost

Smaller claimed query range, potential mutex cost; no proven frame-time benefit.

---

## Detailed implementation and historical validation

## Problem
Standalone ahead batches take a whole-address-space write-watch hold even when they query a few disjoint ranges. This can unnecessarily stall other threads asking unrelated pages.

## Implementation and invariants
With `VICTORY_ASK_AHEAD_SCOPED=1`, acquire the coalesced union of actual kernel query runs atomically, including gaps queried while combining neighboring intervals. Keep the claim until the journal publication completes. Preserve serialization among standalone ahead batches and retain the full-range hold for two-part submission queries. Overlapping resets and publication still serialize; the same kernel and unmapped-view checks remain in force. Unset the switch to restore the baseline.

## Source and expected impact
Inspired by [MiniVI #324](https://github.com/Androtim/MiniVI/pull/324). Its broader Windows implementation reported average 13.61 → 16.54 FPS in one world run and virtually unchanged FPS in a GPU-bound 4K run. This narrower xmem change targets the standalone CPU wait only. No expected FPS is inferred.

## External benchmark context

[MiniVI #324](https://github.com/Androtim/MiniVI/pull/324), RTX 4060 Ti 8 GB, paired 90-second runs:

| Metric | Before | After |
|---|---:|---:|
| 1440p world average FPS | 13.61 | 16.54 (+21.5%) |
| 1440p median FPS | 14.6 | 15.1 |
| 4K DLSS Quality average FPS | 6.49 | 6.50 |

Its diagnostics also reported range-lock waits of 1.16–1.28 ms versus 0.43–0.45 ms per frame. Its implementation changes both ahead and rest submission queries; this PR deliberately preserves the full-range hold for two-part submission queries. The results are not predictions for xmem.

## Validation
The portable interval test passed for ordered, adjacent and overlapping ranges. The diagnostics Windows-target check and diff check passed. Measure standalone ask waits, CPU stall time and write/coherence parity, including mixed with existing refresh batching.

## Hardware verification

No local game execution or GPU benchmarking was available. Please A/B the same save and route on RX 9060 XT 16 GB at native 1080p and RX 9070 XT at native 1440p, with RT on and frame generation off.

### Pass 2B — sorted range table and native write-watch validation

The sorted table in `c105943` keeps each holder’s half-open ranges distinct. Insertion and overlap checks share the existing lock, and exact-match removal drops only the owning guard’s entries. The preceding `cbc421b` has the same `watch.rs` implementation as `e7c3699`, which uses the Vec-based range table. The measurements below are from the [published local microbenchmarks](https://github.com/lobomfz/VIctory-xmem/pull/312#issuecomment-7390382669), Apple M5, CPU only, `rustc -O`, eight A/B/B/A blocks. They compare two implementations of the interval operations.

| Interval operation | Vec | Sorted disjoint table | Change |
|---|---:|---:|---:|
| Single disjoint hold/drop, 256 existing ranges | 151.6 ns | 72.2 ns | −52.42% |
| Single overlap near the end, 256 existing ranges | 66.2 ns | 4.1 ns | −93.82% |
| Scoped batch hold/drop, 256 requested and 16 existing ranges | 3,038.4 ns | 668.2 ns | −78.01% |

The exact timing driver and raw samples from that run are unavailable here. The four portable production tests were rerun successfully at `c105943`:

```sh
rustc --edition 2024 --test crates/victory-gpu/src/watch/asking_ranges.rs -o /tmp/victory-asking-ranges
/tmp/victory-asking-ranges
```

[Independent native Windows validation at `c105943`](https://github.com/lobomfz/VIctory-xmem/pull/312#issuecomment-7391113679) exercised `GetWriteWatch` and confirmed entry into the scoped branch with the switch set. It also checked 400,000 randomized hold operations, 100,000 run-builder inputs, overlapping and touching holds, and mixed `ask_ahead`, `writes` and `ask_once` calls. The full library test run had the same five failures as main under the reviewer’s test setup, including the shared flaky write-watch test. Standalone ahead batches still serialize with each other. Linux/Wine contention and frame-time impact remain unverified.


**Pending:** GitHub reports a merge conflict; resolve against main before ready.


### Follow-up review fixes (2026-12-04)

Head: `31a6bd57c590d6e7758baf0d1b6158c82de258d5`.

Document the AHEAD_BATCH/ASKING lock-order invariant. Extract the scoped acquisition and post-wait publication check into a guard helper, keeping range-guard release before batch-mutex release. Added `scoped_wait_preserves_whole_submission_publication`, run in isolation using `cargo test --locked -p victory-gpu --lib --features diagnostics -- scoped_wait_preserves_whole_submission_publication --ignored --test-threads=1`.

Pinned [CI audit](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47438443784) started for this revision. Final-head compilation, tests and policy results are pending; historical measurements have not been relabelled.


### Final-head CI update

At `31a6bd57c590d6e7758baf0d1b6158c82de258d5`, Windows MSVC `cargo check --locked -p victory-gpu --all-targets --features diagnostics` and 5 targeted tests (asking_ranges::tests plus isolated scoped_wait_preserves_whole_submission_publication) passed, with zero test failures ([audit](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47438443784)). The upstream merge snapshot also passed asset policy; with the independent repository-wide policy fix #528 applied, all four switch tests pass ([verification](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47440075807)). No dependency on #528 for runtime behavior. Hardware/gameplay verification and any remaining checklist items are still open for review. Ready for review does not imply those are completed.


### Queue refresh — 2026-12-05

Merged upstream main `b581f7e0a8086158953a64068ba29305d5450d68` into the existing branch without rewriting history. New head: `d34f1cb433b891a84f6740ac2b644a8c7dedc916`. 

[Fresh pinned CI audit](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47466412636) is the verification record for this revision; previous tests apply to the previously stated heads. #528 remains a separate policy prerequisite, not a runtime dependency. No new gameplay or GPU timing claim.


---

# PR #308 — perf(gpu): reuse closed command lists’ wide refresh summaries

## Standard benchmark — 2026-12-05

[Reproducible CI result](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47503640056/job/145622974572) · head `8904c820e8b8` · Linux hosted CPU-only, Standard, four ABBA blocks (8 runs per arm).

| Workload | Baseline (ms) | Candidate (ms) | Time change | Verification |
|---|---:|---:|---:|---|
| Submission front plan | 0.202 | 0.064 | **−68.22%** | Identical |

Same head; `VICTORY_RECORD_REFRESH_FRONT=0` → `1`. Other CPU controls show no significant change; hardware workloads unsupported.

Negative values indicate reduced CPU time. Synthetic workloads, not gameplay FPS.

---

## What this does

Reuse closed command lists’ wide refresh summaries.

## Checks

- [ ] Off-by-default and main parity: Off by default (`VICTORY_RECORD_REFRESH_FRONT=1` opts in); disabled path uses previous planner.
- [x] Docs move with code: Existing settings and F1 entry present.
- [x] No unrelated cleanup: One list-summary reuse subject.
- [ ] A test must exercise the change: `single_pass_front_matches_reference_across_varied_streams` and five portable tests; explicit fail-before/final-head review pending.
- [x] Queue checked on 2026-12-04: #511 changes list recording/counters; #510 changes state scanning. Independent intent; check integration.
- [ ] Run `cargo xtask policy` on the final revision; no new game assets or build output intended.

## Verified

Current review head: `b88c697787bd4f4607352a6f4010ecfbf4b209a4`. Existing measurements and commands are retained below at their original revisions. No fresh compile, policy or hardware test is claimed by this metadata review.

## Cost

Trades retained summary memory and recording work for less submission scanning; net frame-time benefit unknown.

---

## Detailed implementation and historical validation

## Problem

The wide refresh-front planner currently walks the deferred streams and schedules per-list worker jobs every time a wide submission is assembled, including when a closed list is submitted again. Upstream's host.rs cites 3–6 ms for the full refresh-front work in one earlier trace. This change only addresses planning work within that total.

## Implementation and correctness

Compute each list's existing ListFront at close, after pending asynchronous refreshes are spliced into their original positions. Use the exact same folding and texture deduplication routines in submission order. Each summary is keyed by the recorded step stream's mutation generation. Mutable access, insertion, replacement and removal invalidate it, even at the same length. Unprepared entries use the appropriate fallback. With the switch off, both wide and narrow submissions use the original folding algorithms. Reset discards the summary. Title memory writes, alias handling, texture coverage checks, barriers and queue ordering still use the existing paths.

## Comparison

| Stage | Original | With the opt-in summary |
|---|---|---|
| Close command list | Existing close work | Build and retain summary |
| Repeated wide submit | Walk deferred streams and schedule planner jobs | Reuse valid summaries |
| Changed step count, unprepared or narrow list | Existing planner | Existing planner fallback |

The cited 3–6 ms covers the full refresh-front operation, not just the portion removed. Measure the sum of recording and submission costs to distinguish net savings from shifted work.

## Validation

- Cross-target x86_64-pc-windows-msvc victory-gpu all-target checks passed, with and without diagnostics, using the local check-only allocator shim and software BLAKE3.
- Two portable tests using extracted planner code passed, covering existing span folding, repeated reuse, append, splice and reset invalidation.
- Git diff whitespace check passed.

## Expected effect and testing request

A wide submission with complete summaries omits the per-list deferred-step scans and planner worker fanout at submit time. This shifts work and retained metadata onto list recording, so a net benefit depends on overlap, command-list reuse and GPU starvation. Hardware benchmarking was unavailable. Please compare the same RT-enabled workload on RX 9060 XT 16 GB and RX 9070 XT, including recording and submission ranges, P99 frame time, peak memory and image parity.

## Rollback and related work

Opt in with `VICTORY_RECORD_REFRESH_FRONT=1`; unset it to use the previous planner. The scope is independent of #220 and keeps the #248 submission-time coverage check untouched. T07 of the performance plan. The source of inspiration is ReVIctory ad297b1f.

### Pass 2B — wide parity and recording plus submission cost

Commit `6959e16` addresses [Kal0s-design’s multi-list differential finding](https://github.com/lobomfz/VIctory-xmem/pull/308#issuecomment-7391385010). Wide submissions now drop point spans after each list’s fold and before joining across lists, like upstream’s wide planner. Narrow cache hits keep point spans through the global fold, matching upstream’s inline path. Both paths retain the existing order and skip empty final spans. Four portable production-planner tests passed, including a 256-stream differential oracle for both policies. This machine’s Windows-target Cargo check stopped in `libmimalloc-sys` because the native MSVC SDK headers are unavailable. The earlier Windows check applies to the earlier head.

| Same production revision, 16 lists × 512 steps | Cache off | Cache on | Paired change (95% CI) |
|---|---:|---:|---:|
| One recording and four wide submissions, including a partial cache miss | 100.416 µs | 31.250 µs | −69.00% (−69.15% to −68.85%) |
| List scans per timed sample, including close | 64 | 18 | −46 scans |

Apple M5, CPU only, Standard profile, four interleaved A/B/B/A blocks. Both sides used the production list planner and wide join with identical output and rejection digests. The fixture invalidates one cached summary before the third submission. The last two submissions rebuild that list. This comparison isolates summary reuse within #308. It excludes real worker scheduling, D3D12 calls, GPU refresh work, texture residency checks and in-game frame times. The numbers are microseconds per synthetic scenario.

```sh
./tools/benchmark-suite/run compare 6959e16c4b65e684d53d877819c390107b1b5b0c 6959e16c4b65e684d53d877819c390107b1b5b0c \
  --cpu-only --suite memory --profile standard --blocks 4 \
  --base-env VICTORY_RECORD_REFRESH_FRONT=0 --cand-env VICTORY_RECORD_REFRESH_FRONT=1 \
  --out local/benchmarks/pass2b-308-wide-cache-toggle
```


### Final review fixes

`1f9ca51` centralizes invalidation in the deferred step stream. Repeated submissions reuse the same summary until mutation. The wide planner now retains the locked step streams directly for its worker jobs. The switch is listed in `run.conf.default`; the original wide and narrow zero-length policies remain intact. Five portable planner tests and the Windows-target GPU crate check with tests passed. The latter used the local check-only mimalloc shim and portable BLAKE3.

| Comparison at `b88c697` | Cache off | Cache on | Paired change |
| --- | ---: | ---: | ---: |
| Standard, one recording and four submissions with a partial miss | 101.188 µs | 31.625 µs | −68.84% (95% CI −69.53% to −68.12%) |
| Quick smoke, same workload | 100 µs | 28 µs | −71.87%, descriptive |

Both output digests matched. The Standard result uses four A/B/B/A blocks on Apple M5. This existing fixture compares the compact production planner with and without cached summaries. It excludes worker scheduling, the restored legacy wide fold, Windows GPU work and gameplay. A supplemental portable sample was essentially flat for one submission (+1.3%), faster for four cache hits (−63.8%), and faster with an in-place mutation halfway through (−22.4%); these are descriptive CPU figures.

```sh
./tools/benchmark-suite/run compare b88c697 b88c697 --cpu-only --suite memory --profile standard --blocks 4 \
  --base-env VICTORY_RECORD_REFRESH_FRONT=0 --cand-env VICTORY_RECORD_REFRESH_FRONT=1 \
  --out local/benchmarks/t07-generation/standard
```

Hardware benchmarking was unavailable. Please test recording and submission ranges together in an RT-enabled route and report frame times and rendering differences.

### Queue refresh — 2026-12-05

Merged upstream main `b581f7e0a8086158953a64068ba29305d5450d68` into the existing branch without rewriting history. New head: `8904c820e8b8178fe7e181246a20823987fe48d1`. Upstream documentation additions were preserved when inserting the experimental switch row. Existing generation-counter and disabled-path fixes remain.

[Fresh pinned CI audit](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47466412636) is the verification record for this revision; previous tests apply to the previously stated heads. #528 remains a separate policy prerequisite, not a runtime dependency. No new gameplay or GPU timing claim.


---

# PR #303 — feat(gpu): observe physical-page access and rank eligible VRAM promotions

## Standard benchmark — 2026-12-05

[Reproducible CI result](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47503640056/job/145622974529) · head `0d36619b720a` · Linux hosted CPU-only, Standard, four ABBA blocks (8 runs per arm).

| Workload | Baseline (ms) | Candidate (ms) | Time change | Verification |
|---|---:|---:|---:|---|
| Promotion ranking shadow | 0.008 | 0.018 | +106.17% | Identical; regression |
| VRAM pressure budget | 0.002 | 0.002 | −0.00% | Identical; no significant difference |

Same head; `VICTORY_POOL_ACCESS_RANK=0` → `1`. Ranking overhead is roughly 10 µs on this synthetic workload; benefit from physical residency decisions remains unmeasured. Migration workloads unsupported.

Negative values indicate reduced CPU time. Synthetic workloads, not gameplay FPS.

---

## What this does

Observe physical-page access and rank eligible VRAM promotions.

## Checks

- [ ] Off-by-default and main parity: Ranking opt-in with shadow mode; diagnostics opt-in. Default ranking retains original order; prove full default-path parity.
- [ ] Docs move with code: settings documentation is present; F1 menu exposure is deferred until the upstream menu reorganization is incorporated. The experimental switch remains available via the command line.
- [ ] No unrelated cleanup: Observation and ranking form one measured residency experiment; upstream scope review remains welcome.
- [ ] A test must exercise the change: `tied_weights_preserve_contiguous_runs_without_splitting`, seven portable production tests previously passed; final-head rerun and explicit fail-before pending.
- [x] Queue checked on 2026-12-04: #356 complementary cap policy; #398/#392/#522 overlap residency/UMA; fork #4/#5 are separate external follow-ups.
- [ ] Run `cargo xtask policy` on the final revision; no new game assets or build output intended.

## Verified

Current review head: `5ae52b37add8cdd52e3a0fdc965dd23d92c232ac`. Existing measurements and commands are retained below at their original revisions. No fresh compile, policy or hardware test is claimed by this metadata review.

## Cost

Ranking has CPU cost; prior trace changed scores but not selected set, drift high. No live promotion-return/FPS benefit proven.

---

## Detailed implementation and historical validation

## Problem
GPU heat alone does not distinguish an allocation the CPU repeatedly accesses from a hot page that can stay on the card. These pages can compete for scarce promotion slots and trigger repeated movement and readback stalls.

## Implementation and correctness
- Track observed CPU touches, mapped read attempts, completed GPU-assisted readbacks and existing GPU heat hints by physical pool generation. Diagnostics report the four observation cohorts. Aliases share the same pool record. These hints describe instrumented accesses and never prove GPU-only ownership.
- Optionally lower the promotion weight of an already-eligible hot page after a recent CPU touch or readback. The penalty decays and resets with the physical pool instance. It matters only when promotion slots are scarce. Existing strikes, retirement, visibility and required copies remain authoritative.
- Shadow mode logs which pages the alternative ranking would select or defer while preserving the original decisions.

## Source and dependencies
The ranking extends this PR's physical-pool instrumentation and incorporates the one-commit follow-up reviewed in [fork PR #1](https://github.com/tommiehansen/VIctory-xmem/pull/1). [ReVIctory's allocation observations](https://github.com/ReTerryDavis/ReVIctory/blob/631b2ed4/docs/surgical-recomp.md) motivate measuring how the CPU uses allocations. Their results describe a different Windows implementation. This PR can land independently of the adaptive VRAM-budget experiment and does not require the RayQuery stack.

## Evidence from related implementations

| Source and workload | Reported observation or result | Relevance |
|---|---|---|
| [Issue #14](https://github.com/lobomfz/VIctory-xmem/issues/14), RX 9070 | 9,628 MB in RAM / 2,279 MB in VRAM; low GPU occupancy | Memory placement is a plausible contributor to dependent-load latency. |
| [#165](https://github.com/lobomfz/VIctory-xmem/pull/165), RX 9060 XT | 114,609 / 124,585 promoted pages (~92%) immediately pulled back on CPU touch when all pools could move | Demonstrates the cost of promoting frequently CPU-accessed pages. |
| [#255](https://github.com/lobomfz/VIctory-xmem/pull/255), settled-page policy | Mean copy time 6.3 → 1.0 ms (**−84.1%**); worst 5 s window 35.3 → 6.6 ms | Existing strike policy reduces repeated migration; FPS stayed around 26. |
| [ReVIctory memory classification](https://github.com/ReTerryDavis/ReVIctory/blob/631b2ed4/docs/surgical-recomp.md), Windows implementation | 956 / 971 MB (98.5%) of observed Heap 0/2 bytes classified as non-readback | Shows why CPU access intent is useful when authoritative information exists. |
| Same ReVIctory implementation, Mode 2 | Copy-back 8.8 → 0.5 ms (**−94.3%**); GPU compare passes 42–44 → 1 | Motivates access-aware policy, not a prediction for this PR. |

These are separate external reports. ReVIctory uses explicit allocation classification and readback elimination; this PR does neither. It changes only ranking among already eligible pages when promotion capacity is scarce, without assuming that unobserved accesses cannot occur.

## Comparison with the existing approach

| Behavior | Original policy | Optional ranking in this PR |
|---|---|---|
| Promotion eligibility and retirement | Existing rules | Unchanged |
| Recent CPU touches/readbacks | Existing safety and strike mechanisms | Additional decaying ranking penalty |
| Unknown CPU access | No new evidence | Baseline ranking weight |
| Physical alias/reuse | Existing mapping rules | Observations scoped to physical pool instance |
| Required copies and visibility | Preserved | Preserved |
| Evaluation without movement changes | Baseline | Shadow comparison |

## Why this should be merged

The observation layer makes the memory-placement hypothesis testable, and the optional ranking can be compared without changing decisions in shadow mode. It complements rather than replaces #255's strike policy and is independently selectable from the budget controller. Start with shadow data and promotion/return rates before enabling ranking in production.

## Validation
Previously passed standard and diagnostics Windows-target checks for `victory-gpu`. The extracted portable observation test checked that repeated aliases do not count a physical page twice. The portable ranking test covered aging, repeated observations and saturating weights. The combined Phase 2 branch also passed 293 portable shader tests, with two ignored, and both Windows-target modes. These results were reused for this publication update.

## Limits and testing
Hardware benchmarking was unavailable. Please compare the same RT-enabled route on RX 9060 XT 16 GB at native 1080p and RX 9070 XT at native 1440p with frame generation disabled. Track quick returns, readback bytes, GPU-hot resident bytes, policy cost and P99. Observed-access coverage, behavior under alias remapping and net frame-time impact remain unverified.

Use `VICTORY_POOL_ACCESS=1` in a diagnostics build to report observation cohorts. Use `VICTORY_POOL_ACCESS_RANK=shadow` to compare proposed rankings or `1` to apply them. Unset the ranking switch to use the original order.

### Pass 2B — ranking cost versus residency outcomes

The [earlier CPU comparison](https://github.com/lobomfz/VIctory-xmem/pull/303#issuecomment-7390133260) measures the histogram rewrite against the previous ranking implementation. This comparison measures the cost of enabling CPU-access weighting at the same revision, `719a6e1`.

| CPU fixture, 8,192 candidates and 2,048 slots | Weighting off | Weighting on | Paired change (95% CI) |
|---|---:|---:|---:|
| Build promotion runs | 10.875 µs | 18.646 µs | +67.14% (+53.37% to +82.16%) |
| Selected pages | 2,048 | 2,048 | 0 swaps |

Apple M5, Standard profile, four interleaved A/B/B/A blocks. Baseline drift was −16.2%, so treat the magnitude as fixture-specific. CPU access lowered 5,462 scores without changing the selected set on this trace. The revised fixture checks both selected sets against a sort-based oracle and hashes complete run identities. Seven portable production tests passed, including a separate contested example where recent CPU access does change the chosen pages. The fixture times production run selection, excluding physical migration, telemetry and shadow outcome tracking.

[RX 6700 XT community results](https://github.com/lobomfz/VIctory-xmem/pull/303#issuecomment-7390057240) used an older revision, RT off and a locally lowered title cap. They also showed little change in selection despite a substantial wait queue. When the live set fills the title cap, physical headroom is sufficient, and ordinary cold retirement frees nothing, the promotion limit can be zero. Reordering candidates cannot create a slot. [Lucalocastro’s title-cap experiment](https://github.com/lobomfz/VIctory-xmem/pull/303#issuecomment-7390746843) addresses that separate condition by retiring a bounded number of residents and rechecking the budget on the next wave. It should be evaluated separately for quick returns, migration volume and P99, especially as workload and RT pressure change. Lucalocastro’s shadow outcome tracking is already included as `c20157c`.

```sh
./tools/benchmark-suite/run compare 719a6e19b2ad3aa17fd8dd76c8aaedce15b5478c 719a6e19b2ad3aa17fd8dd76c8aaedce15b5478c \
  --cpu-only --suite residency --profile standard --blocks 4 \
  --base-env VICTORY_POOL_ACCESS_RANK=0 --cand-env VICTORY_POOL_ACCESS_RANK=1 \
  --out local/benchmarks/pass2b-303-ranking-verified
```


### Final-head CI update

At `5ae52b37add8cdd52e3a0fdc965dd23d92c232ac`, Windows MSVC `cargo check --locked -p victory-gpu --all-targets --features diagnostics` and 7 targeted tests (residency_ranking::tests) passed, with zero test failures ([audit](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47438443784)). The upstream merge snapshot also passed asset policy; with the independent repository-wide policy fix #528 applied, all four switch tests pass ([verification](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47440075807)). No dependency on #528 for runtime behavior. Hardware/gameplay verification and any remaining checklist items are still open for review. Ready for review does not imply those are completed.


### Queue refresh — 2026-12-05

Merged upstream main `b581f7e0a8086158953a64068ba29305d5450d68` into the existing branch without rewriting history. New head: `3c37855f09d97ba752c115110f4702dfc18d0efa`. The follow-up in the fork remains separate; live promotion outcomes still need the planned hardware run.

[Fresh pinned CI audit](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47466412636) is the verification record for this revision; previous tests apply to the previously stated heads. #528 remains a separate policy prerequisite, not a runtime dependency. No new gameplay or GPU timing claim.



### Review follow-up

Commit 0d36619 fixes the missing residency metadata at both demotion call sites. Windows-target Cargo check with diagnostics and tests enabled passed locally using a check-only allocator shim. Native execution is tracked on the fork’s audit/pr303-diagnostics workflow.


---

# PR #222 — perf(radv): skip sorting ordered dirty ranges

## Standard benchmark — 2026-12-05

[Reproducible CI result](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47503640056/job/145622974330) · head `268c1737520d` · Linux hosted CPU-only, Standard, four ABBA blocks (8 runs per arm).

| Workload | Baseline (ms) | Candidate (ms) | Time change | Verification |
|---|---:|---:|---:|---|
| RADV dirty-range sort model | 0.029 | 0.028 | **−3.85%** | Identical |

Baseline `b581f7e`. Synthetic model, not actual Mesa driver timing.

Negative values indicate reduced CPU time. Synthetic workloads, not gameplay FPS.

---

## What this does

Skip sorting ordered dirty ranges.

## Checks

- N/A: intended same mapping behavior with unnecessary sort removed; model rejection digests matched.
- N/A: no runtime switch added or changed.
- [x] No unrelated cleanup: Single Mesa patch optimization.
- [ ] A test must exercise the change: Rust model and separate C model verified; live RADV build and targeted before/after work-count gate pending.
- [x] Queue checked on 2026-12-04: #217 shares nested Mesa patch offsets; neither depends on other; refresh offsets when either lands. #483 touches RADV memory.
- [ ] Run `cargo xtask policy` on the final revision; no new game assets or build output intended.

## Verified

Current review head: `e7fdab6145a1028bbaea8b8b1ee5d4a2c7d3f64e`. Existing measurements and commands are retained below at their original revisions. No fresh compile, policy or hardware test is claimed by this metadata review.

## Cost

Sort avoided in 45/60 synthetic flushes; no live driver/FPS timing.

---

## Detailed implementation and historical validation

RADV sorts the dirty range array before merging and publishing mapping updates, including when inserts were already in address order. Track possible loss of ordering under the existing lock, including insertion and backward extension of the last entry. Sort when needed and reset the marker alongside the range count.

The original iteration and range union still run in ascending order. The patch preserves paging operations, cache scopes, backing allocations, references and submission synchronization. Ordered batches avoid a sort on the mapping flush path.

## Comparison

| Dirty range ordering | Previous | Updated |
|---|---|---|
| Already ordered | Sort, then merge | Merge directly |
| Potentially out of order | Sort, then merge | Same sort and merge |
| GPU mapping publication | Existing intervals | Identical intervals in differential tests |

The avoided sort reduces CPU preparation work only; actual benefit depends on range counts and the share of ordered batches.

## Validation

The patch applies to pinned Mesa 26.3.1. A compiled differential C harness emitted identical flush intervals in 4,096 generated sequences. A full Mesa Linux build was unavailable.

Hardware benchmarking was unavailable. Please compare streaming frame times and mapping behavior at native 1080p on RX 9060 XT 16 GB and native 1440p on RX 9070 XT under Linux, with RT enabled and frame generation disabled.

### Pass 2B — dirty range model and integration

| Standard mapping fixture | Upstream `45591b0` | `d20f287` |
|---|---:|---:|
| Sort operations | 60 | 15 |
| Sorted/merged output digest | `d6412133a1a795ad` | `d6412133a1a795ad` |

Both variants passed the Rust model oracle with identical rejection digests. The fixture contains ordered inserts, backward-extending merges and out-of-order inserts. The sort was skipped in 45 of 60 synthetic flushes. The [separate standalone C model](https://github.com/lobomfz/VIctory-xmem/pull/222#issuecomment-7390556018) reported 5.028 → 1.928 µs for 2,048 ordered disjoint ranges and 38.332 → 38.416 µs for 2,048 unsorted ranges. Its 10,000-round differential check matched the unconditional-sort result. Neither model is a full Mesa build. The real RADV alias workload was Unsupported locally, so the frequency of ordered batches and frame-time impact on Linux remain unverified.

An integration simulation with #217 at `8754a4b` found six conflicts confined to nested patch hunk offsets. The actual C changes combined cleanly. After recalculating the offsets in a temporary copy, the patch parsed and both model variants passed with their individual digests. Once either PR lands, refresh the other PR’s nested hunk offsets against the resulting main branch. Both PRs are currently independently mergeable against main.

```sh
./tools/benchmark-suite/run compare 45591b0f6daf6f5d2a738307d72713428c958633 d20f2878fa36510fd0920bcbd736859abc54ec1a \
  --cpu-only --suite mapping --profile standard --out local/benchmarks/pass2b-222-model
```


### Queue refresh — 2026-12-05

Merged upstream main `b581f7e0a8086158953a64068ba29305d5450d68` into the existing branch without rewriting history. New head: `268c1737520d004154d46241c22218f7ebd6c79e`. The existing ordering assertion is retained. After #217 or #222 lands, regenerate the remaining patch header and recheck application.

[Fresh pinned CI audit](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47466412636) is the verification record for this revision; previous tests apply to the previously stated heads. #528 remains a separate policy prerequisite, not a runtime dependency. No new gameplay or GPU timing claim.


---

# PR #217 — perf(radv): reuse the cached mapping cursor

## Standard benchmark — 2026-12-05

[Reproducible CI result](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47503640056/job/145622974634) · head `52b3ad4f443d` · Linux hosted CPU-only, Standard, four ABBA blocks (8 runs per arm).

| Workload | Baseline (ms) | Candidate (ms) | Time change | Verification |
|---|---:|---:|---:|---|
| RADV shown cursor model | 0.171 | 0.124 | **−27.15%** | Identical |

Baseline `b581f7e`. Synthetic model, not actual Mesa driver or GPU measurement; actual alias workload unsupported.

Negative values indicate reduced CPU time. Synthetic workloads, not gameplay FPS.

---

## What this does

Reuse the cached mapping cursor.

## Checks

- N/A: intended identical mapping writes with fewer root searches; differential model matched.
- N/A: no runtime switch added or changed.
- [x] No unrelated cleanup: Single Mesa patch optimization.
- [ ] A test must exercise the change: 32,768 generated operations in earlier C differential harness; matched patch model; final-head live RADV build and targeted before/after gate pending.
- [x] Queue checked on 2026-12-04: #222 shares nested patch offsets; independently mergeable code, refresh offsets when either lands. #483 is separate RADV memory work.
- [ ] Run `cargo xtask policy` on the final revision; no new game assets or build output intended.

## Verified

Current review head: `9afefccfa8e4c1333cd4705cddf59d325c962f4e`. Existing measurements and commands are retained below at their original revisions. No fresh compile, policy or hardware test is claimed by this metadata review.

## Cost

Synthetic root searches halved in one workload; live driver performance unmeasured.

---

## Detailed implementation and historical validation

The driver restarts a red-black tree search after every already-mapped fragment in a requested range. Advance to the successor of a matching entry because the cache was read only. After an attempted mapping update, search again because the update can invalidate the saved node.

The driver tests the same ranges and issues identical mapping writes, maintaining the same resource bookkeeping and operation order. A fully cached span of K fragments uses one root search followed by successor steps instead of K root searches. The expected benefit is lower CPU time in the submission path when cached spans are fragmented.

## Quantified work reduction (synthetic harness)

| Operation | Previous | Updated |
|---|---:|---:|
| Root searches, fully cached 256-fragment walk | 256 | 1 (99.6% fewer) |
| Root searches, randomized replacement workload | 56,798 | 28,399 (50% fewer) |

These are tree-search counts, not driver timings or FPS. Real gains depend on mapping fragmentation and submission-path cost.

## Validation

The patch applies to pinned Mesa 26.3.1. A compiled C harness used Mesa's red-black tree implementation with AddressSanitizer and UndefinedBehaviorSanitizer. It compared cache entries, counts and exact mock write sequences across 32,768 randomized operations with injected mapping failures. A synthetic fully cached 256-fragment walk used one root search instead of 256. The randomized remapping workload performed the same number of searches. A full Mesa Linux build was unavailable.

Hardware benchmarking was unavailable. Please compare cold and warm streaming, the frequency of multi-fragment hits and frame times at native 1080p on RX 9060 XT 16 GB and native 1440p on RX 9070 XT under Linux, with RT enabled and frame generation disabled.

### Follow-up on mapping replacements

Reuse the known first cached overlap when invalidating a replacement range. The split and removal rules, lock, mapping writes, and error handling stay the same. A Mesa 26.3.1 differential harness with ASan and UBSan matched 32,768 generated operations. In that synthetic workload the root-search count fell from 56,798 to 28,399.

### Pass 2B — matched patch-model verification

`8754a4b` also retains the next matching entry across a gap or mismatch. It starts at the end of the half-open replacement range. Dropping overlapping aliases and inserting the replacement can change tree links while leaving that entry allocated. The lock, mapping writes, failure handling and reference bookkeeping stay in place.

| Standard mapping fixture | Upstream `45591b0` | `8754a4b` |
|---|---:|---:|
| Synthetic tree lookups, including blank operations | 22,080 | 11,520 (−47.83%) |
| Alias-state digest | `d900c833ac4c68f9` | `d900c833ac4c68f9` |

Both runs passed, including identical rejection digests. The Benchmark Suite selected the baseline and match-reuse variants from the corresponding patch files. Its Rust tree model measures lookup counts and interval equivalence. The [separate C model](https://github.com/lobomfz/VIctory-xmem/pull/217#issuecomment-7390550287) reported 96 → 1 lookups per alternating gap/match call and matched interval state, reference counts and mirror-update hashes across 2,000 randomized sequences. The sanitizer run cited above applies to the earlier replacement change. The full patched Mesa driver was not built or executed here. The real `mapping/radv_um_alias` workload was Unsupported on this host.

```sh
./tools/benchmark-suite/run compare 45591b0f6daf6f5d2a738307d72713428c958633 8754a4b06ff1ab04c7c6d79b7b42bd143d555af1 \
  --cpu-only --suite mapping --profile standard --out local/benchmarks/pass2b-217-model
```


### Queue refresh — 2026-12-05

Merged upstream main `b581f7e0a8086158953a64068ba29305d5450d68` into the existing branch without rewriting history. New head: `52b3ad4f443dd3030b7a9a2cc7346ad7ec3b85d4`. Both Mesa changes remain independent; after either lands, regenerate the other's shared hunk header and verify `git apply --check --index` against the pinned Mesa tag.

[Fresh pinned CI audit](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47466412636) is the verification record for this revision; previous tests apply to the previously stated heads. #528 remains a separate policy prerequisite, not a runtime dependency. No new gameplay or GPU timing claim.


---
