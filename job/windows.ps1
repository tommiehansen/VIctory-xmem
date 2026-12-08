$ErrorActionPreference = 'Stop'
$script = @'
set -euo pipefail
out="$(cygpath -u "$CI_ARTIFACT_DIR")"
mkdir -p "$out"
git init -q "$RUNNER_TEMP/atomic-census"
cd "$RUNNER_TEMP/atomic-census"
git fetch --depth=1 --no-tags https://github.com/tommiehansen/VIctory-xmem.git b99d5b3fdeaec766fc77465d1da7b3062d3783d2
git checkout --detach FETCH_HEAD
test "$(git rev-parse HEAD)" = "b99d5b3fdeaec766fc77465d1da7b3062d3783d2"
git rev-parse HEAD > "$out/candidate.source.txt"
sha256sum crates/victory-shader/src/emit/{lower.rs,atomic_census.rs} > "$out/candidate.source.sha256"
rustc -Vv > "$out/toolchain.txt"
cargo test --locked --release -p victory-shader --lib --no-run --message-format=json > "$out/build.json"
exe="$(python -c 'import json,sys; xs=[x["executable"] for l in open(sys.argv[1]) if (x:=json.loads(l)).get("reason")=="compiler-artifact" and x.get("executable") and x.get("profile",{}).get("test") and x.get("target",{}).get("name")=="victory_shader"]; assert len(xs)==1,xs; print(xs[0])' "$out/build.json")"
cp "$exe" "$out/candidate.exe"
"$out/candidate.exe" --list | tr -d '\r' > "$out/test-list.txt"
export VICTORY_DEV2_ATOMIC_CENSUS=1 VICTORY_WARP=1 VICTORY_D3D12_WARP=1
name=emit::lower::atomic_census::decoded_atomic_screen_controls
grep -Fx "$name: test" "$out/test-list.txt"
"$out/candidate.exe" --exact "$name" --nocapture --test-threads=1 2>&1 | tee "$out/controls.log"
grep -F 'DEV2_ATOMIC_CONTROL_PASS cases=5 external_proof=0' "$out/controls.log"
grep -F '1 passed; 0 failed' "$out/controls.log"
name=emit::lower::atomic_census::decoded_atomic_counted_loop_controls
grep -Fx "$name: test" "$out/test-list.txt"
"$out/candidate.exe" --exact "$name" --nocapture --test-threads=1 2>&1 | tee "$out/loop-controls.log"
grep -F 'DEV2_ATOMIC_LOOP_CONTROL_PASS cases=4 external_proof=0' "$out/loop-controls.log"
grep -F '1 passed; 0 failed' "$out/loop-controls.log"
"$out/candidate.exe" --list --ignored | tr -d '\r' > "$out/ignored-list.txt"
python - "$out" <<'PY'
import re,sys
from pathlib import Path
out=Path(sys.argv[1])
ignored=set((out/'ignored-list.txt').read_text().splitlines())
names=[]
for line in (out/'test-list.txt').read_text().splitlines():
 if not line.startswith('emit::') or not line.endswith(': test') or line in ignored: continue
 name=line.removesuffix(': test')
 if name.startswith(('emit::lower::','emit::bitcode::','emit::intersect_tests::','emit::probe_tests::')): continue
 if re.search(r'atomic|counter|buffer|store|memory|uav|wave64|waterfall|loop|reduce',name,re.I):
  names.append(name)
