# Architecture: GPU - Replace Legacy Memory Tracking with Event-Driven Semantic GPU Memory

**DRAFT DELIVERY TEMPLATE — NOT QUALIFIED FOR PUBLICATION.** Replace the final benchmark section with verified final-pin evidence; do not publish until all correctness, compatibility, lifetime and performance gates pass.

## Why

**This is a substantial GPU memory architecture change derived from LARP and LARP-AMD, adapted to VIctory-xmem through independent research, additional optimizations, compatibility work, correctness validation, and extensive performance testing.**

The legacy refresh path discovers CPU modifications and prepares copies at submission time. The event-driven architecture aims to retain explicit resource ownership, capture immutable writes when the title announces them, and avoid redundant discovery, staging, and synchronization.

## What changes

- Unified semantic ownership and lifetime registry, event-time HeapFeed, native Pieces, pager and root/descriptor integration.
- Transactional 60-site activation for the pinned title build; no mixed partial hook installation.
- Original reference implementations: [LARP](https://github.com/larpcity/larp) and [LARP-AMD](https://github.com/iceboerg00/larp-amd), including [LARP-AMD 4.5.1 / 52b27468](https://github.com/iceboerg00/larp-amd/commit/52b27468d8b3126c0d89d449e978b2af69a61d94) by larp-amd-fix, [#248](https://github.com/iceboerg00/larp-amd/pull/248) by missionaryj (deduplication outside the feed lock), [LARP #2411](https://github.com/larpcity/larp/pull/2411) by BingYanchi (pager allocation), [#936](https://github.com/larpcity/larp/pull/936) by Logan1h (coalescing), and [#1309](https://github.com/larpcity/larp/pull/1309) by Arno500 (unlocked capture).
- Independent XMEM adaptations: exact revision/epoch validation, historical event-time snapshots, native queue/fence integration, fault-safe AVX2 comparisons, concurrent publication and bounded snapshot reuse, exact WARP readback and independent A/B and A/A qualification. Retain all original source attribution and licenses.
- Activation: set VICTORY_SEMANTIC_NATIVE=1 before launching the supported pinned title. HeapFeed deduplication currently has a separate VICTORY_HEAP_DEDUP=1 opt-in. Default legacy route remains unchanged. Final activation instructions must match the qualified pin. Unsupported resource cases must safely retain legacy behavior; arbitrary persistent mapping and all ABI/storage cases must qualify before this PR is published.

## Benchmark results

**Publication blocked.** [Current qualification CI](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47826851117). Earlier pins are diagnostic evidence, not final results. Include exact baseline/candidate times, units, paired direction and percentage for clean, sparse, dense, burst; p50/p95, CPU preparation, announcement/packing, completion intervals; sparse/dense/concurrent dedup; independent runners and A/A controls; native/portable, mixed/legacy, lifetime/memory and activation evidence. No unverified gameplay FPS claims.

## Why merge

Expected architectural benefits are lower redundant CPU discovery and upload traffic, predictable ownership and resource lifetime, and compatibility with XMEM's existing submission paths. Only claim benefits substantiated by final-pin measurements and correctness results. Include exact safe fallback limitations and reproduction commands. Link relevant source commits, CI and issues #709/#747 where applicable.
