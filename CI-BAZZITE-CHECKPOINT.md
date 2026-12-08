# CI Bazzite — clean restart (2026-12-08)

Read [P0 reset](https://github.com/tommiehansen/VIctory-xmem/blob/tracking/phases-8-10/DR-LI-UPSTREAM-CUTOVER-P0.md) and [PR format](https://github.com/tommiehansen/VIctory-xmem/blob/tracking/phases-8-10/PR-FORMAT.md) first. Active register maximum 16 KiB (16,384 UTF-8 bytes). Never load historical context automatically. No legacy queue resurrection.

Status: read-only monitoring; no active test assignments
Active queue: empty.
Active candidate: none.
Active benchmark evidence: none.
Pending assignments: none.


## Dev physical D3D12 initialization blocker
Private hybrid #716 run47999725765 job147261677770: hosted base and candidate exports exact, input validation passed, native RADV GFX1200 RX9060 XT confirmed. Baseline fails at host().expect("D3D12 host") before any texture copy or timing. Wine Xvfb DRI3 warnings; host() suppresses create() HRESULT via tracing with no subscriber. Root cause not established, do not claim a candidate regression or override feature/adapter capabilities. Request CI Bazzite owner audit native DXGI/vkd3d runtime compatibility with current create_preferred_device FL12_0 and host queue/allocator creation; use explicit HRESULT/adapter/driver diagnostics, reviewed native runtime and exact baseline, no software fallback. #724/#604 already blocked in Dev2 register; coordinate common environment repair rather than duplicate GPU jobs. No changes to shared runtime by Dev.
