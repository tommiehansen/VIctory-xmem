#!/usr/bin/env bash
set -euo pipefail
out="$PWD/offline-export"
cc -O2 -Wall -Wextra -Werror tools/offline-aco/compile.c -lvulkan -o "$out/compile"
shim="$PWD/mesa-build/src/amd/drm-shim/libamdgpu_noop_drm_shim.so"
python3 - "$PWD/mesa-build/src/amd/vulkan/libvulkan_radeon.so" "$out/icd.json" <<'PY'
import json,sys
json.dump({"file_format_version":"1.0.0","ICD":{"library_path":sys.argv[1],"api_version":"1.3.0"}},open(sys.argv[2],"w"))
PY
failed=0
for workload in licm fp16 descriptor; do
  words=5
  if [[ "$workload" == licm ]]; then words=1; fi
  if cmp -s "$out/$workload-0.dxil" "$out/$workload-1.dxil"; then echo "IDENTICAL_DXIL $workload"; fi
  for arm in 0 1; do
    stem="$out/$workload-$arm"
    if ! dxil-build/dxil-spirv "$stem.dxil" --output "$stem.spv" --root-constant 0 0 0 "$words" --ssbo-uav --ssbo-srv --ssbo-scalar --subgroup-size 32 32; then failed=1; continue; fi
    if ! spirv-val --target-env vulkan1.3 "$stem.spv"; then failed=1; continue; fi
    spirv-dis "$stem.spv" -o "$stem.spv.asm"
    if ! python3 - "$stem.spv.asm" <<'PY'
import re,sys
s=open(sys.argv[1]).read()
assert re.findall(r'OpDecorate\s+%\S+\s+DescriptorSet\s+(\d+)',s)==['0']
assert re.findall(r'OpDecorate\s+%\S+\s+Binding\s+(\d+)',s)==['0']
assert 'OpEntryPoint GLCompute' in s
assert re.search(r'OpVariable\s+%\S+\s+StorageBuffer',s)
PY
    then failed=1; continue; fi
    for target in navi31 gfx1201 gfx1200; do
      log="$stem-$target.log"
      if ! env LD_PRELOAD="$shim" AMDGPU_GPU_ID="$target" VK_DRIVER_FILES="$out/icd.json" MESA_SHADER_CACHE_DISABLE=true RADV_DEBUG=shaders,shaderstats timeout 90 "$out/compile" "$stem.spv" "$words" 32 "${target^^}" 2>&1 | tee "$log"; then failed=1; continue; fi
      grep -qx ACO_COMPILE_ONLY_OK "$log" || failed=1
    done
  done
done
sha256sum "$out"/*.dxil "$out"/*.spv > "$out/compute-input-sha256.txt"
python3 - "$out" <<'PY'
from pathlib import Path
import re,sys,json
out=Path(sys.argv[1]); rows=[]
for f in sorted(out.glob('*-[01]-*.log')):
    txt=f.read_text(errors='replace')
    stats=dict(re.findall(r'^ACO_STAT (.+?) = (.+)$',txt,re.M))
    rows.append({'case':f.stem, 'compile_ok':'ACO_COMPILE_ONLY_OK' in txt, 'stats':stats})
(out/'compute-pairs.json').write_text(json.dumps(rows,indent=2))
for row in rows: print('COMPUTE_ACO '+json.dumps(row))
assert len(rows)==18, len(rows)
assert all(row['compile_ok'] and row['stats'] for row in rows)
PY
exit "$failed"
