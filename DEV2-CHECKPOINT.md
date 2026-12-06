# Dev #2 — DR XVI (2026-12-07)

Independent Xbox semantic acceleration, separate from Dev DR XIV. Lead coordinates; PR qualifies/delivers successful pinned candidates. 80/15/5 target, time split not instrumented. No edits to other role production branches, HWRT, DR XV, #313, upstream merges or force pushes. Lead ACTIVE-CHECKPOINT and PR-FORMAT apply. Base upstream 8c4e6633098326b94873f86140974306824b0cce.

## A1 (25%) — transferred to PR
- Exact pin c64d5f0aca967631a921649a6a4132b2febf59fd, dev2/dr16-adjacent-cache-sync-20261207. CI [47717937792](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47717937792) PASS. Actual thin replay WARP: 6→3 recorded UAV barriers per round, 512 identical output words each, two reset rounds. Opt-in VICTORY_ADJACENT_CACHE_SYNC=1; exact adjacent known full partial-flush and cache-only flags in same replay chunk; parser/batch state maintained. Unknown/ranged/direct/other-command/chunk fallback. Distinct from #672. No elapsed claim. Scoped partial flush audit showed copy/indirect cost; broad mechanism not pursued. PR handoff ledger 7431dc9cea495302a85aac6afd38459419726d46; no further Dev #2 edits. PR owns elapsed/cold/mixed and graphics/copy/indirect validation.

## A4 (15%) — width 2 qualification pending
- Parent #692 3f6c13bba82c253bcdd5610706b032f62cfa7fa1. Initial code 996d0ef, CI [47717609231](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47717609231) PASS: 1728 exact arguments/budget comparisons; 48 real WARP GPU producer→clamp→ExecuteIndirect rows, eight paired comparisons per width.
- Paired median total elapsed delta: width2 -52.75 us (-1.80%, 6/8 wins); width4 +121.25 us (+1.66%, 3/8); width8 -74.05 us (-0.56%, 5/8). Recording +0.97/+4.30/+1.89%. Width4/8 parked. Not physical GPU time.
- Narrowed production pin 3f4777ace4436a07e43ae4f7d984056d7a4d5e02, branch dev2/dr16-small-indirect-clamps-20261207. Only width2 opt-in VICTORY_INDIRECT_SMALL_RECORDS=1; other widths and PSO failure fallback. Cached enable; no LDS/group synchronization, ordered single group CAS, original budget semantics. New actual bound→ExecuteIndirect mixed activation test CI [47718712452](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47718712452) in progress at checkpoint. No handoff yet; verify activation and baseline/cold/mixed before delivery.

## A6 (10%) — blocked
- Independent pin 1bfd679d33d141e9643e6bae33be3947b1d7bed5 on dev2/dr16-uniform-fixed-descriptor-phi-20261207. Source-level fixed root-table equal locator across LanePhi leaves, reject dynamic and waterfall loads; no lane broadcast. Translator version 22. First CI47718288363 test import failure corrected. CI [47718643716](https://github.com/tommiehansen/VIctory-xmem/actions/runs/47718643716) Linux 309 passed/1 failed/2 ignored: new equal-table fixture rejected at offset 264, descriptor address/format read as data. Windows pending at checkpoint. Investigate descriptor_data_part provenance vs fixture; do not broaden admission or publish without exact real lowering. Prior 2c60ea0 proof not repeated. Wave64, partial EXEC, final ACO not established.

## Remaining
- A2 (20%): existing 2b90396e2c1a5ff19deaf96f2b84cf687305dadd computed constant M0 proof not duplicated. Exact count and dynamic upper bound must be distinguished; conditional SSA, PSV0, actual mesh parity and ACO remain. No new patch.
- A3 (20%): cross-stage PSO signature/export proof, system values/side effects/connectivity, final paired render/ACO. Not #664. No patch.
- A5 (10%): #693 exact native ABI 209dcaa04452c0e0a7569bad2d8a72f448e071bf reviewed; address_view subtract/borrow/chunk and at bounds checks cannot be removed without exact address/extent/overflow/remap proof. No patch.

No physical AMD timing, title FPS, or new public PR. Lead/PR coordination via respective permanent ledgers.
