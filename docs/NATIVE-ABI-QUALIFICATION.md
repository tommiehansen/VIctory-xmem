# Native Resource ABI — physical RADV qualification

This is an experimental qualification route, not a PortWatch submission. Use a legal copy of the supported game build on a physical AMD GPU. Do not disable UM checks, memory guards, or resource validation.

1. Check out this exact commit in a separate clean checkout, configure the game path and run the project's normal `./setup.sh`. Keep patched RADV and vkd3d-proton from that checkout.
2. Run `bash tools/qualify-native-abi.sh 1920x1080 diag 5` (RX 9060 XT) or use 2560x1440 (RX 9070 XT). This records baseline, native uncached and native cached admission and dispatch markers separately.
3. Run `bash tools/qualify-native-abi.sh 1920x1080 release 5` (or 2560x1440). Six ordered arms (each with its own empty Victory/Mesa/vkd3d cache and identical cold then warm route; compare cold and warm separately) use the existing downtown route, RT enabled, requested 1:1 render scale, no host FSR or frame generation. Repeat in reverse blocks only if hardware/caches/settings are held fixed. Check that the actual scene renders at the requested internal resolution: output screenshot dimensions alone do not prove this.
4. Return the provenance, stats, screenshots and relevant log excerpts from local/native-qualification. Review and redact personal paths before sharing. Do not upload game assets. Report driver, GPU, VRAM/GTT, clocks, rendering defects and crashes, and whether the same scene/save was used. No data are automatically uploaded.

The launcher still applies its normal memory safety limits. The diagnostic script rejects missing UM initialization, failed resolution patches, missing native recording activation and incomplete routes. Recording activation alone does not establish exact guest readback or physical GPU execution. Collect GPU timings and independently validate equivalent outputs; do not compare diagnostic elapsed times with release runs. Existing `native_fixed_compute_exact`, `native_cbv_compute_exact` and AMD compiler CI are component evidence only.

Native resource admission now matches the baseline CPU-only table-copy decision for tables inside the address window; mutable direct tables remain excluded. Unsupported view kinds, missing mirror coverage, stale records and allocation failure still fall back. The PRC #351/#352/#467 integrated result must be qualified as nested arms, not added to these savings.
