#!/usr/bin/env bash
# run in the actual patched AMD environment; this script does not install or substitute a driver.
set -euo pipefail
repo="${1:-.}"
out="${2:-amd-production-evidence}"
blocks="${3:-8}"
gates="${PRC_AMD_GATES:-binder,relax,lane_batch,wave,sanitize,detile,mapping}"
IFS=, read -r -a selected <<< "$gates"
for gate in "${selected[@]}"; do
  case "$gate" in binder|relax|lane_batch|wave|sanitize|detile|fp16|mapping|vk_texture|direct_twin|bc_band|mesh32|mesh64|early_depth|compute_wait|smem_wave) ;; *) echo "unknown gate: $gate" >&2; exit 2;; esac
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
printf 'gates=%s\nblocks=%s\n' "$gates" "$blocks" > "$out/manifest.txt"
if gate_enabled vk_texture; then
  : "${VICTORY_VK_DEVICE:?set the AMD Vulkan adapter index explicitly}"
  printf 'vk_device_index=%s\n653_off_on_source=%s\n' "$VICTORY_VK_DEVICE" ef184eef90667f5d9eb149a4f7bfaa78be490b12 >> "$out/manifest.txt"
fi
export VICTORY_LANE_BLOCKS="$blocks"
# on Linux, configure the Windows Rust target and Cargo runner for the existing patched Wine/vkd3d before calling.
# record the actual adapter, driver, runtime, and user-supplied configuration.
{ uname -a; rustc -Vv; cargo -V; printf 'target=%s\n' "${CARGO_BUILD_TARGET:-native}"; } > "$out/environment.txt"
if command -v vulkaninfo >/dev/null 2>&1; then vulkaninfo --summary >> "$out/environment.txt" 2>&1; fi
if command -v powershell.exe >/dev/null 2>&1; then
  powershell.exe -NoProfile -Command 'Get-CimInstance Win32_VideoController | Select-Object Name,DriverVersion,PNPDeviceID | Format-List' >> "$out/environment.txt"
fi
checkout() {
  local name="$1" sha="$2" dest="$tmp/$1" actual
  git -C "$repo" fetch https://github.com/tommiehansen/VIctory-xmem.git "$sha"
  git -C "$repo" worktree add --detach "$dest" "$sha"
  worktrees+=("$dest")
  actual="$(git -C "$dest" rev-parse HEAD)"
  test "$actual" = "$sha"
  printf '%s\t%s\n' "$name" "$actual" >> "$out/revisions.txt"
}
: > "$out/revisions.txt"
if gate_enabled binder; then
checkout binder 6011185e00a53d29cba91ff02cef9099ae18da23
(
  cd "$tmp/binder"
  export VICTORY_RECORD_PLACES=1
  cargo test --locked --release -p victory-gpu --features diagnostics --lib resolved_records_production_binder --no-run
  for ((b=0;b<blocks;b++)); do
    if ((b%2==0)); then order=(0 1 1 0); else order=(1 0 0 1); fi
    for i in 0 1 2 3; do
      arm="${order[$i]}"
      VICTORY_RECORD_RESOLVED="$arm" cargo test --locked --release -p victory-gpu --features diagnostics --lib resolved_records_production_binder -- --ignored --nocapture --test-threads=1 2>&1 | tee "$out/binder-$b-$i-$arm.log"
      test "$(grep -c 'RESOLVED_BIND_EXACT count=.* prep_ns=.* execute_wait_ns=.* cache_hits=.* cache_misses=.* lease_hits=.* lease_new=.* lease_failed=0' "$out/binder-$b-$i-$arm.log")" -eq 8
      grep -q 'test result: ok. 1 passed' "$out/binder-$b-$i-$arm.log"
    done
  done
)
python3 - "$out" "$blocks" <<'PY'
import pathlib, re, statistics, sys
root=pathlib.Path(sys.argv[1]); blocks=int(sys.argv[2])
metrics=['ns','bind_ns','record_ns','prep_ns','execute_wait_ns']
pairs={}
for block in range(blocks):
    order=[0,1,1,0] if block%2==0 else [1,0,0,1]
    for pos,arm in enumerate(order):
        text=(root/f'binder-{block}-{pos}-{arm}.log').read_text(errors='replace')
        rows=re.findall(r'RESOLVED_BIND_EXACT (count=.*)',text)
        assert len(rows)==8
        seen=set()
        for row in rows:
            values=dict(re.findall(r'(\w+)=(\w+)',row))
            n=int(values['count']); scenario=values['scenario']
            assert n in range(1,5) and scenario in ('stable','late') and int(values['enabled'])==arm
            assert (n,scenario) not in seen; seen.add((n,scenario))
            assert int(values['hits'])==(16*n if arm else 0)
            assert int(values['lease_failed'])==0
            pairs[n,scenario,block,pos]={k:int(values[k]) for k in metrics+['cache_hits','cache_misses','lease_hits','lease_new']}
