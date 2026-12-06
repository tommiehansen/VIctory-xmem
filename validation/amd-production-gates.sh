#!/usr/bin/env bash
# run in the actual patched AMD environment; this script does not install or substitute a driver.
set -euo pipefail
repo="${1:-.}"
out="${2:-amd-production-evidence}"
blocks="${3:-8}"
gates="${PRC_AMD_GATES:-binder,relax,lane_batch,wave,sanitize,detile,fp16,mapping}"
IFS=, read -r -a selected <<< "$gates"
for gate in "${selected[@]}"; do
  case "$gate" in binder|relax|lane_batch|wave|sanitize|detile|fp16|mapping|vk_texture) ;; *) echo "unknown gate: $gate" >&2; exit 2;; esac
done
gate_enabled() { [[ ",$gates," == *",$1,"* ]]; }
case "$blocks" in 4|8) ;; *) echo "blocks must be 4 or 8" >&2; exit 2;; esac
repo="$(cd "$repo" && pwd)"
mkdir -p "$out"
out="$(cd "$out" && pwd)"
if [[ -n "$(ls -A "$out")" ]]; then echo "output directory must be empty: $out" >&2; exit 2; fi
tmp="$(mktemp -d)"
worktrees=()
cleanup() {
  for w in "${worktrees[@]}"; do git -C "$repo" worktree remove "$w" || true; done
  rmdir "$tmp" || true
}
trap cleanup EXIT
unset VICTORY_D3D12_WARP VICTORY_WARP
export VICTORY_LANE_BLOCKS="$blocks"
# on Linux, configure the Windows Rust target and Cargo runner for the existing patched Wine/vkd3d before calling.
# record the actual adapter, driver, runtime, and user-supplied configuration.
{ uname -a; rustc -Vv; cargo -V; printf 'target=%s\n' "${CARGO_BUILD_TARGET:-native}"; } > "$out/environment.txt"
if command -v vulkaninfo >/dev/null 2>&1; then vulkaninfo --summary >> "$out/environment.txt" 2>&1; fi
if command -v powershell.exe >/dev/null 2>&1; then
  powershell.exe -NoProfile -Command 'Get-CimInstance Win32_VideoController | Select-Object Name,DriverVersion,PNPDeviceID | Format-List' >> "$out/environment.txt"
