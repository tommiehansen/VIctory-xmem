$ErrorActionPreference = 'Stop'
$script = @'
set -euo pipefail
out="$(cygpath -u "$CI_ARTIFACT_DIR")"
mkdir -p "$out"
git init -q "$RUNNER_TEMP/atomic-census"
cd "$RUNNER_TEMP/atomic-census"
git fetch --depth=1 --no-tags https://github.com/tommiehansen/VIctory-xmem.git de88c685ce260529a1bab62437ec63cd0be8a7b5
git checkout --detach FETCH_HEAD
test "$(git rev-parse HEAD)" = "de88c685ce260529a1bab62437ec63cd0be8a7b5"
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
"$out/candidate.exe" 'emit::lower::tests::' --nocapture --test-threads=1 2>&1 | tee "$out/lower-corpus.log"
grep -E 'test result: ok\. [1-9][0-9]* passed; 0 failed;' "$out/lower-corpus.log"
grep -F 'DEV2_ATOMIC_CENSUS ' "$out/lower-corpus.log"
python - "$out" <<'PY'
import json,re,sys
from pathlib import Path
out=Path(sys.argv[1])
rows=[]
for line in (out/'lower-corpus.log').read_text().splitlines():
 if 'DEV2_ATOMIC_CENSUS ' not in line: continue
 row={k:int(v) for k,v in re.findall(r'([a-z_]+)=(\d+)',line)}
 assert 'adds' in row and 'local_leads' in row and row['external_proof']==0
 rows.append(row)
assert rows
summary={'lowerings':len(rows),'atomic_lowerings':sum(r['adds']>0 for r in rows),'adds':sum(r['adds'] for r in rows),'nonreturning':sum(r['nonreturning'] for r in rows),'local_leads':sum(r['local_leads'] for r in rows),'external_proof':0}
(out/'census.json').write_text(json.dumps(summary,indent=2))
print('DEV2_ATOMIC_SCREEN_RESULT',json.dumps(summary))
PY
'@
& 'C:/Program Files/Git/bin/bash.exe' -lc $script
if ($LASTEXITCODE -ne 0) { throw "Decoded atomic census failed: $LASTEXITCODE" }