with (root/'601-summary.md').open('w') as f:
    f.write('| Descriptors | Scenario | Metric | Off median (us) | On median (us) | Paired change |\n|---:|---|---|---:|---:|---:|\n')
    for n in range(1,5):
        for scenario in ('stable','late'):
            for metric in metrics:
                off=[]; on=[]
                for b in range(blocks):
                    order=[0,1,1,0] if b%2==0 else [1,0,0,1]
                    off.append(statistics.median(pairs[n,scenario,b,p][metric] for p in range(4) if order[p]==0))
                    on.append(statistics.median(pairs[n,scenario,b,p][metric] for p in range(4) if order[p]==1))
                assert all(x>0 for x in off)
                changes=[100*(y/x-1) for x,y in zip(off,on)]
                f.write(f'| {n} | {scenario} | {metric} | {statistics.median(off)/1000:.3f} | {statistics.median(on)/1000:.3f} | {statistics.median(changes):+.2f}% |\n')
    f.write('\nNested prep is included in bind; execute_wait is host submit/wait, not isolated GPU dispatch. Lease/cache rows retained in raw logs.\n')
PY
fi
if gate_enabled relax; then
checkout relax e622fd4b02dfea9e86b87dd5eca1868b0777da36
(
  cd "$tmp/relax"
  cargo test --locked --release -p victory-shader --lib rdna_wave32_relaxation_hardware_exact -- --ignored --nocapture --test-threads=1 2>&1 | tee "$out/574.log"
  test "$(grep -c 'PHASE12_RELAX_HARDWARE block=' "$out/574.log")" -eq "$blocks"
  test "$(grep -c 'PRC_WAVE_ADAPTER vendor=0x1002' "$out/574.log")" -eq 1
  grep -q 'test result: ok. 1 passed' "$out/574.log"
)
fi
if gate_enabled lane_batch; then
checkout lane_batch 9f1d386c5c2e73b8021cacdf3261f1b2424b14a8
(
  cd "$tmp/lane_batch"
  cargo test --locked --release -p victory-shader --lib phase12_lane_batch_hardware_exact -- --ignored --nocapture --test-threads=1 2>&1 | tee "$out/630.log"
  test "$(grep -c 'PHASE12_LANE_BATCH_HARDWARE reference=' "$out/630.log")" -eq "$((blocks*2))"
  test "$(grep -c 'PRC_WAVE_ADAPTER vendor=0x1002' "$out/630.log")" -eq 1
  grep -q 'test result: ok. 1 passed' "$out/630.log"
)
fi
if gate_enabled relax || gate_enabled lane_batch; then
python3 - "$out" "$blocks" <<'PY'
import pathlib, re, statistics, sys
root=pathlib.Path(sys.argv[1]); count=int(sys.argv[2])
for pr,pattern in [
    ('574',r'PHASE12_RELAX_HARDWARE block=(\d+) order=\[([^]]+)\] host_dispatch_ns=\[([^]]+)\] oracle=exact'),
    ('630',r'PHASE12_LANE_BATCH_HARDWARE reference=(\d+) block=(\d+) order=\[([^]]+)\] host_dispatch_ns=\[([^]]+)\] oracle=exact')
]:
    log=root/f'{pr}.log'
    if not log.exists(): continue
    groups={}
    for row in re.findall(pattern,log.read_text(errors='replace')):
        ref,block,order,times=('0',*row) if pr=='574' else row
        ref=int(ref); block=int(block)
        modes=[int(x) for x in order.split(',')]
        ns=[int(x) for x in times.split(',')]
        assert sorted(modes)==sorted([ref,1,1,ref]) and len(ns)==4
        assert (ref,block) not in groups
        groups[ref,block]=(statistics.median(t for m,t in zip(modes,ns) if m==ref),statistics.median(t for m,t in zip(modes,ns) if m==1))
    refs=[0] if pr=='574' else [0,2]
    assert set(groups)=={(ref,b) for ref in refs for b in range(count)}
    with (root/f'{pr}-summary.md').open('w') as f:
        f.write('| Reference | Host dispatch before (us) | After (us) | Paired time change | Wins |\n|---|---:|---:|---:|---:|\n')
        for ref in refs:
            pairs=[groups[ref,b] for b in range(count)]
            changes=[100*(y/x-1) for x,y in pairs]
            label='Native Wave64' if pr=='574' or ref==2 else 'Unbatched split'
            f.write(f'| {label} | {statistics.median(x for x,y in pairs)/1000:.3f} | {statistics.median(y for x,y in pairs)/1000:.3f} | {statistics.median(changes):+.2f}% | {sum(c<0 for c in changes)}/{count} |\n')
