# Next-generation benchmark helpers

Optional additions to the benchmark suite. Install the native platform's Rust, CMake, C++ compiler, Vulkan SDK/ICD, glslangValidator, spirv-val and b3sum (or Python blake3). From the repository root, build a source-bound tool cache outside the checkout:

```sh
python3 tools/benchmark-suite/portable-gpu/nextgen/setup_tools.py --repo . --cache /absolute/path/bench-tools --fetch --jobs 4
python3 tools/benchmark-suite/portable-gpu/nextgen/ci_nextgen.py --repo . --tools /absolute/path/bench-tools/tools.json --mode hardware --out /absolute/path/nextgen-validation
python3 tools/benchmark-suite/portable-gpu/nextgen/run_pr.py --repo . --pr 467 --tools /absolute/path/bench-tools/tools.json --trust-pr --out /absolute/path/pr467 --budget 600
```

Use a new output directory per run. `ci_nextgen.py` exits 5 for unsupported required controls and nonzero for execution/verification errors. Linux software controls do not establish native GPU timing. A complete control result covers only the named synthetic fixture. The separate `calibrate.py` requires a physical GPU and a fresh independent timing confirmation. `amd_isa.py`, `export_compile.py` and `mesh_compile.py` provide compiler-only evidence, never measured FPS. All raw reports and build caches remain outside the repository. See script `--help` for arguments.

The compute extension supports scoped subgroup operations and bounded, fully populated buffer descriptor arrays. Production guest-page ABI/oracles, real Vulkan mesh and ray-query execution, #429/#452 GPU integration, and automatic tool-cache use from the ordinary CLI remain unimplemented. Advanced fixtures, capability reports and static exports are not proof of those paths executing. Existing CPU/D3D12 paths and the separate production Vulkan validation are retained.
