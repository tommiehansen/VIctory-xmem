# HWRT P0 conflict remediation — 2026-12-08

Current upstream main 12b7860fdc93180db8d6e084815f3744bb2b7e57. All four fresh source revisions verified via GitHub compare: exactly one commit ahead of their respective parent, zero behind, single exact parent. The existing public PR heads remain unchanged and dirty; the clean replacement chain is not published.

| Existing | Replacement source | Scope |
|---|---|---|
| #825 | b27976b0d46b526a00e1410b895498aa57cd10da | Foundation, 34 files |
| #833 | 084ff29f986fbc36993db14c333df2532e5be341 | Memory, 4 files, 512 MiB cap preserved |
| #834 | fc990d891f482436aa319e0086b61d125561c417 | Geometry, 3 files |
| #842 | 19d5c4c2ffcfe441466f0948150017ab7c8d13da | Build, 1 file |

Windows Foundation, Memory and Geometry exact qualification passed; Foundation timing checks passed. Current physical qualification remains pending. Build first current-base Windows export prepared with same-root verified dependency cache. Preserve all original gates, no old-history merge or force push; final PR owner must coordinate replacement disposition and verify live mergeability after publication. No unrelated optimization ahead of P0.