assert len(names)>=10,names
(out/'selected-tests.txt').write_bytes(('\n'.join(names)+'\n').encode('utf-8'))
print('DEV2_ATOMIC_BROAD_SELECTED',len(names))
PY
git init -q "$RUNNER_TEMP/atomic-census-baseline"
cd "$RUNNER_TEMP/atomic-census-baseline"
git fetch --depth=1 --no-tags https://github.com/tommiehansen/VIctory-xmem.git 677d43a187a4db0f163c7d0ddcc7e463284b0bda
git checkout --detach FETCH_HEAD
test "$(git rev-parse HEAD)" = "677d43a187a4db0f163c7d0ddcc7e463284b0bda"
git rev-parse HEAD > "$out/baseline.source.txt"
cargo test --locked --release -p victory-shader --lib --no-run --message-format=json > "$out/baseline.build.json"
exe="$(python -c 'import json,sys; xs=[x["executable"] for l in open(sys.argv[1]) if (x:=json.loads(l)).get("reason")=="compiler-artifact" and x.get("executable") and x.get("profile",{}).get("test") and x.get("target",{}).get("name")=="victory_shader"]; assert len(xs)==1,xs; print(xs[0])' "$out/baseline.build.json")"
cp "$exe" "$out/baseline.exe"
"$out/baseline.exe" --list | tr -d '\r' > "$out/baseline.test-list.txt"
python - "$out" <<'PY'
import json,re,sys,subprocess
from pathlib import Path
out=Path(sys.argv[1])
names=(out/'selected-tests.txt').read_text().splitlines()
assert len(names)>=10 and len(set(names))==len(names)
baseline=set((out/'baseline.test-list.txt').read_text().splitlines())
assert all(n+': test' in baseline for n in names)
def failure_signature(stdout, name, passed):
 # Normalize only the Rust panic thread identifier, not assertion values.
 # Retain the complete panic payload, including unwrap errors and multiline text.
 if passed: return []
 lines=stdout.splitlines()
 starts=[i for i,line in enumerate(lines) if 'panicked at ' in line]
 assert starts,(name,stdout)
 signatures=[]
 for i in starts:
  line=re.sub(r"^(thread '[^']+' )\(\d+\)( panicked at )",r"\1(PID)\2",lines[i].strip())
  block=[line]
  for detail in lines[i+1:]:
   if detail.startswith(('note: run with','test result:','failures:','stack backtrace:')) or detail.strip() in ('FAILED','ok'):
    break
   block.append(detail.rstrip())
  signatures.append('\n'.join(block).strip())
 return signatures
# Self-check the comparison before executing the corpus.
a="thread 'example' (123) panicked at file.rs:1:2:\nassertion failed\nleft: 1\nright: 2\nFAILED"
b=a.replace('(123)','(456)')
assert failure_signature(a,'example',False)==failure_signature(b,'example',False)
assert failure_signature(a,'example',False)!=failure_signature(b.replace('right: 2','right: 3'),'example',False)
rows=[]; failures={}; mismatches=[]
for name in names:
 results={}
 for arm in ('baseline','candidate'):
  log=out/'corpus'/arm/(name.replace('::','_')+'.log')
  log.parent.mkdir(parents=True,exist_ok=True)
  p=subprocess.run([str((out/(arm+'.exe')).resolve()),'--exact',name,'--nocapture','--test-threads=1'],stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True,errors='replace',timeout=90)
  log.write_text(p.stdout)
  counts=re.findall(r'test result: (?:ok|FAILED)\. (\d+) passed; (\d+) failed;',p.stdout)
  assert len(counts)==1 and sum(map(int,counts[0]))==1,(arm,name,p.returncode)
  passed=counts[0]==('1','0')
  assert (p.returncode==0)==passed,(arm,name,p.returncode)
  errors=failure_signature(p.stdout,name,passed)
  results[arm]=(passed,errors)
  if arm=='candidate':
   for line in p.stdout.splitlines():
    if 'DEV2_ATOMIC_CENSUS ' not in line: continue
    row={k:int(v) for k,v in re.findall(r'([a-z_]+)=(\d+)',line)}
    assert 'adds' in row and 'loop_leads' in row and row['external_proof']==0
    rows.append(row)
 if not results['baseline'][0]: failures[name]=results['baseline'][1]
 if results['baseline']!=results['candidate']: mismatches.append(name)
 print('DEV2_ATOMIC_PAIRED_TEST',name,results['baseline'][0],results['candidate'][0])
assert rows
summary={'tests':len(names),'baseline_failures':failures,'mismatches':mismatches,'lowerings':len(rows),'atomic_lowerings':sum(r['adds']>0 for r in rows),'adds':sum(r['adds'] for r in rows),'nonreturning':sum(r['nonreturning'] for r in rows),'local_leads':sum(r['local_leads'] for r in rows),'loop_leads':sum(r['loop_leads'] for r in rows),'external_proof':0}
(out/'census.json').write_text(json.dumps(summary,indent=2))
print('DEV2_ATOMIC_BROAD_RESULT',json.dumps(summary))
print('DEV2_ATOMIC_DIAGNOSTIC_ONLY baseline_failures='+str(len(failures)))
assert not mismatches,mismatches
PY
'@
& 'C:/Program Files/Git/bin/bash.exe' -lc $script
if ($LASTEXITCODE -ne 0) { throw "Paired atomic census failed: $LASTEXITCODE" }
