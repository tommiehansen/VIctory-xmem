$ErrorActionPreference = 'Stop'
$script = @'
set -euo pipefail
out="$(cygpath -u "$CI_ARTIFACT_DIR")"
mkdir -p "$out"
git init -q "$RUNNER_TEMP/algorithm-census"
cd "$RUNNER_TEMP/algorithm-census"
git fetch --depth=1 --no-tags https://github.com/tommiehansen/VIctory-xmem.git e91afd89233c94a20840df2642d5a9b54803b8af
git checkout --detach FETCH_HEAD
test "$(git rev-parse HEAD)" = "e91afd89233c94a20840df2642d5a9b54803b8af"
git rev-parse HEAD > "$out/candidate.source.txt"
sha256sum crates/victory-shader/src/emit/{mod.rs,lower.rs,counted.rs} > "$out/candidate.source.sha256"
rustc -Vv > "$out/toolchain.txt"
cargo test --locked --release -p victory-shader --lib --no-run --message-format=json > "$out/build.json"
exe="$(python -c 'import json,sys; xs=[x["executable"] for l in open(sys.argv[1]) if (x:=json.loads(l)).get("reason")=="compiler-artifact" and x.get("executable") and x.get("profile",{}).get("test") and x.get("target",{}).get("name")=="victory_shader"]; assert len(xs)==1,xs; print(xs[0])' "$out/build.json")"
cp "$exe" "$out/candidate.exe"
"$out/candidate.exe" --list | tr -d '\r' > "$out/test-list.txt"
export DEV2_ALGORITHM_CENSUS=1 VICTORY_D3D12_WARP=1
tests=(emit::tests::scalar_buffer_loads_read_the_same_dwords_one_call_or_four emit::barycentric_tests::a_pixel_first_lane_loop_serves_helper_lanes emit::wave64_tests::a_wave64_backward_permute_reads_exec_within_each_half emit::wave64_tests::a_far_early_out_is_left_out_and_the_gate_counts_the_lanes_of_both_halves emit::wave64_tests::a_first_lane_read_of_a_wave_alike_sum_under_a_wave_alike_loop)
for name in "${tests[@]}"; do
  grep -Fx "$name: test" "$out/test-list.txt" || { echo "missing registered test: $name" >&2; exit 1; }
done
for name in "${tests[@]}"; do
  short="${name##*::}"
  "$out/candidate.exe" --exact "$name" --nocapture --test-threads=1 2>&1 | tee "$out/$short.log"
  grep -F '1 passed; 0 failed' "$out/$short.log"
  grep -F 'B13_ALG_CENSUS ' "$out/$short.log" >/dev/null
done
echo "B13_CENSUS_PREFLIGHT_PASS tests=${#tests[@]}" | tee "$out/census.summary.txt"
'@
& 'C:/Program Files/Git/bin/bash.exe' -lc $script
if ($LASTEXITCODE -ne 0) { throw "Windows algorithm census test failed: $LASTEXITCODE" }
