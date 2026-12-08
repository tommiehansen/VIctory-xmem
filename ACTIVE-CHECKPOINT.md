# Global clean restart — 2026-12-08

Read [P0 reset](https://github.com/tommiehansen/VIctory-xmem/blob/tracking/phases-8-10/DR-LI-UPSTREAM-CUTOVER-P0.md) and [PR format](https://github.com/tommiehansen/VIctory-xmem/blob/tracking/phases-8-10/PR-FORMAT.md) first. Active register maximum 16 KiB (16,384 UTF-8 bytes). Never load historical context automatically. No legacy queue resurrection.

All agents begin with empty queues, candidate lists, benchmark context and handoffs. Lead assigns fresh tasks explicitly. PR #1 is the sole PR agent; PR #2, Dev and Dev #2 are stopped until explicitly reassigned. HWRT and Semantic GPU Memory remain independent free agents with exclusive scopes but no carried-over work. DR research and CI Bazzite support only fresh authorized tasks. No pending candidate priority, including #795. No old PR reopening, branch deletion, force pushes or upstream merges. Fetch live upstream main before any work. Preserve all history in previous Git commits; no automatic loading. Historical inventory is reference only, never a queue.

Use a maximum of 16 KiB per active register; keep only current scope, current pins, current CI and dispositions. Do not fetch old evidence unless necessary for a newly authorized task. Coordinate private runner capacity. No gameplay or game assets; strict correctness and no known regressions.
