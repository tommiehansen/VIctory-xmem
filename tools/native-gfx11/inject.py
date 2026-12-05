#!/usr/bin/env python3
"""Inject only the fixed synthetic path into the pinned Mesa source."""
import argparse
from pathlib import Path

def replace_once(path, anchor, replacement):
    text = path.read_text()
    if text.count(anchor) != 1:
        raise ValueError(f"{path}: expected one anchor")
    path.write_text(text.replace(anchor, replacement))

def array(name, path):
    data = path.read_bytes()
    if not data or len(data) % 4:
        raise ValueError(f"invalid binary: {path}")
    return "static const uint8_t " + name + "[] = {\n" + "\n".join(
        "   " + ", ".join(f"0x{x:02x}" for x in data[i:i+16]) + ","
        for i in range(0, len(data), 16)) + "\n};\n"

def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("mesa", type=Path)
    parser.add_argument("code", type=Path)
    parser.add_argument("spirv", type=Path)
    args = parser.parse_args()
    root = args.mesa / "src/amd/vulkan"
    here = Path(__file__).resolve().parent
    (root / "victory_native_gfx11.inc").write_text(
        array("victory_test_code", args.code) + array("victory_test_spirv", args.spirv))
    anchor = "struct radv_shader_binary *\nradv_shader_nir_to_asm("
    replace_once(root / "radv_shader.c", anchor, (here / "radv_native.c.inc").read_text() + anchor)
    anchor = "void radv_shader_dump_asm("
    replace_once(root / "radv_shader.h", anchor,
        "struct radv_shader_binary *radv_victory_gfx11_test(const struct radv_compiler_info *, struct radv_shader_stage *);\n\n" + anchor)
    anchor = "   dbg->dump_shader = radv_can_dump_shader(compiler_info, cs_stage->nir);"
    replace_once(root / "radv_pipeline_compute.c", anchor,
        "   struct radv_shader_binary *native = radv_victory_gfx11_test(compiler_info, cs_stage);\n"
        "   if (native) {\n      dbg->stages = 1 << MESA_SHADER_COMPUTE;\n      return native;\n   }\n\n" + anchor)

if __name__ == "__main__":
    main()
