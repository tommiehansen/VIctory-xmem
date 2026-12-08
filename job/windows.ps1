$ErrorActionPreference = 'Stop'
$script = @'
set -euo pipefail
out="$(cygpath -u "$CI_ARTIFACT_DIR")"
mkdir -p "$out"
git init -q "$RUNNER_TEMP/algorithm-disjoint"
cd "$RUNNER_TEMP/algorithm-disjoint"
git fetch --depth=1 --no-tags https://github.com/tommiehansen/VIctory-xmem.git ffc227f9b9359b772b79cbbe6bf12e5bd38d87dc
git checkout --detach FETCH_HEAD
test "$(git rev-parse HEAD)" = "ffc227f9b9359b772b79cbbe6bf12e5bd38d87dc"
git rev-parse HEAD > "$out/candidate.source.txt"
sha256sum crates/victory-shader/src/emit/{lower.rs,counted.rs} > "$out/candidate.source.sha256"
rustc -Vv > "$out/toolchain.txt"
cargo test --locked --release -p victory-shader --lib --no-run --message-format=json > "$out/build.json"
exe="$(python -c 'import json,sys; xs=[x["executable"] for l in open(sys.argv[1]) if (x:=json.loads(l)).get("reason")=="compiler-artifact" and x.get("executable") and x.get("profile",{}).get("test") and x.get("target",{}).get("name")=="victory_shader"]; assert len(xs)==1,xs; print(xs[0])' "$out/build.json")"
"$exe" --list | tr -d '\r' > "$out/test-list.txt"
"$exe" --list --ignored | tr -d '\r' > "$out/ignored-list.txt"
export DEV2_ALGORITHM_CENSUS=1 VICTORY_DEV2_LDS_CENSUS=1 VICTORY_D3D12_WARP=1 VICTORY_WARP=1
python - "$out" "$exe" <<'PY'
import re,sys,json,subprocess
from pathlib import Path
out=Path(sys.argv[1])
exe=sys.argv[2]
ignored=set((out/'ignored-list.txt').read_text().splitlines())
names=[s.removesuffix(': test') for s in (out/'test-list.txt').read_text().splitlines()
       if s.startswith(('emit::size_tests::','emit::cube_lod_tests::')) and s.endswith(': test') and s not in ignored]
assert len(names)>=10 and len(set(names))==len(names),names
print('DEV2_DISJOINT_SELECTED',len(names))
rows=[]; lds=[]; failures=[]
for name in names:
 p=subprocess.run([exe,'--exact',name,'--nocapture','--test-threads=1'],stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True,errors='replace',timeout=30)
 (out/(name.replace('::','_')+'.log')).write_text(p.stdout)
 counts=re.findall(r'test result: (?:ok|FAILED)\. (\d+) passed; (\d+) failed;',p.stdout)
 assert len(counts)==1 and sum(map(int,counts[0]))==1,(name,p.returncode)
 passed=counts[0]==('1','0')
 assert (p.returncode==0)==passed,(name,p.returncode)
 if not passed: failures.append(name)
 for line in p.stdout.splitlines():
  if 'B13_ALG_CENSUS ' in line: rows.append({k:int(v) for k,v in re.findall(r'([a-z_]+)=(\d+)',line)})
  if 'DEV2_LDS_CENSUS ' in line: lds.append({k:int(v) for k,v in re.findall(r'([a-z_]+)=(\d+)',line)})
 print('DEV2_DISJOINT_CASE',name,passed)
assert rows
summary={'tests':len(names),'failures':failures,'lowerings':len(rows),'loop_headers':sum(r['headers'] for r in rows),'literal':sum(r['literal'] for r in rows),'walk_leads':sum(r['walk_leads'] for r in rows),'window_leads':sum(r['window_leads'] for r in rows),'key_leads':sum(r['key_chain_leads'] for r in rows),'lds_lowerings':len(lds),'lds_dword_read_write_barrier_leads':sum(r['reads']>0 and r['writes']>0 and r['barriers']>0 and r['other']==0 for r in lds)}
(out/'disjoint-summary.json').write_text(json.dumps(summary,indent=2))
print('DEV2_DISJOINT_RESULT',json.dumps(summary))
assert not failures,failures
PY
'@
& 'C:/Program Files/Git/bin/bash.exe' -lc $script
if ($LASTEXITCODE -ne 0) { throw "Disjoint shader analysis failed: $LASTEXITCODE" }
