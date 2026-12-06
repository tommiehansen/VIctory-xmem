# Dev #2 — DR XVI (2026-12-07)

User assigned independent Xbox semantic acceleration, separate from Dev DR XIV. Lead coordinates; PR qualifies/delivers successful pinned candidates. 80% production / 15% initial validation / 5% handoff. No edits to other role branches, HWRT, DR XV, #313, upstream merges or force pushes. Lead ACTIVE-CHECKPOINT and PR-FORMAT apply. Base upstream 8c4e6633098326b94873f86140974306824b0cce.

| Track | State | Scope |
|---|---|---|
| A1 25% | Investigating | Cache-only sync after exact adjacent full partial-flush host wait; retain parser/batch bookkeeping. Distinct from #672 enhanced group wait coverage. Unknown/ranged syncs fall back. Audit reports scoped partial flush slower with copy/indirect; do not assume speedup. |
| A2 20% | Audited | Existing computed constant M0 branch 2b90396e2c1a5ff19deaf96f2b84cf687305dadd; do not repeat it. Dynamic bounds/phi/conditional requests remain. |
| A3 20% | Research | Ledger 10.P1.1 cross-stage outputs not implemented. Need paired exact PSO signature and export/side-effect proof, not position-first #664. |
| A4 15% | Candidate CI queued | dev2/dr16-small-indirect-clamps-20261207, code 996d0ef86a4b8ddcee0e7b9dbf20c1c12fdf7b47, CI head db835f84d341967e099a31fd8411be93209a01a7, run 47717609231. Parent #692 3f6c13bba82c253bcdd5610706b032f62cfa7fa1. Opt-in exact 2/4/8 records, private fixed arrays and one group CAS, no LDS/group sync; original clamp fallback. WARP 1728 planned readback cases and 48 paired GPU producer→clamp→ExecuteIndirect rows. No results yet, not handed off. |
| A5 10% | Research | #693 exact native ABI foundation 209dcaa04452c0e0a7569bad2d8a72f448e071bf; specialize only proven ranges. |
| A6 10% | Audited | Previous conservative dispatch-uniform SSA proof 2c60ea08568358c4aadee81fa06eb04ee7c01e7f had no established translated waterfall removal. Need EXEC-aware proof and positive real lowering. |

No measured AMD timing or title FPS. No new public PR yet.
