# P0 HWRT Memory — restore bounded decoded meshlet upload cache

**Status: implemented, fresh qualification pending. Do not publish yet.** Keep stable #825/#833/#834/#842 unchanged. Owner HWRT; publication by PR #1 only after qualification and user authorization.

## Why
The user-verified #713 cache limit was omitted from consolidated Memory #833. Issue #658 describes GTT growth and severe stalls. Restore the 512 MiB cache-owned upload budget as correctness, independent of next-generation performance changes.

## What changes
Exact production [fde29e47](https://github.com/tommiehansen/VIctory-xmem/commit/fde29e47f2fafc4df259609386eb4c94d55a3fb2), on stable Memory e659cab6 via a4477a8a. Mandatory 512 MiB placement-aligned charge, batched LRU pressure trim and idle expiration, free invalidation, stale admission rejection and existing independent list/retirement ownership. No experimental packed allocation or scratch/remap changes. The limit covers cache-owned allocation charge, not total GTT. Fresh native correctness, WARP and physical resource-lifetime checks pending. No new FPS or regression-free claim.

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
