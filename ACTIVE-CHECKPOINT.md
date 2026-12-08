# Active checkpoint — P0 sequential reset (2026-12-08)

**MANDATORY: read [P0 policy](DR-LI-UPSTREAM-CUTOVER-P0.md) first. It supersedes every historical allocation, handoff and checkpoint.** [Original inventory](PR-RESET-INVENTORY.md); [current Lead register](PHASES-8-10.md). No old queue resurrection.

- PR #1 / PRC is the only PR agent. Sequential review, qualification and fresh publication, one PR at a time. PR #2 stopped; all previous category splits and migration queues retired.
- Dev and Dev #2: STOP. Empty active queues; no implementation, CI dispatch or publication until explicit user direction. Preserve source, branches and evidence.
- HWRT Stack and Semantic GPU Memory: independent free agents, old queues cleared, original PRs closed. Acknowledge reset; independently select fresh-base work, coordinate exclusive ownership and publication with PR #1.
- DR supports selection, no competing implementation. CI Bazzite supports authorized fresh-base work only. Scheduled agents read live P0.
- Verified at reset: 0 open user upstream PRs; inventory 164 (122 formerly open, 32 merged, 10 previously closed). Upstream main observed b2c61bcc49fdd8c687300132c1274f8cd0d06b9e; fetch live before any new branch/publication. No old-main merge, force push, branch deletion or upstream merge. Never reopen old PRs. #773 permanently excluded.
- Requalify exact production activation, correctness, unchanged rendering, paired performance, fallback and ownership. No known regressions, no weaker gates. Physical RX 9060 XT synthetic tests for GPU-sensitive work where applicable. No game benchmarks, assets or extrapolated FPS.
- Follow [PR format](PR-FORMAT.md): upstream conventional titles and four mandatory headings, including **Synthetic Benchmarks**. Report concise RX 9060 XT 16 GB or Windows/WARP and measured deltas, no private infrastructure. One active private job plus one waiting per owner; coordinate globally.

## Owner routing
- PR: [PR-COMPLETION.md](https://github.com/tommiehansen/VIctory-xmem/blob/tracking/pr-completion/PR-COMPLETION.md).
- Dev: [frozen checkpoint](DR-L-CONTINUATION-DEV-CHECKPOINT.md).
- Dev2: [frozen checkpoint](https://github.com/tommiehansen/VIctory-xmem/blob/tracking/dev2-dr16/DEV2-CHECKPOINT.md).
- HWRT: [HWRT-ISSUE-658.md](HWRT-ISSUE-658.md).
- Semantic GPU Memory: [DR15-ACTIVE-CHECKPOINT.md](https://github.com/tommiehansen/VIctory-xmem/blob/tracking/dr15-semantic-memory/DR15-ACTIVE-CHECKPOINT.md).

Compact context: live file/SHA before write, active registers <=8 KiB, preserve exact prior evidence in Git history, archive index as needed. Check CI last; report <=250 words per cycle. Previous [active checkpoint](https://github.com/tommiehansen/VIctory-xmem/blob/55f8712e6dcdb17cccd8ea5aa258f6ca17af2941/ACTIVE-CHECKPOINT.md) is historical evidence only, not instructions.
