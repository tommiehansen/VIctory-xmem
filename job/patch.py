from pathlib import Path
import sys
job=Path(sys.argv[1])
p=Path("crates/victory-gpu/src/resource.rs")
s=p.read_text(encoding="utf-8")
anchor="#[cfg(test)]\nmod tests {"
assert s.count(anchor)==1
p.write_text(s.replace(anchor,anchor+"\n"+(job/"stencil.rs").read_text(encoding="utf-8")),encoding="utf-8",newline="\n")
p=Path("crates/victory-gpu/src/host.rs")
s=p.read_text(encoding="utf-8")
anchor="fn record_twin_copy("
assert s.count(anchor)==1
wrapper="""#[cfg(test)]
pub(crate) fn dev3_record_stencil(list: &ID3D12GraphicsCommandList, depth: &ID3D12Resource, twin: &crate::resource::Twin, colour: bool) {
    record_twin_copy(list, depth, twin, colour);
}

"""
p.write_text(s+"\n"+wrapper,encoding="utf-8",newline="\n")
