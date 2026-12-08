# P0 HWRT Memory — restore bounded decoded meshlet upload cache

**Status: P0 QUALIFIED AND APPLIED TO UPSTREAM #833; verified live head 9bd893a2461ce960b5546598b252a7546391ccba.** User authorizes PR #1 to finalize and publish after qualification. Stable #825/#833/#834/#842 remain unchanged.

## Why
The user-verified #713 cache limit was omitted from consolidated Memory #833. Issue #658 describes GTT growth and severe stalls. Restore the 512 MiB cache-owned upload budget as correctness, independent of next-generation performance changes.

## What changes
Original production attempt [fde29e47](https://github.com/tommiehansen/VIctory-xmem/commit/fde29e47f2fafc4df259609386eb4c94d55a3fb2), on stable Memory e659cab6 via a4477a8a. Mandatory 512 MiB placement-aligned charge, batched LRU pressure trim and idle expiration, free invalidation, stale admission rejection and existing independent list/retirement ownership. No experimental packed allocation or scratch/remap changes. The limit covers cache-owned allocation charge, not total GTT. Fresh native correctness, WARP and physical resource-lifetime checks pending. No new FPS or regression-free claim.

## Synthetic Benchmarks
Pending new qualification. Historical evidence below is separate.

### Historical user validation — retain in eventual PR
Original [#713](https://github.com/lobomfz/VIctory-xmem/pull/713), [issue #658](https://github.com/lobomfz/VIctory-xmem/issues/658). Credit @khift363. Hardware: RX 7900 XTX, Ryzen 7700X, 32 GB RAM, CachyOS.

[Three-lap report and raw archive](https://github.com/lobomfz/VIctory-xmem/issues/658#issuecomment-7467400173), historical integrated revision [9463c94](https://github.com/tommiehansen/VIctory-xmem/commit/9463c94f6235cd6bb8f08e74b1eb3bc704b25a95). Reporter completed three laps, no meaningful residency growth versus earlier original RT. GTT endpoints 11,011 → 11,136 → 11,144 → 11,265 MiB. Peak sampled GTT 12,520 MiB, peak cache charge 512 MiB, versus earlier 20 GiB GTT limit. No reported remap OOMs, same-submission conflicts or in-flight violations. This was an earlier revision, not a matched A/B.

[Follow-up report](https://github.com/lobomfz/VIctory-xmem/issues/658#issuecomment-7494131612) on [416bcf8](https://github.com/lobomfz/VIctory-xmem/pull/713/commits/416bcf83122c0d892da8945aeede19fd3e0040c9): two approximately two-hour sessions with no real shared memory growth and no observable performance hit. Do not imply this user tested fde29e47.

## Why this should be merged
Restore the historically verified bounded ownership behavior in an isolated correctness patch. No packed allocation reintroduction. Review new physical/CPU evidence before promotion.

## Dependency Tree
Foundation #825 → Memory #833 + P0 cache correction → Geometry #834 → Build #842. Preserve stable refs and requalify changed ancestry.

## PR #1 correction and qualification — 2026-12-08
Original CPU CI 48097747891 and Windows 48097948251 failed compilation, not a measured runtime regression. Exact root E0425: `impl<T> MeshletCache<T>` in `decoded_cache.rs` names the wrong type. Corrected only the impl name in production [9bd893a2](https://github.com/tommiehansen/VIctory-xmem/commit/9bd893a2461ce960b5546598b252a7546391ccba), branch `hwrt/p0/pr-memory-cache-20261208`, directly descending from fde29e47 and stable Memory e659cab6. Physical fixture [5e15fe5d](https://github.com/tommiehansen/VIctory-xmem/commit/5e15fe5d2946044893dd96181d0d58957002e600), `hwrt/p0/pr-memory-cache-physical-20261208`, fixes `Host::execute(&[&list])`; test-only module. All four stable branch pins independently verified unchanged (foundation 305dfcb8, memory e659cab6, geometry 69375653, build b60efe70).

CPU [48100239703](https://github.com/tommiehansen/linux-ci/actions/runs/48100239703), job 147597295423, exact candidate 9bd893a2, actual Bazzite local-only execution: 4/4 PASS, no skipped tests, 131072 inserts over eight streaming laps, actual full 512 MiB accounting budget, idle, stale, duplicate, oversized and independent lease checks. Runtime 0.02 s for four tests (not a paired performance result). Technical/correctness passed; performance not_requested. Container layers reused, exact source checked out; source cache miss, compiled dependency checks performed. Public Windows producer [48100342806](https://github.com/tommiehansen/VIctory-xmem/actions/runs/48100342806), job 147597677626, exact queue 31d18ffe12ed8c00dbf12d6d803d5cffc2375480, exact test fixture 5e15fe5d, production 9bd893a2. Restores shared compiler cache before compile; pending WARP verdict and exported binary. No new private hosted compute. Do not retry old failed pins or duplicate current requests.

Physical next: require successful public producer, `windows-input` artifact exact digest and manifest; use current private main immutable GPU queue and byte-identical public job/windows-build.json + job/windows.ps1. Source declaration candidate 5e15fe5d (fixture), production 9bd893a2, baseline e659cab6. Use exact shared D3D12 template, isolated Xvfb, fresh Wine prefix, /ci-d3d12.sh, explicit RADV RX 9060 XT and no software adapter; unset VICTORY_D3D12_WARP after initialization so fixture asserts AMD adapter. Verify /inputs/source.txt and executable SHA-256, native device/driver, 96 real uploads / 393216 exact bytes after eviction, idle charge zero, no skipped or failed tests; log technical/correctness separately. This scaled physical lifetime test is not a full 512 MiB physical residency stress or title retest. Historical user comments independently confirmed; never claim testing of current revision. On successful complete qualification, fast-forward #833 branch from stable Memory to corrected production only, keep draft and update dependency tree/evidence. Reconcile and requalify #834/#842 changed ancestry before promotion; no force pushes, no upstream merges.


## P0 escalation — direct user authorization
User orders PR #1 to make #833 correction the blocking first priority until upstream head is actually updated. CPU 4/4 PASS and public WARP export 48100342806 SUCCESS (4 cache tests + 1 exact resource test, 393216 bytes). Verified public artifact 16185808012. Physical queue run 48103975694, immutable 6df3cc60020630c24137cb3067b2105b3e7a5adb, now submitted by HWRT; do not duplicate. After physical PASS update existing #833 head to 9bd893a2461ce960b5546598b252a7546391ccba and verify live head and historical user evidence. No redundant Lead approval, no force push, no merge. If physical fails, resolve directly as P0. Keep draft for #825 dependency.

## P0 publication complete
Physical CI 48103975694 job 147610562309 raw log verified: approved public artifact 16185808012, binary SHA verified, exact source/production/fixture pins; RX 9060 XT RADV GFX1200, AMD vendor 0x1002, 96 uploads, 393216 exact bytes after eviction, idle charge zero, 1/1 test passed, 0 failed/ignored, explicit correctness and execution passed; performance not requested. Bazzite local execute 11.896 s; no private hosted compute. CPU 4/4 and WARP 5/5 remain exact. Fast-forwarded existing #833 branch from e659cab6 to 9bd893a2 (3 commits/2 P0 files) without force. Actual upstream PR head verified, mergeable/draft. PR body updated with P0 evidence, historical #713/#658 reports, stable rollback pin and dependency tree; issue #658 comment 7523315800 posted. Stable refs not moved. P0 publication blocker cleared; #834/#842 remain draft and require ancestry reconciliation/requalification before promotion. No current gameplay retest or new performance claim.
