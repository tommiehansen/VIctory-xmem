## TL mandatory public PR format — 2026-12-08

User directive: every current and future PR must begin with these four exact level-two headings in this exact order, with no preceding text:

```markdown
## Why

<Concise problem, motivation and summary.>

## What changes

<Concise implementation summary.>

## Synthetic Benchmarks

<Relevant benchmark table with measured before/after, units, paired delta, scope and CI/evidence links. Use N/A for non-performance changes or Awaiting results where actual measurements are unavailable.>

## Why this should be merged

<Concise maintainer-facing merge rationale, including explicit hold/draft/negative disposition where applicable.>

---

<Follow-up measurements, detailed validation, compatibility, dependencies, reproduction instructions and historical evidence.>
```

All PR titles follow upstream conventional-commit style `type(scope): description`, e.g. `chore(run): refresh quality presets, defaults, and launcher recs` (#794), `perf(shader): ...`, `fix(gpu): ...`. Use lowercase type/scope and sentence-style descriptions, preserving technical acronyms. Maintain the four-section summary as results change; put the current meaningful positive OR negative benchmark table at the top, and retain prior evidence below the separator. Do not equate correctness or compilation with performance. No internal role names or handover instructions in public text. This format is mandatory for BTD initial publication and PRC ongoing completion, including all future follow-ups. No code, state, ownership or benchmark acceptance change.

## Acronyms and evidence
Preserve uppercase technical acronyms (GPU, CPU, AMD, RDNA, RT, HWRT, VRAM, RAM, HLE, RADV, VKD3D, XMEM, DXIL, SPIR-V, NIR, ACO, SSA, CFG, IDOMs, BDD, SGPR, VGPR, SMEM, VMEM, SALU, VALU, LDS, UAV, SRV, CBV, PSO, ABI, SIMD, BMI2, BC7, FP16, CI, FPS), proper names and exact code identifiers. Use English. Include absolute and percentage changes, units, scope, reproducible CI links, and actual limitations. Distinguish paired changes, pooled medians, CPU/GPU timings, static compiler evidence and title FPS. Preserve all prior evidence; no invented measurements or misleading merge rationale. Do not equate correctness/compilation with performance.

## Publishing gate
Apply to all new PRs under the P0 sequential reset. Do not reopen or edit closed historical PRs. Additional headings may follow the four mandatory headings.

## External research provenance — mandatory (2026-12-07)
For any externally inspired implementation, explicitly credit the original project/authors in **Why**, with the exact reference commit/PR/document link. Explain what is independently implemented for XMEM, adapted, or actually reused/ported; verify licensing and preserve notices where applicable. Distinguish reference-project performance from measured XMEM results. Cite XMEM-specific research, design differences, tests and limitations. Lead must preserve these references through handoffs; PR must verify attribution before publication and retain it during revisions. Retrieve original references only when needed for a newly assigned task. Do not invent credit or imply a direct port where only the mechanism inspired the work. Preserve the four required headings, English, first-person singular and all existing qualification gates.

## HWRT dependency tree — mandatory user rule
Every HWRT upstream PR must have a dedicated `## Dependency Tree` after the four mandatory headings. List all four linked PRs, mark the current layer, explicitly state prerequisites and draft release condition: #825 Foundation → #833 Memory → #834 Geometry → #842 Build. Foundation ready; downstream drafts stay draft until all preceding layers merge and isolated diff against main is verified/requalified as applicable. Never promote all drafts merely on Foundation merge; PR #1 alone promotes sequentially. No upstream merges by agents.
