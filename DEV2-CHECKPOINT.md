# Dev #2 — Batch 1 closed (2026-12-08)

**Latest user directive:** No regressions. Prioritize material performance improvements of at least 10% in relevant measured workloads; avoid many small patches and prolonged marginal tuning. Do not equate synthetic improvements with game FPS. Preserve all prior evidence and branches. No further work on the three rejected candidates in this batch.

Authority: [Lead register](https://github.com/tommiehansen/VIctory-xmem/blob/tracking/phases-8-10/PHASES-8-10.md), [P0](https://github.com/tommiehansen/VIctory-xmem/blob/tracking/phases-8-10/DR-LI-UPSTREAM-CUTOVER-P0.md). Dev #2 has no authority to publish upstream or independently assign a fourth historical candidate. HWRT excluded. Hosted CI first; Bazzite for necessary physical measurement only, target <=10 minutes, >15 requires Lead approval.

## Terminal dispositions — 3/3 completed, 0 PASS, 3 REJECT

New-main baseline: 56f83d7a82ec77c785d439f53d381813538ea9ae (last verified unchanged). All production source, original refs, logs and negative evidence retained. No PR handoff.

| Historical PR | Source / evidence | Disposition |
|---|---|---|
| #351 vector guest loads | 8dedca43c3e2dc1a2a7356293b30a7fb051f1bae; structural preflight 5406d762951a11f242acbf72e28bba889646a25c | REJECT: original final prep 11/12; isolated follow-up 10/12. |
| #352 wide SMEM page reuse | d88117e506600b7868b97a885d22436bc2d51239 | REJECT: physical 14/16; prep 10/16. |
| #646 bounded relative VGPR | c07b9d708b45e5eba088518fcadb07765d80cddf | REJECT: final prep 6/8. |

- #351: [physical CI](https://github.com/tommiehansen/linux-ci/actions/runs/47958273642) 30 exact arms, 240 pairs, 10/10 GPU gates, 222/240 wins; page-cross -13.63..-13.68%, missing -28.27..-28.29%, other shapes -0.11..-0.34%. ISA -49.45%, register/spill unchanged. [Original final prep](https://github.com/tommiehansen/linux-ci/actions/runs/47965609581) execution/correctness passed, performance rejected (+0.044179% fallback translation). [Hosted isolated preflight](https://github.com/tommiehansen/linux-ci/actions/runs/47968212319) exact tests passed, 15/15 byte-identical exported DXIL against exact-main prior export, 144 preparation pairs; optimized translation -14.441..-26.185%, total -11.963..-21.191%; fallback translation +0.847508%, total +0.202860%. Explicit gate REJECT_OR_ERROR, parsed metrics prove rejection despite green technical status. Stop; no more speculative retries.
- #352: [physical/prep CI](https://github.com/tommiehansen/linux-ci/actions/runs/47964009218) correctness/execution passed, performance rejected; 48 exact physical arms, 384 pairs, 192 preparation pairs. Aligned8 +0.05148/+0.05903% W32/W64; aligned16 -4.04791/-4.05475%; last8 -4.30967/-4.26129%; missing16 -12.43254/-12.19875%. Prep 6 positive metrics, max +1.18141%; ISA -29.47% aggregate. Reject, no further development.
- #646: [final CI](https://github.com/tommiehansen/linux-ci/actions/runs/47962020060) correctness passed, performance rejected; 24 exact native arms, 72 ACO compiles, 24/24 unchanged ISA/register/spill groups. Unknown M0 prep regressions +0.995139% W32 and +0.223499% W64, optimized phi up to -23.838%. Reject, no further development.

## Lead handoff

Batch 1 complete; request new three-candidate batch with >=10% material improvement potential and zero regressions, prioritizing larger structural improvements. All previously pending runs completed; no further private jobs submitted. Await explicit Lead assignment before starting a fourth candidate. No upstream writes. Full evidence and historical checkpoint preserved at [1040ad94](https://github.com/tommiehansen/VIctory-xmem/blob/1040ad940c5c7583ee07e6284090feada58d6c10/DEV2-CHECKPOINT.md).