PY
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
checkout detile a539786ed564a3344d42099292d68b98ffe7437f
(
  cd "$tmp/detile"
  export VICTORY_GPU_DETILE=1 VICTORY_GPU_DETILE_TEST_AMD=1
  cargo test --locked --release -p victory-gpu --features diagnostics --lib gpudetile_production_prepared_copy_exact_and_paired --no-run
  # Each process contains eight exact CPU/GPU paired blocks.
  # Alternate the allocation reuse policy between fresh processes.
  for shape in 2m 8m 16m; do
  case "$shape" in 2m) payload=2097152;; 8m) payload=8388608;; 16m) payload=16777216;; esac
  for ((outer=0;outer<blocks;outer++)); do
    if ((outer%2==0)); then order=(0 1 1 0); else order=(1 0 0 1); fi
    for pos in 0 1 2 3; do
      reuse="${order[$pos]}"
      log="$out/604-$shape-$outer-$pos-$reuse.log"
      VICTORY_GPU_DETILE_TEST_SHAPE="$shape" VICTORY_GPU_DETILE_REUSE="$reuse" cargo test --locked --release -p victory-gpu --features diagnostics --lib gpudetile_production_prepared_copy_exact_and_paired -- --ignored --nocapture --test-threads=1 2>&1 | tee "$log"
      test "$(grep -c 'GPU_DETILE_ADAPTER id=.*physical=true' "$log")" -eq 1
      test "$(grep -c "GPU_DETILE_SHAPE .*payload=$payload$" "$log")" -eq 1
      test "$(grep -c 'GPU_DETILE_PRODUCTION block=.*oracle=exact physical=true' "$log")" -eq 8
      if [[ "$reuse" == 1 ]]; then
        test "$(grep -c 'GPU_DETILE_REUSE_SUMMARY enabled=true hits=16 physical=true' "$log")" -eq 1
      else
        test "$(grep -c 'GPU_DETILE_REUSE_SUMMARY enabled=false hits=0 physical=true' "$log")" -eq 1
      fi
      for b in 0 1 2 3 4 5 6 7; do
        test "$(grep -c "GPU_DETILE_PRODUCTION block=$b " "$log")" -eq 1
      done
      grep -q 'test result: ok. 1 passed' "$log"
    done
  done
  done
  # Report CPU fallback, fresh GPU allocation and warm GPU reuse separately.
  python3 - "$out" "$blocks" <<'PY'
