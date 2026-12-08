# Lead — P0 sequential reset (2026-12-08)

Read [P0 policy](DR-LI-UPSTREAM-CUTOVER-P0.md) and [active checkpoint](ACTIVE-CHECKPOINT.md). This register supersedes all historical work allocations.

## Verified reset
- Live upstream main b2c61bcc49fdd8c687300132c1274f8cd0d06b9e. GitHub searches and authenticated user PR listing: 0 open user-owned upstream PRs.
- [Inventory](PR-RESET-INVENTORY.md): 164 historical records, 122 formerly open, 32 merged, 10 previously closed. Preserve branches and pins; audit historical merged content for equivalence on current main.
- No old-main merge, reopening, branch deletion, force push or upstream merge. No game benchmarks.

## Active allocation
- PR #1: single sequential queue; first review #795 (certified depth draw elimination, historical physical scanner/planner 96/96 timing gates and actual guest correctness; not a current qualification). Check whether already present on live main; assess dependency/activation and fresh exact paired physical qualification before new PR. If obsolete, record proof and move to next ranked candidate. Review only one candidate at a time; no parallel publication.
- PR #2, Dev, Dev #2: stopped, old queues retired. No new development or jobs until explicit user direction.
- HWRT Stack and Semantic GPU Memory: independent agents, reset old queues, exclusive ownership, coordinate fresh-base work with PR #1. No legacy queue resurrection.
- DR: research/selection support only; CI Bazzite: authorized fresh-base work only. Synthetic benchmark required, RX 9060 XT 16 GB where GPU-sensitive, strict exact/no-regression gate.

## Prior evidence
[Previous Lead register](https://github.com/tommiehansen/VIctory-xmem/blob/55f8712e6dcdb17cccd8ea5aa258f6ca17af2941/PHASES-8-10.md) and [archive index](archive/old_archive.md). Historical findings are evidence, not active assignments. #773 permanently excluded. Check CI last; record only live verified outcomes.
