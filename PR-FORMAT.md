## TL mandatory public PR format — 2026-12-06

User directive: every current and future PR must begin with these four exact level-two headings in this exact order, with no preceding text:

```markdown
## Why

<Concise problem, motivation and summary.>

## What changes

<Concise implementation summary.>

## Benchmark results

<Relevant benchmark table with measured before/after, units, paired delta, scope and CI/evidence links. Use N/A for non-performance changes or Awaiting results where actual measurements are unavailable.>

## Why this should be merged

<Concise maintainer-facing merge rationale, including explicit hold/draft/negative disposition where applicable.>

---

<Follow-up measurements, detailed validation, compatibility, dependencies, reproduction instructions and historical evidence.>
```

All titles use the old human-readable format `Type: Scope - Description` or `Type: Description` if no scope is needed, with uppercase first letter of each component, preserving acronyms. Example exactly: `Perf: Texture - Stream Large BC tile bands into mapped staging`. Never use conventional-commit parentheses in PR titles (e.g. perf(texture): ...). Maintain the four-section summary as results change; put the current meaningful positive OR negative benchmark table at the top, and retain prior evidence below the separator. Do not equate correctness or compilation with performance. No internal role names or handover instructions in public text. This format is mandatory for BTD initial publication and PRC ongoing completion, including all future follow-ups. No code, state, ownership or benchmark acceptance change.

## Acronyms and evidence
Preserve uppercase technical acronyms (GPU, CPU, AMD, RDNA, RT, HWRT, VRAM, RAM, HLE, RADV, VKD3D, XMEM, DXIL, SPIR-V, NIR, ACO, SSA, CFG, IDOMs, BDD, SGPR, VGPR, SMEM, VMEM, SALU, VALU, LDS, UAV, SRV, CBV, PSO, ABI, SIMD, BMI2, BC7, FP16, CI, FPS), proper names and exact code identifiers. Use English. Include absolute and percentage changes, units, scope, reproducible CI links, and actual limitations. Distinguish paired changes, pooled medians, CPU/GPU timings, static compiler evidence and title FPS. Preserve all prior evidence; no invented measurements or misleading merge rationale. Do not equate correctness/compilation with performance.

## Immediate PRC audit (user directive)
Audit every user-authored PR in lobomfz/VIctory-xmem, prioritizing all 73 open PRs (Ready and draft). At least #691, #692, #693, #695, #697, #703, #704, #705, #707, #708, #710 and #313 fail the exact four-section opening. Inspect actual bodies, not only headings. Fix all deviations including missing separator, comparison table, stale/duplicated opening summaries and title style. Already compliant PRs stay unchanged. #313 is included solely for description-format correction per the user's all-PR directive; no development, CI, or status change. DR XV source remains exclusive. Preserve dependencies, attribution, evidence, external reports, negative results, limitations, commands, existing heads/base/state/draft/review status. No edits to others' PRs. Verify fresh PR metadata after each edit and report audited/changed/unchanged/blocked numbers and PR IDs. No CI solely for formatting. This is a mandatory publishing gate, not a suggestion.

## External research provenance — mandatory (2026-12-07)
For any externally inspired implementation, explicitly credit the original project/authors in **Why**, with the exact reference commit/PR/document link. Explain what is independently implemented for XMEM, adapted, or actually reused/ported; verify licensing and preserve notices where applicable. Distinguish reference-project performance from measured XMEM results. Cite XMEM-specific research, design differences, tests and limitations. Lead must preserve these references through handoffs; PR must verify attribution before publication and retain it during revisions. In particular use [Kyty research handoff](DR-KYTY-NATIVE-GPU-HANDOFF.md) for native occlusion, multi-draw and related work, and existing DR XV references for semantic memory. Do not invent credit or imply a direct port where only the mechanism inspired the work. Preserve the four required headings, English, first-person singular and all existing qualification gates.
