$ErrorActionPreference = 'Stop'
$script = @'
set -euo pipefail
out="$(cygpath -u "$CI_ARTIFACT_DIR")"
mkdir -p "$out"
git init -q "$RUNNER_TEMP/dev2-texture-census"
cd "$RUNNER_TEMP/dev2-texture-census"
git fetch --depth=1 --no-tags https://github.com/tommiehansen/VIctory-xmem.git 84462af339426262b54c1b1af0c8e522951393fc
git -c core.autocrlf=false checkout --detach FETCH_HEAD
test "$(git rev-parse HEAD)" = "84462af339426262b54c1b1af0c8e522951393fc"
test "$(git hash-object crates/victory-shader/src/emit/lower.rs)" = "7e9d2f30c561fa46da933f3feff6b05ce2299ddb"
test "$(git hash-object validation/dev2-texture-census.patch)" = "b7366dd027bf9c12f8f580c3cac60914ce5cc5cb"
test "$(git hash-object crates/victory-shader/src/emit/dev2_texture_census.rs)" = "53b6df1d1aedf110cbc4c6d11a53545e59f85249"
git apply --check --unidiff-zero validation/dev2-texture-census.patch
git apply --unidiff-zero validation/dev2-texture-census.patch
git diff --check
git rev-parse HEAD > "$out/candidate.source.txt"
sha256sum crates/victory-shader/src/emit/{lower.rs,dev2_texture_census.rs} > "$out/candidate.source.sha256"
rustc -Vv > "$out/toolchain.txt"
cargo test --locked --release -p victory-shader --lib --no-run --message-format=json-render-diagnostics > "$out/build.json"
exe="$(python -c 'import json,sys; xs=[x["executable"] for l in open(sys.argv[1]) if (x:=json.loads(l)).get("reason")=="compiler-artifact" and x.get("executable") and x.get("profile",{}).get("test") and x.get("target",{}).get("name")=="victory_shader"]; assert len(xs)==1,xs; print(xs[0])' "$out/build.json")"
"$exe" --list | tr -d '\r' > "$out/test-list.txt"
control=emit::lower::dev2_texture_census::dev2_texture_shape_screen_controls
grep -Fx "$control: test" "$out/test-list.txt"
"$exe" --exact "$control" --nocapture --test-threads=1 | tee "$out/control.log"
grep -F 'DEV2_TEXTURE_CENSUS_CONTROLS exact=10' "$out/control.log"
grep -F '1 passed; 0 failed' "$out/control.log"
export DEV2_TEXTURE_CENSUS=1 VICTORY_WARP=1 VICTORY_D3D12_WARP=1
modules=(emit::lower::tests:: emit::tests:: emit::raw_load_tests:: emit::size_tests:: emit::wave64_tests:: emit::atomic_tests:: emit::waterfall_tests::)
: > "$out/census.summary.txt"
for module in "${modules[@]}"; do
  short="${module//::/_}"
  if ! grep -F "$module" "$out/test-list.txt" >/dev/null; then
    printf '%s missing\n' "$module" >> "$out/census.summary.txt"
    continue
  fi
  set +e
  "$exe" "$module" --nocapture --test-threads=1 > "$out/corpus_$short.log" 2>&1
  rc=$?
  set -e
  printf '%s exit=%s\n' "$module" "$rc" >> "$out/census.summary.txt"
  grep -E 'DEV2_TEXTURE_CENSUS |test result:' "$out/corpus_$short.log" || true
done
python - "$out" <<'PY'
import pathlib,sys,re,json,collections
p=pathlib.Path(sys.argv[1])
programs={}
for f in sorted(p.glob('corpus_*.log')):
    for line in f.read_text(errors='replace').splitlines():
        m=re.search(r'DEV2_TEXTURE_CENSUS (.*)',line)
        if not m: continue
        row=dict(x.split('=',1) for x in m[1].split() if '=' in x)
        programs[row['id']]=row
assert programs,'no actual compute lowerings'
shapes=collections.Counter(tuple(int(r[k]) for k in ('x','y','z')) for r in programs.values())
flat=[r for r in programs.values() if int(r['flat'])>0]
leads=[r for r in programs.values() if r['lead']=='true']
summary=dict(unique_compute_programs=len(programs),shapes={str(k):v for k,v in shapes.items()},flat_id_shapes=len(flat),candidate_leads=leads,modules=(p/'census.summary.txt').read_text())
(p/'texture-census.json').write_text(json.dumps(summary,indent=2))
print('DEV2_TEXTURE_CENSUS_COMPLETE',json.dumps(summary))
PY
'@
& 'C:/Program Files/Git/bin/bash.exe' -lc $script
if ($LASTEXITCODE -ne 0) { throw "Texture locality census failed: $LASTEXITCODE" }