import pathlib, re, statistics, sys
root=pathlib.Path(sys.argv[1]); outer=int(sys.argv[2]); data={}
pattern=r'GPU_DETILE_PRODUCTION block=(\d+) order=\[([^]]+)\] prep_ns=\[([^]]+)\] total_ns=\[([^]]+)\] oracle=exact physical=true'
for log in root.glob('604-*-*-*-*.log'):
    _,shape,b,pos,reuse=log.stem.split('-')
    rows=re.findall(pattern,log.read_text(errors='replace'))
    assert len(rows)==8
    for block,order,prep,total in rows:
        mode=[int(v) for v in order.split(',')]
        assert sorted(mode)==[0,0,2,2]
        for metric,values in [('prep',prep),('total',total)]:
            times=[int(v) for v in values.split(',')]
            for m,t in zip(mode,times):
                data.setdefault((shape,int(b),int(reuse),m,metric),[]).append(t)
with (root/'604-summary.md').open('w') as f:
    f.write('| Shape | Metric | CPU fresh (us) | GPU fresh (us) | CPU reuse process (us) | GPU reuse (us) | Paired GPU reuse change | Wins |\n|---|---|---:|---:|---:|---:|---:|---:|\n')
    for shape in ['2m','8m','16m']:
        for metric in ['prep','total']:
            vals={}
            for b in range(outer):
                for reuse in [0,1]:
                    for mode in [0,2]:
                        samples=data[shape,b,reuse,mode,metric]
                        assert len(samples)==32
                        vals[b,reuse,mode]=statistics.median(samples)
            med=[statistics.median(vals[b,reuse,mode] for b in range(outer))/1000 for reuse,mode in [(0,0),(0,2),(1,0),(1,2)]]
            changes=[100*(vals[b,1,2]/vals[b,0,2]-1) for b in range(outer)]
            f.write(f'| {shape} | {metric} | '+ ' | '.join(f'{v:.3f}' for v in med)+f' | {statistics.median(changes):+.2f}% | {sum(c<0 for c in changes)}/{outer} |\n')
PY
)
fi
if gate_enabled fp16; then
checkout fp16 e5dc5b1d912427f3e69afce7b97334877a956501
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
  cargo test --locked --release -p victory-shader --lib native_packed_fp16_scale_roundtrip_exact -- --nocapture --test-threads=1 2>&1 | tee "$out/586-scale.log"
  for arm in 0 1; do
    test "$(grep -c "PACKED_SCALE_CHAIN_EXACT arm=$arm cases=24 physical=true" "$out/586-scale.log")" -eq 1
  done
  grep -q 'test result: ok. 1 passed' "$out/586-scale.log"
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
shapes={('128','1','true'),('128','4','true'),('256','4','true'),('128','4','false')}
seen=set()
for log in root.glob('653-*-*-*.log'):
    _,b,pos,mode=log.stem.split('-')
    b,pos=int(b),int(pos)
    order=[0,1,1,0] if b%2==0 else [1,0,0,1]
    assert 0<=b<blocks and 0<=pos<4 and int(mode)==order[pos]
    assert (b,pos) not in seen
    seen.add((b,pos))
    rows=pattern.findall(log.read_text(errors='replace'))
    assert len(rows)==16,log
    samples=set()
    for w,n,eligible,sample,enabled,prep,total,hits in rows:
        shape=(w,n,eligible)
        sample=int(sample)
        assert shape in shapes and 0<=sample<4
        assert (shape,sample) not in samples
        samples.add((shape,sample))
        assert (enabled=='true')==(mode=='1')
        assert int(hits)==(int(n) if mode=='1' and eligible=='true' else 0)
        prep,total=int(prep),int(total)
        assert 0<prep<=total
        data.setdefault((shape,b,mode,'first' if sample==0 else 'warm'),[]).append((prep,total,total-prep))
    assert samples=={(shape,i) for shape in shapes for i in range(4)}
