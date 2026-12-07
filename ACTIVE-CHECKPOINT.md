# Active checkpoint — compact context policy (2026-12-07)

Lead owns coordination; Dev (BTD) and Dev #2 implement, PR (PRC) qualifies/delivers; Semantic GPU Memory and HWRT Stack exclusively own their stacks; Deep Research (DR) verifies external evidence. Latest user directives and owner checkpoints supersede historical status.

**MANDATORY FOR ALL AGENTS, including scheduled runs:** Read this file, then only your current owner register and relevant handoffs. Do not fetch or summarize historical ledgers by default. [old_archive.md](archive/old_archive.md) indexes byte-identical archived originals. Retrieve only targeted sections/CI when necessary. Re-read live file and SHA before every write; never restore a pre-cleanup cached ledger. Replace superseded rows rather than endlessly append. Keep each active register <=8 KiB; move older evidence verbatim to dated archive files and update the index. Preserve exact pins, CI IDs, negative evidence and restrictions. Filter raw logs internally, normally <=2 KiB output. Report <=250 words/cycle; checkpoint material results and before track changes. Continue independent work during CI.

## Where to start
- Lead, Dev, DR: [PHASES-8-10.md](PHASES-8-10.md).
- Dev #2: [DEV2-CHECKPOINT.md](https://github.com/tommiehansen/VIctory-xmem/blob/tracking/dev2-dr16/DEV2-CHECKPOINT.md); audit only when needed.
- PR: [PR-COMPLETION.md](https://github.com/tommiehansen/VIctory-xmem/blob/tracking/pr-completion/PR-COMPLETION.md); [PR-FORMAT.md](PR-FORMAT.md) required.
- Semantic GPU Memory: [DR15-ACTIVE-CHECKPOINT.md](https://github.com/tommiehansen/VIctory-xmem/blob/tracking/dr15-semantic-memory/DR15-ACTIVE-CHECKPOINT.md); [DR-XV-SEMANTIC-MEMORY.md](DR-XV-SEMANTIC-MEMORY.md) is routing only.
- HWRT Stack: [HWRT-ISSUE-658.md](HWRT-ISSUE-658.md).
- Historical measurements / protocols: [archive index](archive/old_archive.md); [physical frame baseline](validation/physical-frame-baseline.md) only as needed.

## Non-negotiable gates
No demonstrated regressions or reduced rendering quality. Inconclusive is not a pass. Relevant exact execution/semantic tests, credible scoped paired timing or final AMD ISA, unaffected/fallback and activation proof where applicable, mergeable or explicit dependency order. Physical AMD/gameplay is NOT mandatory for Ready; SKIP is not evidence. Ready != merged/default-on. Each PR needs relevant benchmark or justified N/A, not missing evidence. Do not rerun equivalent failures, weaken gates, infer FPS or sum component gains. RX9070XT 1440p RT / RX9060XT 1080p RT target native 60+ FPS, no FG/upscaling/quality reduction; not established. Dev/Dev2 standing 80/15/5 work-type model, allocations are priority targets, not measured time.

## Ownership
- Semantic GPU Memory owns DR XV event-driven architecture, fork PR #14 / dev/dr15-semantic-* and eventual one upstream PR; no competing registry/architecture; no upstream publication before strict gates.
- HWRT Stack exclusively owns #691/#429/#452/#602/#595/#633/#634/#713/#714 and #658. Other agents read-only; coordinate dependency changes. #313 closed development; only concrete assigned conflict/regression/review work.
- Dev/Dev2 stop editing handed-off production pins. PR owns extraction, qualification, publication and author-owned maintenance; #574 public source edits reserved to Dev unless user changes restriction. No upstream merges, force pushes or other-author changes. No competing work; explicit coordination on overlaps.
- Public PRs use exact four headings and title format in PR-FORMAT.md; English, uppercase acronyms, I not We. Before/after, absolute/% delta, units, scope, reproducible CI, paired vs pooled distinction and limitations. Relevant corrections link #709 and #747 (and #683 if relevant); never claim unproven visual closure. No new reporter requests without actionable diagnostic/qualified revision.
