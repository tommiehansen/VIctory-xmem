$ErrorActionPreference = 'Stop'
$script = @'
set -euo pipefail
out="$(cygpath -u "$CI_ARTIFACT_DIR")"
mkdir -p "$out"
git init -q "$RUNNER_TEMP/current-sample-coverage"
cd "$RUNNER_TEMP/current-sample-coverage"
git fetch --depth=1 --no-tags https://github.com/tommiehansen/VIctory-xmem.git b9042e3e224907a9e313b50becdd6aeadba7dba9
git checkout --detach FETCH_HEAD
test "$(git rev-parse HEAD)" = "b9042e3e224907a9e313b50becdd6aeadba7dba9"
git rev-parse HEAD > "$out/candidate.source.txt"
sha256sum crates/victory-gpu/src/{draw.rs,pipeline.rs,pipeline/host.rs,pipeline/make.rs} crates/victory-shader/src/emit/{host.rs,lower.rs,mod.rs,shader.rs} > "$out/candidate.source.sha256"
rustc -Vv > "$out/toolchain.txt"
export VICTORY_D3D12_WARP=1 VICTORY_WARP=1
unset DEV2_858_NATIVE
mkdir -p "$out/dxil-fixtures"
export DEV2_858_FIXTURE_DIR="$(cygpath -w "$out/dxil-fixtures")"
for crate in victory-gpu victory-shader; do
  cargo test --locked --release -p "$crate" --lib --no-run --message-format=json-render-diagnostics > "$out/$crate.build.json"
  exe="$(python -c 'import json,sys; xs=[x["executable"] for l in open(sys.argv[1]) if (x:=json.loads(l)).get("reason")=="compiler-artifact" and x.get("executable") and x.get("profile",{}).get("test") and x.get("target",{}).get("name")==sys.argv[2]]; assert len(xs)==1,xs; print(xs[0])' "$out/$crate.build.json" "${crate//-/_}")"
  cp "$exe" "$out/$crate.exe"
  "$out/$crate.exe" --list | tr -d '\r' > "$out/$crate.test-list.txt"
done
for name in b9_nonuniform_sample_mask_selector_exact b9_uniform_sample_mask_rendered_candidate b9_indirect_sample_mask_exact; do
  full="pipeline::host::tests::$name"
  grep -Fx "$full: test" "$out/victory-gpu.test-list.txt"
  "$out/victory-gpu.exe" --exact "$full" --ignored --nocapture --test-threads=1 2>&1 | tee "$out/$name.log"
  grep -F '1 passed; 0 failed' "$out/$name.log"
done
test "$(grep -c 'B9_DIRECT_REPLAY_EXACT samples=' "$out/b9_nonuniform_sample_mask_selector_exact.log")" -eq 392
test "$(grep -c 'B9_UNIFORM_EXACT samples=' "$out/b9_uniform_sample_mask_rendered_candidate.log")" -eq 60
test "$(grep -c 'B9_INDIRECT_REPLAY_EXACT samples=' "$out/b9_indirect_sample_mask_exact.log")" -eq 392
test "$(grep -c 'B9_UNSUPPORTED_COVERAGE_REFUSED samples=' "$out/b9_indirect_sample_mask_exact.log")" -eq 3
test "$(grep -h -c 'B9_EXPORTED_DXIL ' "$out"/b9_*.log | awk '{n+=$1} END{print n}')" -eq 9
test "$(find "$out/dxil-fixtures" -type f -name '*.dxil' | wc -l)" -eq 5
(cd "$out/dxil-fixtures" && sha256sum *.dxil) > "$out/dxil-fixtures.sha256"
name=emit::tests::b9_sample_coverage_translated_exact
grep -Fx "$name: test" "$out/victory-shader.test-list.txt"
"$out/victory-shader.exe" --exact "$name" --nocapture --test-threads=1 2>&1 | tee "$out/translated.log"
test "$(grep -c 'B9_TRANSLATED_MASK bits=' "$out/translated.log")" -eq 240
grep -F '1 passed; 0 failed' "$out/translated.log"
selector_suffix=quad_mask_classifies_whole_zero_and_partial_quads
mapfile -t selector_matches < <(grep -E "(^|::)${selector_suffix}: test$" "$out/victory-gpu.test-list.txt" | sed 's/: test$//')
if [[ "${#selector_matches[@]}" -ne 1 ]]; then
  echo "Expected exactly one selector test in verified candidate binary; found ${#selector_matches[@]}" >&2
  cat "$out/victory-gpu.test-list.txt" >&2
  exit 1
fi
printf 'B9_SELECTOR_TEST=%s\n' "${selector_matches[0]}"
"$out/victory-gpu.exe" --exact "${selector_matches[0]}" --nocapture --test-threads=1 2>&1 | tee "$out/selector.log"
grep -F '1 passed; 0 failed' "$out/selector.log"
cargo check --locked -p victory-gpu --features diagnostics 2>&1 | tee "$out/diagnostics-check.log"
echo DEV2_858_CURRENT_WARP_EXACT selector=844 translated=240 refused=3
'@
& 'C:/Program Files/Git/bin/bash.exe' -lc $script
if ($LASTEXITCODE -ne 0) { throw "Current sample coverage gates failed: $LASTEXITCODE" }
