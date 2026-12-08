# Dev #2 — batch 1 fresh-base checkpoint (2026-12-08)

Authority: [Lead register](https://github.com/tommiehansen/VIctory-xmem/blob/tracking/phases-8-10/PHASES-8-10.md), [P0](https://github.com/tommiehansen/VIctory-xmem/blob/tracking/phases-8-10/DR-LI-UPSTREAM-CUTOVER-P0.md), [PR format](https://github.com/tommiehansen/VIctory-xmem/blob/tracking/phases-8-10/PR-FORMAT.md). Only #351/#352/#646. Do not reopen old PRs or publish upstream. Max 16 KiB register; one active plus one waiting test request per owner. All required new correctness/activation/fallback/ISA/register/spill/performance gates before handoff to PR #1. Physical synthetic timing for #351/#352; actual shader preparation for #646. No old results as qualification.

## Fresh source

Exact upstream main `b2c61bcc49fdd8c687300132c1274f8cd0d06b9e` verified before each branch. Each compare is ahead=1 behind=0, no old ancestry. Historical PRs all unmerged. Relevant mechanisms absent from inspected new baseline.

| Old PR | Independent branch / exact head | Disposition |
|---|---|---|
| #351 | [dev2/batch1-351-vector-guest-loads](https://github.com/tommiehansen/VIctory-xmem/tree/dev2/batch1-351-vector-guest-loads) `75de4cab2b6b8227e8a95d87647392c22331ef85` | Pending qualification |
| #352 | [dev2/batch1-352-wide-smem](https://github.com/tommiehansen/VIctory-xmem/tree/dev2/batch1-352-wide-smem) `8290c382c3e697f6a5f81bfd83708f86a5b97259` | Pending qualification; no test result yet |
| #646 | [dev2/batch1-646-bounded-vgpr](https://github.com/tommiehansen/VIctory-xmem/tree/dev2/batch1-646-bounded-vgpr) `b9d286b9c742edf889c549bdaa45c61731446cb7` | Pending qualification |

- #351: new main bitcode.rs has older single-constant low-bit proof, not mask propagation for both operands and multiplication. Extract known-bit proof, historical scoped tests, cache version; leave clustering admission and scalar fallback unchanged. Three changed files.
- #352: new main memory_smem performs independent per-four-word address/view. Port wide one-page reuse to current address_plus/memory_view API; preserve number of fault notes; explicitly decline diagnostic loop-probe/fault-tag modes. Add historical scoped tests and cache version. Two changed files.
- #646: new main ir.rs uses rename and allocation-returning effects, not rename_with_order/effects_into. Port relative proof module to current interfaces; preserve original default-off fallback and cache separation, literal narrowing pre-SSA, conservative remaining proof. Add historical exact and preparation tests. Five changed files. Attribution preserved in module.

## Current qualification

- #646: fresh pinned baseline and candidate full Linux tests, 48 paired IR build blocks; Windows exact 140 supported Wave64 arms, 128 full-preparation timing arms, production compile requested. Still awaiting evidence. Final AMD ISA/register/spill and exact remaining supported cases not yet qualified. Candidate flag-off/on measurements must be distinguished from independent pinned baseline comparison.
- #351: fresh Windows base/disabled/enabled 15 exact and 15 production exports, 90 final ACO compiles across three AMD targets and both host waves requested. Still awaiting evidence. Host test-only fixture adapted to new baseline rather than importing old implementation. Export records matched root constants, expected words and fault arrays for future physical native execution. Physical timing and compiler/preparation regression gates remain.
- #352: production candidate created; independent fresh test request not submitted yet, respecting capacity. Required exact wide/crossing/missing/fallback cases, final AMD ISA and physical elapsed timing.
- No candidate qualified or handed off; no upstream publication, merge or reopen. Never treat pending tests as PASS. Process results and correct concrete defects before retry. Use exact current source SHA, independently review fixture changes, compare disabled and fallback against independent baseline, do not claim gameplay FPS. Recheck upstream before eventual handoff.
