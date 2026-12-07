# DR XLII — Stencil Layout qualified production handoff to PR (2026-12-07)

PR owns extraction, publication and any subsequent changes to this pin. Dev stops development.

- Source btd/dr40-stencil-only-layout-20261207 @ cd64a6e57db568a302d261de7b62e89ba6946333, standalone base 8c4e6633098326b94873f86140974306824b0cce.
- CI47865774610 job146791567836 SUCCESS, all three strict paired timing gates and exact native round-trip tests. [CI](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47865774610).
- D24 twin wall -1.795758%, recording -15.173558%; D32 twin wall -3.288074%, recording -4.396135%; D32 no-twin wall -1.186443%, recording 0.000000%. 16 AB/BA+4 AA, A/A wall -2.615860%, +1.455691%, +0.943589% respectively. Exact stencil values, depth readbacks and driver footprint fields.
- Immutable stencil layout cached at buffer creation; optional boxed StencilCopy owns buffer and footprints, ordinary Twin optional field remains pointer-sized. No Depth Twin or PSO dependency. Same copy order and buffer lifetime, no shared fence modifications.
- Prior CI47863983711 failed D32 control timings; rejected pin preserved in DR XL. Extract only qualified source, verify integration, use mandatory PR format and measured scope. No game FPS claim.
