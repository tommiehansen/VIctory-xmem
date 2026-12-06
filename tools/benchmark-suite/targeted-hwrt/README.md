# Physical HWRT qualification (bounded synthetic replay)

Use this branch, not the public publication branches. The foundation #468 and its dependent stages 2–7 precede #429 and #452. The current public PR conflicts are not resolved by this fixture. On an AMD RDNA adapter with DXR 1.1 and Windows D3D12, install Rust, the repository build dependencies and DXC with SM 6.6. Check out the exact recorded package revision. From the repository root:

```powershell
powershell -ExecutionPolicy Bypass -File tools/benchmark-suite/targeted-hwrt/qualify-amd.ps1 -Revision <exact-package-commit> -Output C:\temp\hwrt-evidence
```

Set VICTORY_D3D12_ADAPTER to the intended hardware if more than one device is present. The script refuses non-AMD hardware, software execution, missing DXIL, unsupported DXR 1.1, failed signatures, incomplete row counts and oracle failures. It records compiler identity, shader hash, adapter/driver and raw rows. Keep results separate from the software direct_dispatch proxy.

- 32 physical indirect remap lifecycle arms: exact instances and fault counters, 16 submissions each; include prepare/record/submit-wait/retire. 
- 48 nested physical ray-chain arms per size (2, 256, 1024 instances; 144 total), 16 submissions each: index off/snapshots off; index on/snapshots off; index on/snapshots on. Two real BLASes, distinct guest-address keys, deterministic quarter-grid owner changes at generations 4/8/12/16 (all keys at size 2), repeated frees and address changes, real indirect remap, TLAS rebuild, inline ray queries and byte-exact remapped instance/counter/hit ID/distance oracle. Each instance is independently hit by a ray and every fourth column has an additional miss ray. All remapped records, counters, hit IDs and distances are compared exactly. This is a bounded synthetic RT visibility chain, not a representative captured title frame. The BLASes stay alive across the test. No production reclamation, VRAM/GTT soak, full title activation or gameplay FPS claim.
- Compare per-block medians of both mirrored measurements per arm, separately report prepare, record, submit and retire. Do not combine with earlier CPU-only benchmark percentages. Check exact code/compiler/driver and report fallback/failures.

Future qualification requires actual title replay, guest-derived command/resource ordering, sustained overlapping submissions, correct resource lifetime and physical per-pass GPU timestamps/VRAM/long soak. Do not make a public PR ready solely from compilation or the synthetic chain.

## Combined qualification package (separate tests, not one integrated frame)

Use a clean shader checkout at the exact tested PRC revision and provide its path and SHA via -ShaderCheckout and -ShaderRevision. The existing command now also runs the normal guest thin/async queue path and optionally both physical four-arm shader families. The script restores the temporary shader test inclusion in a finally block. GPU timestamps exclude readback in shader cases; per-frame guest tests serialize at the fence. No physical run is implied.

Local lawful title data must remain outside the repository. For a captured native frame use the existing `victory replay <capture-folder> --timing detailed --loops 8` (do not skip barriers, restore or clamps for production qualification). Preserve both exact captures and adapter/driver provenance. Do not mix shader packs with different root layout unless independently qualified. For BTD raw dispatch captures, use the existing BTD checkout's `tools/qualify-vk-capture.sh <manifest> <mapped.spv> <new-candidate-dir>` on a private capture and independently review exact output and lifetime before admission. This is an input path, not evidence that a title was replayed. Never publish private title resources or shader contents.
