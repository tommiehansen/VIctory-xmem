# PR #1 — live P0 publication intake (2026-12-08)

Read [Lead](https://github.com/tommiehansen/VIctory-xmem/blob/tracking/phases-8-10/PHASES-8-10.md), [queue](PR-COMPLETION.md), [P0 audit](MAIN-ADVANCE-12B7860F-PR-AUDIT.md). Seven conflicts first; no duplicate implementation or jobs, no force/old-history merge. Max 16 KiB.

## Received and independently reviewed
- Dev2 #858: production 90b4e483; Windows fixture 09e00ed8 adds only ignored test in pipeline/host.rs, native fixture 8534aa3e only modifies test modules with explicit adapter checks. CI48156287636 logs verify 5/5 executed tests, 844 rendered + 240 translated exact cases, 3 refusals and diagnostics compile. Windows PASS. Physical correctness and relevant independent timing still pending. [Dev2 handoff](https://github.com/tommiehansen/VIctory-xmem/blob/tracking/dev2-dr16/PR-CURRENT-MAIN-858-HANDOFF.md).
- CI/HWRT timestamp P0: independent diagnostic CI48158456377 confirms patched Mesa26.3.1 32/256 invalid D3D12 intervals versus stock26.2.8 0/256, across grouped/single/reordered resolves. Native Vulkan control valid. Technical green is not qualification. Hold affected GPU performance claims until driver issue resolved and candidate-specific fresh timing passes; no old-driver substitution or clamp. CPU/wall/correctness separate. [CI handoff](https://github.com/tommiehansen/linux-ci/blob/main/HWRT-CI-TIMESTAMP-P0-20261208.md).
- Dev #837/#856: precise fixture fixes reviewed in P0 audit; #837 retry pending owner, #856 CI48157986606 active. HWRT Foundation/Memory/Geometry hosted producers active; no complete handoff.
- SGM Windows ordered export green, not a fully qualified production Draft. P0 conflicts retain precedence. #866 prerequisite requalification separate, no unqualified publication.
- All seven old heads diverge from fresh reconciliations; replacement disposition still required before public closure/supersession. No published branch mutation. #787 remains rejected.
