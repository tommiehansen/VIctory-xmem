# Semantic GPU Memory — independent; no assigned work — clean restart (2026-12-08)

Read [P0 reset](https://github.com/tommiehansen/VIctory-xmem/blob/tracking/phases-8-10/DR-LI-UPSTREAM-CUTOVER-P0.md) and [PR format](https://github.com/tommiehansen/VIctory-xmem/blob/tracking/phases-8-10/PR-FORMAT.md). Active register maximum 16 KiB (16,384 UTF-8 bytes). Never load historical context automatically. No legacy queue resurrection.

Active queue: empty.
Active candidate: none.
Active benchmark evidence: none.
Pending assignments: none.

## Explicit user authorization after reset — 2026-12-08
Continue semantic GPU memory compatibility and relevant private CI tests; no upstream push/PR/merge. Exact upstream base b2c61bcc49fdd8c687300132c1274f8cd0d06b9e. Fresh-base work only; no legacy queue reactivation.

- Compatibility branch dev/dr15-semantic-compat-20261208: 4d02ac30 resolved 21 compiler errors; portable, normal and diagnostics compilation pass. Hosted 47952507258: native final persistent replica test fails command-list close after 47 successful steps; replay strict gates fail. Conservative semantic-only synchronization fix 37af937157b3395603f262bd17bc4bf079752c5a, full hosted 47955561215 pending. Cause hypothesis unconfirmed.
- Physical synthetic staged mechanism: 6912 exact frames, strict performance rejected; sparse bytes -98.44%, burst bytes -96.48–96.49%, dense total -4.57/-2.38%, burst GPU +5.62/+8.53% (1/4 MiB).
- Physical synthetic gather mechanism: 6912 exact frames, burst GPU -51.36/-51.73% and total -9.20/-3.31% vs staged. Validator error on excluded-region dispatch count independently audited; full strict performance remains rejected. Not production equivalence. Detailed execution evidence retained privately.
- Isolated fork branch dev/dr15-semantic-gather-20261208: 5cb8e394a80050b841979fa995d055ea06fd17ea. Opt-in (default off) same-arena immutable gather, bounded aligned regions, separate direct prelude, original copy fallback; matched WARP probe 47955605629 pending. Do not promote until actual activation, correctness and strict paired performance pass.
- Remaining: verify synchronization candidate and diagnose any persistent replica failure; evaluate native gather probe; fix private validator before any follow-up physical run. No gameplay or assets.
