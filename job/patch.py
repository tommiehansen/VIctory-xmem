from pathlib import Path
import sys
job=Path(sys.argv[1])
kind=sys.argv[2]
anchor="#[cfg(test)]\nmod tests {"
def insert(path, text):
	p=Path(path)
	s=p.read_text(encoding="utf-8")
	assert s.count(anchor)==1, (path,s.count(anchor))
	p.write_text(s.replace(anchor,anchor+"\n"+text),encoding="utf-8",newline="\n")
if kind=="remap":
	p=Path("crates/victory-gpu/src/um.rs")
	s=p.read_text(encoding="utf-8")
	assert s.count(anchor)==1
	p.write_text(s.replace(anchor,(job/"readback.rs").read_text(encoding="utf-8")+"\n"+anchor),encoding="utf-8",newline="\n")
	insert("crates/victory-hle/src/modules/xmem.rs",(job/"remap.rs").read_text(encoding="utf-8"))
elif kind=="guard":
	insert("crates/victory-gpu/src/watch.rs",(job/"guard.rs").read_text(encoding="utf-8"))
else:
	raise ValueError(kind)
