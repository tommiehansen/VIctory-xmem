#!/usr/bin/env bash
set -euxo pipefail
out="$PWD/offline-export"
cc -O2 -Wall -Wextra tools/offline-aco/compile.c -lvulkan -o "$out/compile"
shim="$PWD/mesa-build/src/amd/drm-shim/libamdgpu_noop_drm_shim.so"
icd="$PWD/mesa-build/src/amd/vulkan/radeon_icd.x86_64.json"
# Use an absolute driver path regardless of the installed ICD JSON.
python3 - "$PWD/mesa-build/src/amd/vulkan/libvulkan_radeon.so" "$out/icd.json" <<'PY'
import json,sys
json.dump({"file_format_version":"1.0.0","ICD":{"library_path":sys.argv[1],"api_version":"1.3.0"}},open(sys.argv[2],"w"))
PY
for guest in 32 64; do
  cmp "$out/guest$guest-arm0.abi" "$out/guest$guest-arm1.abi"
  read -r words wave < "$out/guest$guest-arm0.abi"
  for arm in 0 1; do
    stem="$out/guest$guest-arm$arm"
    dxil-build/dxil-spirv "$stem.dxil" --output "$stem.spv" --root-constant 0 0 0 "$words" --ssbo-uav --ssbo-srv --ssbo-scalar --subgroup-size "$wave" "$wave"
    spirv-val --target-env vulkan1.3 "$stem.spv"
    spirv-dis "$stem.spv" -o "$stem.spvasm"
    # Fail closed if this narrowly scoped layout is not what was emitted.
    python3 - "$stem.spvasm" <<'PY'
import re,sys
s=open(sys.argv[1]).read()
assert re.findall(r'OpDecorate\s+%\S+\s+DescriptorSet\s+(\d+)',s)==['0']
assert re.findall(r'OpDecorate\s+%\S+\s+Binding\s+(\d+)',s)==['0']
assert re.search(r'OpVariable\s+%\S+\s+StorageBuffer',s)
assert 'OpEntryPoint GLCompute' in s and '"main"' in s
PY
    for target in navi31 gfx1200 gfx1201; do
      # deviceName must contain the requested architecture (Navi31 == gfx1100).
      arch="$target"
      if [ "$target" = navi31 ]; then arch=gfx1100; fi
      env LD_PRELOAD="$shim" AMDGPU_GPU_ID="$target" VK_DRIVER_FILES="$out/icd.json" MESA_SHADER_CACHE_DISABLE=true RADV_DEBUG=shaders,shaderstats timeout 60 "$out/compile" "$stem.spv" "$words" "$wave" "$arch" 2>&1 | tee "$stem-$target.log"
      grep -qx ACO_COMPILE_ONLY_OK "$stem-$target.log"
    done
  done
done
python3 - "$out" <<'PY'
from pathlib import Path
import re,sys,json
out=Path(sys.argv[1]); rows=[]
for f in sorted(out.glob('guest*-arm*-*.log')):
    stats=dict(re.findall(r'^ACO_STAT (.+?) = (.+)$',f.read_text(),re.M))
    assert stats, f
    rows.append({'case':f.stem, 'stats':stats})
assert len(rows)==12, len(rows)
print('ACO_MATCHED_STATS '+json.dumps(rows))
(out/'stats.json').write_text(json.dumps(rows,indent=2))
PY