assert seen=={(b,pos) for b in range(blocks) for pos in range(4)}
with (root/'653-summary.md').open('w') as f:
    f.write('| Width | Batch | Eligible | Phase | Metric | Off us | On us | Paired change | Wins |\n|---|---|---|---|---|---:|---:|---:|---:|\n')
    for w,n,eligible in sorted(shapes):
        for phase in ('first','warm'):
            for metric,label in enumerate(('prep incl. conversion','complete upload/readback','post-prep incl. recording/readback')):
                pairs=[]
                for b in range(blocks):
                    a=data[(w,n,eligible),b,'0',phase]; z=data[(w,n,eligible),b,'1',phase]
                    assert len(a)==len(z)==(2 if phase=='first' else 6)
                    pairs.append((statistics.median(v[metric] for v in a),statistics.median(v[metric] for v in z)))
                assert all(a>0 for a,z in pairs)
                changes=[100*(z/a-1) for a,z in pairs]
                f.write(f'| {w} | {n} | {eligible} | {phase} | {label} | {statistics.median(a for a,z in pairs)/1000:.3f} | {statistics.median(z for a,z in pairs)/1000:.3f} | {statistics.median(changes):+.2f}% | {sum(x<0 for x in changes)}/{blocks} |\n')
    f.write('\nFirst sample per shape is not necessarily a cold driver/device: only the first eligible shape initializes the Vulkan context in a fresh process. Post-prep is a host wall-time residual, not isolated GPU transfer. The ineligible linear shape is the CPU fallback control.\n')

PY
)
fi
# Texture fixtures perform their own eight ABBA/BAAB blocks.
# Each process checks adapter identity and exact readback.
if gate_enabled direct_twin; then
checkout direct_twin c32f9c82935e91e9b3fb5608018044f6aac34b99
(
  cd "$tmp/direct_twin"
  export PRC_AMD_TEXTURE_PHYSICAL=1
  cargo test --locked --release -p victory-gpu --features diagnostics --lib direct_twin_copy_exact -- --ignored --nocapture --test-threads=1 2>&1 | tee "$out/657-paired.log"
  test "$(grep -c 'DIRECT_TWIN_EXACT format=' "$out/657-paired.log")" -eq 192
  grep -q 'PRC_TEXTURE_ADAPTER vendor=0x1002' "$out/657-paired.log"
  grep -q 'test result: ok. 1 passed' "$out/657-paired.log"
  for mode in 0 1; do
    VICTORY_DIRECT_TWIN_COPY="$mode" cargo test --locked --release -p victory-gpu --features diagnostics --lib direct_twin_production_exact -- --ignored --nocapture --test-threads=1 2>&1 | tee "$out/657-production-$mode.log"
    grep -q 'PRC_TEXTURE_ADAPTER vendor=0x1002' "$out/657-production-$mode.log"
    grep -q 'test result: ok. 1 passed' "$out/657-production-$mode.log"
  done
)
fi
if gate_enabled bc_band; then
checkout bc_band c1ec4ace244832bb8df6b49e97309ca564ab231b
(
  cd "$tmp/bc_band"
  export PRC_AMD_TEXTURE_PHYSICAL=1
  cargo test --locked --release -p victory-gpu --features diagnostics --lib bc_band_upload_exact -- --ignored --nocapture --test-threads=1 2>&1 | tee "$out/659-paired.log"
  test "$(grep -c 'BC_UPLOAD_EXACT swizzle=' "$out/659-paired.log")" -eq 128
  grep -q 'PRC_TEXTURE_ADAPTER vendor=0x1002' "$out/659-paired.log"
  grep -q 'test result: ok. 1 passed' "$out/659-paired.log"
  for mode in 0 1; do
    VICTORY_BC_BAND_STREAM="$mode" cargo test --locked --release -p victory-gpu --features diagnostics --lib bc_band_production_refresh_exact -- --ignored --nocapture --test-threads=1 2>&1 | tee "$out/659-production-$mode.log"
    grep -q 'PRC_TEXTURE_ADAPTER vendor=0x1002' "$out/659-production-$mode.log"
    grep -q 'test result: ok. 1 passed' "$out/659-production-$mode.log"
  done
)
fi
if gate_enabled direct_twin || gate_enabled bc_band; then
python3 - "$out" <<'PY'
import pathlib, re, statistics, sys
root=pathlib.Path(sys.argv[1])
for pr,pattern,metrics in [
    ('657', r'DIRECT_TWIN_EXACT format=(\d+) width=(\d+) block=(\d+) arm=(\d+) mode=(\d+) copy_ns=(\d+)', ['copy']),
    ('659', r'BC_UPLOAD_EXACT swizzle=(\d+) bpe=(\d+) block=(\d+) arm=(\d+) mode=(\d+) prep_ns=(\d+) total_ns=(\d+)', ['prep','total'])
]:
    log=root/f'{pr}-paired.log'
    if not log.exists(): continue
    data={}
    for row in re.findall(pattern,log.read_text(errors='replace')):
        a,b,block,arm,mode,*times=map(int,row)
        key=(a,b,block,mode)
        data.setdefault(key,[]).append(times)
    with (root/f'{pr}-summary.md').open('w') as f:
        f.write('| Shape | Metric | Before us | After us | Paired time change | Wins |\n|---|---|---:|---:|---:|---:|\n')
        for a,b in sorted({k[:2] for k in data}):
            for i,metric in enumerate(metrics):
                pairs=[]
                for block in range(8):
                    before=data[a,b,block,0]; after=data[a,b,block,1]
                    assert len(before)==len(after)==2
                    pairs.append((statistics.median(v[i] for v in before),statistics.median(v[i] for v in after)))
                changes=[100*(y/x-1) for x,y in pairs]
                f.write(f'| {a}/{b} | {metric} | {statistics.median(x for x,y in pairs)/1000:.3f} | {statistics.median(y for x,y in pairs)/1000:.3f} | {statistics.median(changes):+.2f}% | {sum(c<0 for c in changes)}/8 |\n')
