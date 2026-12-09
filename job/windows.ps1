$ErrorActionPreference = 'Stop'
$script = @'
set -euo pipefail
out="$(cygpath -u "$CI_ARTIFACT_DIR")"
mkdir -p "$out"
git init -q "$RUNNER_TEMP/relative-vgpr-census"
cd "$RUNNER_TEMP/relative-vgpr-census"
git fetch --depth=2 --no-tags https://github.com/tommiehansen/VIctory-xmem.git a3b0d34df9a82d19ecaed172f74472c8ff4f3aa7
git checkout --detach FETCH_HEAD
test "$(git rev-parse HEAD)" = "a3b0d34df9a82d19ecaed172f74472c8ff4f3aa7"
git rev-parse HEAD > "$out/candidate.source.txt"
sha256sum crates/victory-shader/src/ir.rs > "$out/candidate.source.sha256"
rustc -Vv > "$out/toolchain.txt"
cargo test --locked --release -p victory-shader --lib --no-run --message-format=json-render-diagnostics > "$out/build.json"
exe="$(python -c 'import json,sys; xs=[x["executable"] for l in open(sys.argv[1]) if (x:=json.loads(l)).get("reason")=="compiler-artifact" and x.get("executable") and x.get("profile",{}).get("test") and x.get("target",{}).get("name")=="victory_shader"]; assert len(xs)==1,xs; print(xs[0])' "$out/build.json")"
cp "$exe" "$out/candidate.exe"
"$exe" --list | tr -d '\r' > "$out/test-list.txt"
export DEV2_RELATIVE_CENSUS=1 VICTORY_WARP=1 VICTORY_D3D12_WARP=1
modules=(ir::tests:: structure::tests:: resource::tests:: native::tests:: io::tests:: emit::lower::tests:: emit::size_tests::)
: > "$out/census.summary.txt"
for module in "${modules[@]}"; do
  short="${module//::/_}"
  grep -F "$module" "$out/test-list.txt" >/dev/null
  set +e
  "$out/candidate.exe" "$module" --nocapture --test-threads=1 > "$out/$short.log" 2>&1
  rc=$?
  set -e
  printf '%s exit=%s\n' "$module" "$rc" >> "$out/census.summary.txt"
  grep -E 'DEV2_RELATIVE_(SITE|PROGRAM)|test result:' "$out/$short.log" || true
done
python - "$out" <<'PY'
import pathlib,sys,re
p=pathlib.Path(sys.argv[1])
programs={}
sites={}
for f in sorted(p.glob('*__.log')):
    for line in f.read_text(errors='replace').splitlines():
        m=re.search(r'DEV2_RELATIVE_(PROGRAM|SITE) (.*)',line)
        if not m: continue
        row=dict(x.split('=',1) for x in m[2].split() if '=' in x)
        if m[1]=='PROGRAM':
            programs[row['id']]=row
        else:
            sites[(row['id'],row['block'],row['offset'],row['op'])]=row
assert programs,'no decoded programs'
assert any(s['op']=='v_movrels_b32' for s in sites.values()),'read control missing'
assert any(s['op']=='v_movreld_b32' for s in sites.values()),'write control missing'
for row in sites.values(): print('DEV2_RELATIVE_UNIQUE_SITE',row)
print('DEV2_RELATIVE_CENSUS_COMPLETE',len(programs),'unique programs',len(sites),'unique sites')
with (p/'census.summary.txt').open('a') as f:
    f.write(f'programs={len(programs)} sites={len(sites)}\n')
PY
'@
& 'C:/Program Files/Git/bin/bash.exe' -lc $script
if ($LASTEXITCODE -ne 0) { throw "Closed LDS exact execution failed: $LASTEXITCODE" }
