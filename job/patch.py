from pathlib import Path
import sys
job=Path(sys.argv[1])
p=Path("crates/victory-gpu/src/resource.rs")
s=p.read_text(encoding="utf-8")
anchor="#[cfg(test)]\nmod tests {"
assert s.count(anchor)==1
p.write_text(s.replace(anchor,anchor+"\n"+(job/"twin.rs").read_text(encoding="utf-8")),encoding="utf-8",newline="\n")
p=Path("crates/victory-gpu/src/host.rs")
s=p.read_text(encoding="utf-8")
entries="&twins.entries" if "twins: Mutex<TwinUses>" in s else "&*twins"
wrapper="""#[cfg(test)]
impl HostList {
    pub(crate) fn dev3_twin_snapshot(&self) -> (usize,usize,usize) {
        let twins=self.twins.lock().unwrap_or_else(|e| e.into_inner());
        let entries=ENTRIES;
        (entries.len(),entries.values().filter(|u|u.writing).count(),entries.values().filter(|u|u.behind[0]==Some(true)).count())
    }
}
""".replace("ENTRIES",entries)
p.write_text(s+"\n"+wrapper,encoding="utf-8",newline="\n")