PY
fi
# Isolated test-only revisions; production lowering is pinned to each PR head.
if gate_enabled mesh32 || gate_enabled mesh64; then
  for gate in mesh32 mesh64; do
    if ! gate_enabled "$gate"; then continue; fi
    case "$gate" in
      mesh32) pr=656; src=5917d4af18b73e1954f88cbfebfe6bdb7bbe1348; rev=c70bb3ed94f91c7c7d27cd92e8da5d2edf3f5750;;
      mesh64) pr=660; src=e61fdabe4d2dde49e845274f71c8f39a7e28bb27; rev=00baca0fda5d29ddbae102619c7699ece0541d41;;
    esac
    checkout "$gate" "$rev"
    printf '%s_production_source=%s\n' "$pr" "$src" >> "$out/manifest.txt"
    (
      cd "$tmp/$gate"
      VICTORY_MESH_PHYSICAL=1 VICTORY_MESH_BLOCKS="$blocks" cargo test --locked --release -p victory-shader --lib mesh_lane_physical_exact -- --ignored --nocapture --test-threads=1 2>&1 | tee "$out/$pr-physical.log"
      grep -q 'test result: ok. 1 passed' "$out/$pr-physical.log"
    )
  done
fi
if gate_enabled early_depth; then
  checkout early_depth bcde4eb029d212c41e7121d7afa64a73be641051
  printf '670_production_source=%s\n' 276f3409971f54366daba5d1fbd92101571d5da7 >> "$out/manifest.txt"
  (
    cd "$tmp/early_depth"
    VICTORY_EARLY_PHYSICAL=1 VICTORY_EARLY_BLOCKS="$blocks" cargo test --locked --release -p victory-shader --lib early_reject_buffer_profile_exact -- --ignored --nocapture --test-threads=1 2>&1 | tee "$out/670-physical.log"
    grep -q 'test result: ok. 1 passed' "$out/670-physical.log"
  )
