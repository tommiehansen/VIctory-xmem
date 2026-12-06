"""Reflect the exact buffer descriptor ABI from validated SPIR-V disassembly."""
import re
import sys
from pathlib import Path

def reflect(source):
    types, variables, constants, decorations = {}, {}, {}, {}
    for line in source.splitlines():
        if m := re.match(r"\s*(%\S+)\s+=\s+(Op\w+)\s*(.*)", line):
            name, op, args = m.groups()
            args = args.split()
            if op == "OpVariable":
                variables[name] = args
            elif op == "OpConstant":
                constants[name] = args
            elif op.startswith("OpType"):
                types[name] = (op, args)
        if m := re.match(r"\s*OpDecorate\s+(%\S+)\s+(\w+)(?:\s+(\d+))?", line):
            name, decoration, value = m.groups()
            decorations.setdefault(name, {})[decoration] = int(value) if value is not None else True
    assert "OpEntryPoint Fragment" in source
    bindings = []
    for name, deco in decorations.items():
        if not ({"DescriptorSet", "Binding"} & deco.keys()):
            continue
        assert {"DescriptorSet", "Binding"} <= deco.keys() and name in variables, (name, deco)
        pointer, storage, *_ = variables[name]
        op, args = types[pointer]
        assert op == "OpTypePointer" and args[0] == storage
        base = args[1]
        count = 1
        while types[base][0] in ("OpTypeArray", "OpTypeRuntimeArray"):
            op, args = types[base]
            if op == "OpTypeRuntimeArray":
                count *= 16 # same bounded compile-only runtime heap capacity as original harness
            else:
                count *= int(constants[args[1]][1], 0)
            base = args[0]
        assert types[base][0] == "OpTypeStruct", (name, types[base])
        if storage == "StorageBuffer" or (storage == "Uniform" and "BufferBlock" in decorations.get(base, {})):
            kind = 0
        elif storage == "Uniform" and "Block" in decorations.get(base, {}):
            kind = 1
        else:
            raise ValueError(f"unsupported descriptor storage {storage} for {name}")
        assert 0 < count <= 256
        bindings.append((deco["DescriptorSet"], deco["Binding"], kind, count))
    # Duplicate binding declarations can alias in DXIL lowering, but must have
    # identical Vulkan type and count. Disallow ambiguous layouts.
    unique = {}
    for s, b, kind, count in bindings:
        assert (s,b) not in unique or unique[s,b] == (kind,count), ((s,b),unique.get((s,b)),(kind,count))
        unique[s,b] = (kind,count)
    assert unique, "no reflected descriptor ABI"
    return ",".join(f"{s}:{b}:{kind}:{count}" for (s,b),(kind,count) in sorted(unique.items()))

if __name__ == "__main__":
    print(reflect(Path(sys.argv[1]).read_text()))
