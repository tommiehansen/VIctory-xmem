"""Pinned, identical v1 workload for PR 303 ranking and shadow overhead.
The original production ranking is compiled verbatim, not reimplemented.
"""
import argparse
import hashlib
import pathlib
import re
import subprocess
import tempfile

def git(repo, *args):
	return subprocess.check_output(["git", "-C", str(repo), *args], text=True)

def main():
	p = argparse.ArgumentParser()
	p.add_argument("--repo", type=pathlib.Path, required=True)
	p.add_argument("--base", required=True)
	p.add_argument("--head", required=True)
	p.add_argument("--out", type=pathlib.Path, required=True)
	a = p.parse_args()
	assert all(re.fullmatch(r"[a-f0-9]{40}", x) for x in (a.base, a.head))
	a.out.mkdir(parents=True, exist_ok=True)
	src = git(a.repo, "show", a.base+":crates/victory-gpu/src/um/residency.rs")
	start = src.index("struct Move {")
	end = src.index("\nfn govern()", start)
	old = src[start:end].replace("struct Move {", "#[derive(Clone,Copy)]\nstruct Move {", 1)
	run = re.search(r"(?m)^const RUN: usize = ([^;]+);", src)
	assert run, "missing original run limit"
	new = git(a.repo, "show", a.head+":crates/victory-gpu/src/um/residency_ranking.rs")
	harness = pathlib.Path(__file__).with_name("residency_303.rs").read_text()
	# Retain exact source snippets and their hashes for review.
	for name, data in [("base.rs", "const RUN: usize = "+run[1]+";\n"+old), ("candidate.rs", new), ("workload.rs", harness)]:
		(a.out/name).write_text(data, encoding="utf-8")
		print(name, hashlib.sha256(data.encode()).hexdigest())
	print("RESIDENCY_303_IDENTITY version=1 base="+a.base+" head="+a.head, flush=True)
	with tempfile.TemporaryDirectory() as td:
		exe = pathlib.Path(td)/"residency-303"
		subprocess.run(["rustc", "--edition=2024", "-O", str((a.out/"workload.rs").resolve()), "-o", str(exe)], check=True)
		subprocess.run([str(exe)], check=True)

if __name__ == "__main__":
	main()