fi
if gate_enabled mesh32 || gate_enabled mesh64 || gate_enabled early_depth; then
python3 - "$out" "$blocks" <<'PY'
import pathlib, re, statistics, sys
root=pathlib.Path(sys.argv[1]); blocks=int(sys.argv[2])
for pr,expected in [(656,7),(660,4),(670,12)]:
    path=root/f'{pr}-physical.log'
    if not path.exists(): continue
    raw=path.read_text(errors='replace')
    groups={}
    if pr==670:
        assert 'EARLY_PHYSICAL_ADAPTER' in raw
        pat=r'EARLY_PHYSICAL_ARM split=(\d+) color=(\[[^]]+\]) block=(\d+) pos=(\d+) arm=(\d+).*?EARLY_PHYSICAL_QUERY occlusion=(\d+) ps=(\d+) ticks=(\d+) frequency=(\d+)'
        rows=re.findall(pat,raw,re.S)
        assert len(rows)==expected*blocks*4
        assert raw.count('EARLY_REJECT_BUFFER_EXACT split=')==expected*blocks
        for split,color,b,p,arm,occ,ps,ticks,freq in rows:
            key=(f'{split} {color}',int(b),int(p))
            assert key not in groups
            assert int(freq)>0 and int(ticks)>0
            groups[key]=(int(arm),int(ticks)*1e9/int(freq),int(occ),int(ps))
    else:
        assert f'MESH_PHYSICAL_ADAPTER pr={pr}' in raw
        pat=rf'MESH_PHYSICAL_ARM pr={pr} case=(\S+) block=(\d+) pos=(\d+) arm=(\d+).*?MESH_PHYSICAL_QUERY draws=128 ticks=(\d+) frequency=(\d+).*?MESH_PHYSICAL_EXACT pr={pr} case=\1 block=\2 pos=\3 arm=\4 oracle=exact'
        rows=re.findall(pat,raw,re.S)
        assert len(rows)==expected*blocks*4
        for case,b,p,arm,ticks,freq in rows:
            key=(case,int(b),int(p))
            assert key not in groups and int(freq)>0 and int(ticks)>0
            groups[key]=(int(arm),int(ticks)*1e9/int(freq)/128)
    cases=sorted({k[0] for k in groups})
    assert len(cases)==expected
    assert set(groups)=={(case,b,p) for case in cases for b in range(blocks) for p in range(4)}
    with (root/f'{pr}-physical-summary.md').open('w') as f:
        f.write('| Case | Metric | Off median | On median | Paired change | Wins |\n|---|---|---:|---:|---:|---:|\n')
        for case in cases:
            for b in range(blocks):
                order=[0,1,1,0] if b%2==0 else [1,0,0,1]
                assert [groups[case,b,p][0] for p in range(4)]==order
                if pr==670:
                    occlusion=[groups[case,b,p][2] for p in range(4)]
                    assert len(set(occlusion))==1, (case,occlusion)
                    assert (occlusion[0]==0)==case.startswith('40 ')
            for metric,label in ([(1,'instrumented draw ns'),(2,'occlusion samples'),(3,'PS invocations')] if pr==670 else [(1,'ns/draw (128 draws)')]):
                pairs=[]
                for b in range(blocks):
                    arm=[groups[case,b,p] for p in range(4)]
                    pairs.append(tuple(statistics.median(v[metric] for v in arm if v[0]==mode) for mode in (0,1)))
                changes=[100*(z/a-1) for a,z in pairs if a>0]
                delta=f'{statistics.median(changes):+.2f}%' if len(changes)==blocks else 'n/a (zero baseline)'
                f.write(f'| {case} | {label} | {statistics.median(a for a,z in pairs):.2f} | {statistics.median(z for a,z in pairs):.2f} | {delta} | {sum(z<a for a,z in pairs)}/{blocks} |\n')
        f.write('\nGPU timestamps are instrumented whole-draw intervals, not isolated stage cost or gameplay FPS.\n')
PY
fi
if gate_enabled compute_wait; then
  checkout compute_wait bc5aed05433801018a9f19e3a5f98a309e46cbd2
  (
    cd "$tmp/compute_wait"
    VICTORY_WAIT_PHYSICAL=1 VICTORY_WAIT_BLOCKS="$blocks" cargo test --locked --release -p victory-gpu --features diagnostics --lib compute_wait_recording_profile -- --ignored --nocapture --test-threads=1 2>&1 | tee "$out/672-physical.log"
    grep -q 'WAIT_PHYSICAL_ADAPTER vendor=1002' "$out/672-physical.log"
    grep -q 'test result: ok. 1 passed' "$out/672-physical.log"
  )
  python3 - "$out" "$blocks" <<'PY'