fi
checkout() {
  local name="$1" sha="$2" dest="$tmp/$1"
  git -C "$repo" fetch https://github.com/tommiehansen/VIctory-xmem.git "$sha"
  git -C "$repo" worktree add --detach "$dest" "$sha"
  worktrees+=("$dest")
  git -C "$dest" rev-parse HEAD >> "$out/revisions.txt"
}
: > "$out/revisions.txt"
if gate_enabled binder; then
checkout binder 1f3f689a419c89b392b32bb0ae6532c6752d7713
(
  cd "$tmp/binder"
  export VICTORY_RECORD_PLACES=1
  cargo test --locked --release -p victory-gpu --features diagnostics --lib resolved_records_production_binder --no-run
  for ((b=0;b<blocks;b++)); do
    if ((b%2==0)); then order=(0 1 1 0); else order=(1 0 0 1); fi
    for i in 0 1 2 3; do
      arm="${order[$i]}"
      VICTORY_RECORD_RESOLVED="$arm" cargo test --locked --release -p victory-gpu --features diagnostics --lib resolved_records_production_binder -- --ignored --nocapture --test-threads=1 2>&1 | tee "$out/binder-$b-$i-$arm.log"
      test "$(grep -c 'RESOLVED_BIND_EXACT count=' "$out/binder-$b-$i-$arm.log")" -eq 8
      grep -q 'test result: ok. 1 passed' "$out/binder-$b-$i-$arm.log"
    done
  done
)
fi
if gate_enabled relax; then
checkout relax c9ff09561bec166f0e128ff571a1b728be72e2ed
(
  cd "$tmp/relax"
  cargo test --locked --release -p victory-shader --lib rdna_wave32_relaxation_hardware_exact -- --ignored --nocapture --test-threads=1 2>&1 | tee "$out/574.log"
  test "$(grep -c 'PHASE12_RELAX_HARDWARE block=' "$out/574.log")" -eq "$blocks"
  grep -q 'test result: ok. 1 passed' "$out/574.log"
)
fi
if gate_enabled lane_batch; then
checkout lane_batch 28a1a55745bf2a073ac10ef285806406f5c22126
(
  cd "$tmp/lane_batch"
  cargo test --locked --release -p victory-shader --lib phase12_lane_batch_hardware_exact -- --ignored --nocapture --test-threads=1 2>&1 | tee "$out/630.log"
  test "$(grep -c 'PHASE12_LANE_BATCH_HARDWARE reference=' "$out/630.log")" -eq "$((blocks*2))"
  grep -q 'test result: ok. 1 passed' "$out/630.log"
)
fi
if gate_enabled wave; then
checkout wave 9e475bf8ebd0d16a343c24a2c0f26665dba07c13
(
  cd "$tmp/wave"
  export VICTORY_HW_RT=1
  export VICTORY_WAVE_GRAPH_BLOCKS=4
  cargo test --locked --release -p victory-gpu --features diagnostics --lib wave_graph_production_exact --no-run
  printf 'comparison\tblock\tposition\tscratch\tbatch\tlog\n' > "$out/633-processes.tsv"
  # each fresh process has four exact timed samples and one independent memory probe.
  for comparison in scratch sizes both; do
    for ((b=0;b<blocks;b++)); do
      if ((b%2==0)); then order=(0 1 1 0); else order=(1 0 0 1); fi
      for i in 0 1 2 3; do
        arm="${order[$i]}"
        scratch=0; batch=0
        if [[ "$arm" == 1 ]]; then
          case "$comparison" in
            scratch) scratch=1;;
            sizes) batch=1;;
            both) scratch=1; batch=1;;
          esac
        fi
        log="633-$comparison-$b-$i-$scratch-$batch.log"
        VICTORY_HW_RT_WAVE_SCRATCH="$scratch" VICTORY_HW_RT_WAVE_SIZES="$batch" cargo test --locked --release -p victory-gpu --features diagnostics --lib wave_graph_production_exact -- --ignored --nocapture --test-threads=1 2>&1 | tee "$out/$log"
        test "$(grep -c 'WAVE_GRAPH_DEVICE adapter=' "$out/$log")" -eq 1
        test "$(grep -c "WAVE_GRAPH_EXACT scratch=$scratch batch=$batch sample=.* oracle=exact" "$out/$log")" -eq 4
        for sample in 0 1 2 3; do
          test "$(grep -c "WAVE_GRAPH_EXACT scratch=$scratch batch=$batch sample=$sample " "$out/$log")" -eq 1
        done
        test "$(grep -c "WAVE_GRAPH_MEMORY scratch=$scratch batch=$batch " "$out/$log")" -eq 1
        grep -q 'test result: ok. 1 passed' "$out/$log"
        printf '%s\t%s\t%s\t%s\t%s\t%s\n' "$comparison" "$b" "$i" "$scratch" "$batch" "$log" >> "$out/633-processes.tsv"
      done
    done
  done
  test "$(wc -l < "$out/633-processes.tsv")" -eq "$((1+3*blocks*4))"
)
fi
if gate_enabled sanitize; then
checkout sanitize d7bd1ba4f650b0000509c563627d63f551a2603b
(
  cd "$tmp/sanitize"
  export VICTORY_GRAPH_PRODUCTION=1
  export VICTORY_HW_RT_SANITIZE_GRAPH=1
  export VICTORY_GRAPH_BLOCKS="$blocks"
  cargo test --locked -p victory-gpu --release --features diagnostics --lib sanitize_graph_native_exact_paired -- --ignored --nocapture --test-threads=1 2>&1 | tee "$out/634.log"
  grep -q 'test result: ok. 1 passed' "$out/634.log"
  test "$(grep -c 'SANITIZE_GRAPH_ADAPTER vendor=0x1002 .*production=true' "$out/634.log")" -eq 1
  test "$(grep -c 'SANITIZE_GRAPH_ADAPTIVE .*oracle=exact .*production=true' "$out/634.log")" -eq "$((72*blocks))"
  test "$(grep 'SANITIZE_GRAPH_ADAPTIVE ' "$out/634.log" | sed -E 's/.*tasks=([^ ]+) case=([^ ]+) block=([^ ]+).*/\1 \2 \3/' | sort -u | wc -l)" -eq "$((72*blocks))"
  if grep 'SANITIZE_GRAPH_ADAPTIVE ' "$out/634.log" | grep -q 'frequency=0 '; then exit 1; fi
)
fi
if gate_enabled detile; then
checkout detile fb6b477ffb81568491780377309affe3f06ead8b
(
  cd "$tmp/detile"
  export VICTORY_GPU_DETILE=1 VICTORY_GPU_DETILE_TEST_AMD=1
  cargo test --locked --release -p victory-gpu --features diagnostics --lib gpudetile_production_prepared_copy_exact_and_paired -- --ignored --nocapture --test-threads=1 2>&1 | tee "$out/604.log"
  test "$(grep -c 'GPU_DETILE_ADAPTER id=.*physical=true' "$out/604.log")" -eq 1
  test "$(grep -c 'GPU_DETILE_PRODUCTION block=.*oracle=exact physical=true' "$out/604.log")" -eq 8
  for b in 0 1 2 3 4 5 6 7; do
    test "$(grep -c "GPU_DETILE_PRODUCTION block=$b " "$out/604.log")" -eq 1
  done
  grep -q 'test result: ok. 1 passed' "$out/604.log"
  grep 'GPU_DETILE_PRODUCTION block=' "$out/604.log" > "$out/604-measurements.txt"
)
fi
if gate_enabled fp16; then
checkout fp16 b289e55e61de3f7f22f2e11793b704788b2d7b19
(
  cd "$tmp/fp16"
  export VICTORY_FP16_TEST_AMD=1
  cargo test --locked --release -p victory-shader --lib native_packed_fp16_multiply_exceptional_and_join -- --nocapture --test-threads=1 2>&1 | tee "$out/586.log"
  test "$(grep -c 'FP16_ADAPTER physical=true name=' "$out/586.log")" -eq 1
  for op in mul add mixed join scale; do
    test "$(grep -c "PACKED_FP16_EXACT op=$op cases=9 physical=true nan_payload_differences=" "$out/586.log")" -eq 1
  done
  grep -q 'test result: ok. 1 passed' "$out/586.log"
  grep 'PACKED_FP16_EXACT op=' "$out/586.log" > "$out/586-correctness.txt"
)
fi
if gate_enabled mapping; then
checkout mapping 62e9f08e59edda437335b8bb58d818ad7bae8218
(
  cd "$tmp/mapping"
  cargo test --locked --release -p victory-hle xmem_page_run_production_binding_exact --no-run
  for ((b=0;b<blocks;b++)); do
    if ((b%2==0)); then order=(0 1 1 0); else order=(1 0 0 1); fi
    for i in 0 1 2 3; do
      arm="${order[$i]}"
      log="$out/651-$b-$i-$arm.log"
      VICTORY_BATCH_MAPPING_VIEWS="$arm" cargo test --locked --release -p victory-hle xmem_page_run_production_binding_exact -- --ignored --nocapture --test-threads=1 2>&1 | tee "$log"
      if [[ "$arm" == 1 ]]; then mode=true; runs=8; else mode=false; runs=0; fi
      for n in 1 4 16 64 256; do
        test "$(grep -c "XMEM_BIND_EXACT pages=$n batch=$mode ns=" "$log")" -eq 1
      done
      test "$(grep -c "XMEM_BIND_ACTIVATION batch=$mode runs=$runs" "$log")" -eq 1
      grep -q 'test result: ok. 1 passed' "$log"
    done
  done
)
fi
if gate_enabled vk_texture; then
checkout vk_texture ef184eef90667f5d9eb149a4f7bfaa78be490b12
(
  cd "$tmp/vk_texture"
  # Vulkan adapter must match the D3D12 AMD PCI device identity.
  unset VICTORY_VK_TEST_SOFTWARE
  cargo test --locked --release -p victory-gpu --features direct-vulkan,diagnostics --lib vk_staging_production_physical_exact --no-run
  for ((b=0;b<blocks;b++)); do
    if ((b%2==0)); then order=(0 1 1 0); else order=(1 0 0 1); fi
    for i in 0 1 2 3; do
      arm="${order[$i]}"
      log="$out/653-$b-$i-$arm.log"
      VICTORY_VK_COMPUTE="$arm" cargo test --locked --release -p victory-gpu --features direct-vulkan,diagnostics --lib vk_staging_production_physical_exact -- --ignored --nocapture --test-threads=1 2>&1 | tee "$log"
      test "$(grep -c 'VK_STAGE_EXACT .*oracle=exact' "$log")" -eq 16
      test "$(grep -c 'VK_STAGE_ADAPTER vendor=0x1002' "$log")" -eq 1
      grep -q 'test result: ok. 1 passed' "$log"
      if [[ "$arm" == 1 ]]; then
        test "$(grep -c 'VICTORY_VK_DEVICE .*vendor=0x1002 .*type=\(DISCRETE_GPU\|INTEGRATED_GPU\)' "$log")" -eq 1
        dxgi="$(grep 'VK_STAGE_ADAPTER ' "$log" | sed -E 's/.*device=(0x[0-9a-f]+).*/\1/')"
        vk="$(grep 'VICTORY_VK_DEVICE ' "$log" | sed -E 's/.*device=(0x[0-9a-f]+).*/\1/')"
        test "$dxgi" = "$vk"
      fi
    done
  done
  python3 - "$out" "$blocks" <<'PY'
import pathlib, re, statistics, sys
root=pathlib.Path(sys.argv[1]); blocks=int(sys.argv[2])
pattern=re.compile(r'VK_STAGE_EXACT width=(\d+) batch=(\d+) eligible=(true|false) sample=(\d+) enabled=(true|false) prep_ns=(\d+) total_ns=(\d+) hits=(\d+) oracle=exact')
data={}
for log in root.glob('653-*-*-*.log'):
    _,b,arm,mode=log.stem.split('-')
    rows=pattern.findall(log.read_text(errors='replace'))
    assert len(rows)==16,log
    for w,n,eligible,sample,enabled,prep,total,hits in rows:
        assert (enabled=='true')==(mode=='1')
        assert int(hits)==(int(n) if mode=='1' and eligible=='true' else 0)
        if int(sample)==0: continue # first call/shape warm-up retained in raw log
        data.setdefault((w,n,eligible,int(b),mode),[]).append((int(prep),int(total)))
with (root/'653-summary.md').open('w') as f:
    f.write('| Width | Batch | Eligible | Prep before/after us | Paired prep | Total before/after us | Paired total | Wins |\n|---|---|---|---|---|---|---|---|\n')
    for w,n,eligible in sorted({k[:3] for k in data}):
        rows=[]
        for metric in (0,1):
            pairs=[]
            for b in range(blocks):
                a=data[w,n,eligible,b,'0']; z=data[w,n,eligible,b,'1']
                assert len(a)==len(z)==6
                pairs.append((statistics.median(v[metric] for v in a),statistics.median(v[metric] for v in z)))
            changes=[100*(z/a-1) for a,z in pairs]
            rows.append((statistics.median(a for a,z in pairs)/1000,statistics.median(z for a,z in pairs)/1000,statistics.median(changes),sum(x<0 for x in changes)))
        a,z=rows
        f.write(f'| {w} | {n} | {eligible} | {a[0]:.3f}/{a[1]:.3f} | {a[2]:+.2f}% | {z[0]:.3f}/{z[1]:.3f} | {z[2]:+.2f}% | {z[3]}/{blocks} |\n')
PY
)
fi
echo "Selected tests passed their configured checks. Review paired cost and the recorded device/driver before interpreting performance."
