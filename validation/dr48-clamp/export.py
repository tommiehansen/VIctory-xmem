#!/usr/bin/env python3
"""Translate binding annotations and explicit unsigned atomic literals for Vulkan."""
from pathlib import Path
import hashlib

source_file = Path(__file__).resolve().parents[2] / "crates/victory-gpu/src/indirect/batch.rs"
text = source_file.read_text()
source = text.split('pub(crate) const SOURCE: &str = r#"', 1)[1].split('"#;', 1)[0]
assert source.count("[RootSignature(RS)]") == 1
source = source.replace("[RootSignature(RS)]", "")
for binding, name in enumerate(("src0", "src1", "src2", "src3", "jobs", "dst_args", "budget")):
    kind = "ByteAddressBuffer" if binding < 5 else "RWByteAddressBuffer"
    register = f"t{binding}" if binding < 5 else f"u{binding-5}"
    old = f"{kind} {name} : register({register});"
    assert source.count(old) == 1, old
    source = source.replace(old, f"[[vk::binding({binding}, 0)]] {old}")
# HLSL accepts implicit signed-to-unsigned conversion here; glslang
# emitted a signed OpAtomicOr operand for a uint result. Preserve the
# numerical values and operations, explicitly type the literal operands.
for old, new, count in (
    ("budget.InterlockedOr(0, 0, before)", "budget.InterlockedOr(0u, 0u, before)", 3),
    ("budget.InterlockedAdd(12, 1, told)", "budget.InterlockedAdd(12u, 1u, told)", 2),
):
    assert source.count(old) == count, old
    source = source.replace(old, new)
common = "#define WIDEST 1048576u\n#define REST 1\n#define PREFIX 1\n#define ONE_DIM 1\n"
variants = {
    "original": "",
    "singleton": "#define SINGLE_SOURCE 1\n#define COMPACT_SOURCE_ROOT 1\n#define SINGLETON_GROUP 1\n",
    "aggregate": "#define AGGREGATE_REFUSALS 1\n",
}
for name, defines in variants.items():
    code = common + defines + source
    Path(f"{name}.hlsl").write_text(code)
    print(f"DR48_CLAMP_SOURCE arm={name} sha256={hashlib.sha256(code.encode()).hexdigest()}")