import pathlib, re, statistics, sys
root=pathlib.Path(sys.argv[1]); blocks=int(sys.argv[2])
raw=(root/'672-physical.log').read_text(errors='replace')
pat=r'WAIT_PROFILE case=(\w+) block=(\d+) pos=(\d+) arm=(\d+) asked=(\d+) issued=(\d+) access_ns=(\d+) record_ns=(\d+) total_ns=(\d+) gpu_ns=(\d+) words=512'
rows={}
periods={'none':0,'sparse':16,'quarter':4,'every':1}
for case,b,p,arm,asked,issued,access,record,total,gpu in re.findall(pat,raw):
    b,p,arm,asked,issued,access,record,total,gpu=map(int,(b,p,arm,asked,issued,access,record,total,gpu))
    key=case,b,p
    order=[0,1,2,2,1,0] if b%2==0 else [2,1,0,0,1,2]
    assert key not in rows and case in periods and b<blocks and p<6 and arm==order[p]
    duplicates=0 if periods[case]==0 else len(range(0,1023,periods[case]))
    assert asked-issued==(duplicates if arm==2 else 0)
    assert 0<access and 0<record<=total and gpu>0
    rows[key]=(arm,access,record,total,gpu,issued)
assert set(rows)=={(c,b,p) for c in periods for b in range(blocks) for p in range(6)}
with (root/'672-summary.md').open('w') as f:
    f.write('| Case | Metric | Baseline | Disabled | Enabled | Paired enabled vs baseline | Wins |\n|---|---|---:|---:|---:|---:|---:|\n')
    for case in periods:
        for i,name in enumerate(('access ns (65536 accesses)','record ns','submit/wait inclusive ns','GPU chain ns','issued barriers'),1):
            pairs=[]
            for b in range(blocks):
                block=[rows[case,b,p] for p in range(6)]
                pairs.append(tuple(statistics.median(r[i] for r in block if r[0]==a) for a in range(3)))
            delta=[100*(c/a-1) for a,b,c in pairs]
            f.write(f'| {case} | {name} | {statistics.median(v[0] for v in pairs):.2f} | {statistics.median(v[1] for v in pairs):.2f} | {statistics.median(v[2] for v in pairs):.2f} | {statistics.median(delta):+.2f}% | {sum(c<a for a,b,c in pairs)}/{blocks} |\n')
    f.write('\nGPU timestamp interval covers an entire dependent compute chain over a CPU-visible L0 buffer; not isolated barrier latency, device-local memory or gameplay FPS.\n')
PY
fi
if gate_enabled smem_wave; then
  checkout smem_wave bf1152d7d74d342fe37d32df39dbd4c39ca9f429
  (
    cd "$tmp/smem_wave"
    VICTORY_FIRSTLANE_PHYSICAL=1 cargo test --locked --release -p victory-shader --lib firstlane_guest_wave32_diagnostic -- --nocapture --test-threads=1 2>&1 | tee "$out/352-wave.log"
    grep -q 'test result: ok. 1 passed' "$out/352-wave.log"
    VICTORY_FIRSTLANE_PHYSICAL=1 VICTORY_FIRSTLANE_ONLY=1 cargo test --locked --release -p victory-shader --lib wide_smem_guest_directory_semantic_exact -- --nocapture --test-threads=1 2>&1 | tee "$out/352-semantic.log"
    test "$(grep -c 'SMEM_SEMANTIC_EXACT case=shift_firstlane' "$out/352-semantic.log")" = 2
    grep -q 'SMEM_FIRSTLANE_FALLBACK_PAIR exact=true' "$out/352-semantic.log"
  )
fi
python3 - "$out" <<'PY'
import hashlib, pathlib, sys, zipfile
root=pathlib.Path(sys.argv[1])
files=sorted(p for p in root.iterdir() if p.is_file())
(root/'sha256.txt').write_text(''.join(f'{hashlib.sha256(p.read_bytes()).hexdigest()}  {p.name}\n' for p in files))
with zipfile.ZipFile(root/'evidence.zip','w',zipfile.ZIP_DEFLATED) as z:
    for p in files+[root/'sha256.txt']:
        z.write(p,p.name)
PY
echo "Selected tests passed their configured checks. Review paired cost and the recorded device/driver before interpreting performance."
