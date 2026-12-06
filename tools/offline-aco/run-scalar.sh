#!/usr/bin/env bash
set -euo pipefail
out="$PWD/offline-export"
cc -O2 -Wall -Wextra -Werror tools/offline-aco/compile-scalar.c -lvulkan -o "$out/compile"
shim="$PWD/mesa-build/src/amd/drm-shim/libamdgpu_noop_drm_shim.so"
python3 - "$PWD/mesa-build/src/amd/vulkan/libvulkan_radeon.so" "$out/icd.json" <<'PY'
import json,sys
json.dump({"file_format_version":"1.0.0","ICD":{"library_path":sys.argv[1],"api_version":"1.3.0"}},open(sys.argv[2],"w"))
PY
for family in bounded span; do
  while IFS= read -r dxil; do
    name="$(basename "$dxil" .dxil)"
    wave="${name#w}"; wave="${wave%%-*}"
    stem="$out/$family-$name"
    cp "$dxil" "$stem.dxil"
    dxil-build/dxil-spirv "$stem.dxil" --output "$stem.spv" --root-constant 0 0 0 4 --ssbo-uav --ssbo-srv --ssbo-scalar --subgroup-size "$wave" "$wave"
    spirv-val --target-env vulkan1.3 "$stem.spv"
    spirv-dis "$stem.spv" -o "$stem.spvasm"
    python3 - "$stem.spvasm" <<'PY'
import re,sys
s=open(sys.argv[1]).read()
assert re.findall(r'OpDecorate\s+%\S+\s+DescriptorSet\s+(\d+)',s) and set(re.findall(r'OpDecorate\s+%\S+\s+DescriptorSet\s+(\d+)',s))=={'0'}
assert set(re.findall(r'OpDecorate\s+%\S+\s+Binding\s+(\d+)',s))=={'0'}
assert re.search(r'OpVariable\s+%\S+\s+StorageBuffer',s)
assert 'OpEntryPoint GLCompute' in s and '"main"' in s
PY
    for target in navi31 gfx1201 gfx1200; do
      env LD_PRELOAD="$shim" AMDGPU_GPU_ID="$target" VK_DRIVER_FILES="$out/icd.json" MESA_SHADER_CACHE_DISABLE=true RADV_DEBUG=shaders,shaderstats timeout 90 "$out/compile" "$stem.spv" 4 "$wave" "${target^^}" 2>&1 | tee "$stem-$target.log"
      grep -qx ACO_COMPILE_ONLY_OK "$stem-$target.log"
    done
  done < <(find "scalar-input/$family" -name '*.dxil' | sort)
done
sha256sum "$out"/*.dxil "$out"/*.spv > "$out/scalar-input-sha256.txt"
python3 - "$out" <<'PY'
import re,json,sys,hashlib
from pathlib import Path
out=Path(sys.argv[1]); rows=[]
for f in sorted(out.glob('*.log')):
    txt=f.read_text(errors='replace')
    stats=dict(re.findall(r'^ACO_STAT (.+?) = (.+)$',txt,re.M))
    assert stats, f
    isa=re.findall(r'^ACO_IR_BEGIN ([^\n]+)\n(.*?)\nACO_IR_END',txt,re.M|re.S)
    rows.append({'case':f.stem,'stats':stats,'ir_sha256':{k:hashlib.sha256(v.encode()).hexdigest() for k,v in isa}})
assert len(rows)==204,len(rows)
(out/'scalar-stats.json').write_text(json.dumps(rows,indent=2))
for r in rows: print('SCALAR_ACO '+json.dumps(r))
PY
