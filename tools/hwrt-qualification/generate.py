from pathlib import Path
src=Path("crates/victory-gpu/src/hwrt/lean_real.rs").read_text()
anchor="                    set.retain(|v| v.wrapping_sub(lo) >= width);"
assert src.count(anchor)==1
variants={
    "control":src,
    "extract":src.replace(anchor,"                    set.extract_if(|v| v.wrapping_sub(lo) < width).for_each(drop);"),
    "outline":src.replace(anchor,"                    dense_retain(set,lo,width);").replace("enum Layout {", "#[inline(never)]\nfn dense_retain(set: &mut Flat, lo:u64, width:u64) {\n    set.retain(|v| v.wrapping_sub(lo) >= width);\n}\n\nenum Layout {"),
    "retain_likely":src.replace(anchor,"                    set.retain(|v| {\n                        if v.wrapping_sub(lo) < width { false } else { true }\n                    });"),
    "retain_inverted":src.replace(anchor,"                    set.retain(|v| v.wrapping_sub(lo) > width - 1);"),
}
for name, text in variants.items():
    p=Path("tools/hwrt-qualification/"+name)
    p.mkdir(exist_ok=True)
    (p/"lean_real.rs").write_text(text)
    harness=Path("tools/hwrt-qualification/dispersed.rs").read_text()
    (p/"harness.rs").write_text(harness.replace("../../crates/victory-gpu/src/hwrt/lean_real.rs","lean_real.rs"))
