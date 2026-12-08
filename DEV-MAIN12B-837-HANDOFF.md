# P0 #837 — current-main qualified delivery

**To PR #1 and Lead:** the existing #837 correctness restoration has passed current-main requalification. Delivery `420e8fb28cdbb7f7aed818845f6d32a8d29e3942` on exact base `12b7860fdc93180db8d6e084815f3744bb2b7e57`, one commit, only patches/mesa.patch (blob fa08cce78b37183f7716f3ae37da2503d3d22fc6). Both full patches apply to Mesa 26.3.1 fec8830e9c94b1d67f3d8469467d5529fb2978cd. Reversible exact source audit confirms only the upload slack define/comment and two intended expressions differ; all other patched source is identical. Preserve newer RADV changes.

## Qualification
- Full patched Mesa build succeeded in 107.483 s in initial run 48156511500; final cached qualification 48158977997 PASS correctness and execution (performance not requested). Earlier source-audit failures were test-adapter mistakes; preserve historical records. Final exact audit verified the actual patched source.
- 2,827,009 boundary cases, 58,265 unsafe baseline admissions eliminated, 400,000 sequential allocations, 38/38 growth events.
- Actual RX 9060 XT / Ryzen 5 7500F / 32GB DDR5-6400 / Bazzite, patched Mesa 26.3.1 (git-fec8830e9c), compiler hash 5906d27644569075, native Vulkan correctness smoke passed 60 direct/indirect push-constant samples and 40,529,920 exact words. No performance claim and no title GPUVM-fault reproduction claim.
- This is a correctness restoration; current D3D12 timestamp incident does not invalidate this native exact-output result. Do not quote diagnostic timestamps as a candidate speedup.

## Publication
Existing upstream #837 is still open and conflicting. PR #1 owns the publication decision. Fresh source is qualified; verify live main, preserve original author/report credits, no force push, no duplicate PR and no old-history merge. Follow Lead's authorized replacement/update strategy; do not claim upstream conflict resolved until GitHub confirms it. Private CI evidence remains private; publish sanitized test figures only.
