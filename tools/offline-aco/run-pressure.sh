#!/usr/bin/env bash
set -euo pipefail
out="$PWD/pressure-export"
cc -O2 -Wall -Wextra -Werror tools/offline-aco/compile-scalar.c -lvulkan -o "$out/compile"
shim="$PWD/mesa-build/src/amd/drm-shim/libamdgpu_noop_drm_shim.so"
python3 - "$PWD/mesa-build/src/amd/vulkan/libvulkan_radeon.so" "$out" <<'PY'
import json,sys,pathlib
out=pathlib.Path(sys.argv[2])
(out/'icd.json').write_text(json.dumps({"file_format_version":"1.0.0","ICD":{"library_path":sys.argv[1],"api_version":"1.3.0"}}))
for n in (4,96,192,320):
    lines=['#version 460','#extension GL_KHR_shader_subgroup_basic : require','#extension GL_KHR_shader_subgroup_ballot : require',
           'layout(local_size_x=64) in;',
           'layout(set=0,binding=0,std430) coherent volatile buffer Data { uint v[]; } d;',
           'layout(push_constant) uniform Root { uint base; } pc;',
           'void main() {']
    for i in range(n):
        lines += [f'uint x{i}=subgroupBroadcastFirst(d.v[pc.base+{i}u]);',
                  f'uint y{i}=bitfieldReverse(x{i});']
    lines += ['memoryBarrierBuffer(); barrier();','uint lane=gl_GlobalInvocationID.x;']
    for i in range(n):
        lines += [f'd.v[pc.base+{n}u+lane*{2*n}u+{2*i}u]=y{i};',
                  f'd.v[pc.base+{n}u+lane*{2*n}u+{2*i+1}u]=x{i};']
    lines += ['}']
    (out/f'pressure-{n}.comp').write_text('\n'.join(lines)+'\n')
for n in (160,320):
    lines=['#version 460','#extension GL_KHR_shader_subgroup_basic : require','#extension GL_KHR_shader_subgroup_ballot : require',
           'layout(local_size_x=64) in;',
           'layout(set=0,binding=0,std430) coherent volatile buffer Data { uint v[]; } d;',
           'layout(push_constant) uniform Root { uint base; } pc;',
           'void main() {','uint x=subgroupBroadcastFirst(d.v[pc.base]);']
    for i in range(n):
        lines += [f'uint y{i}=x*{i+3}u;']
    lines += ['memoryBarrierBuffer(); barrier();','uint lane=gl_GlobalInvocationID.x;']
    for i in range(n):
        lines += [f'd.v[pc.base+1u+lane*{2*n}u+{2*i}u]=y{i};',
                  f'd.v[pc.base+1u+lane*{2*n}u+{2*i+1}u]=x;']
    lines += ['}']
    (out/f'shared-{n}.comp').write_text('\n'.join(lines)+'\n')
PY
for source in "$out"/*.comp; do
  stem="${source%.comp}"
  glslangValidator -V --target-env vulkan1.3 "$source" -o "$stem.spv"
  spirv-val --target-env vulkan1.3 "$stem.spv"
  for wave in 32 64; do
    for target in navi31 gfx1200 gfx1201; do
      env LD_PRELOAD="$shim" AMDGPU_GPU_ID="$target" VK_DRIVER_FILES="$out/icd.json" MESA_SHADER_CACHE_DISABLE=true ACO_DEBUG=validateir,validatera RADV_DEBUG=shaders,shaderstats timeout 120 "$out/compile" "$stem.spv" 4 "$wave" "${target^^}" 2>&1 | tee "$stem-$wave-$target.log"
      grep -qx ACO_COMPILE_ONLY_OK "$stem-$wave-$target.log"
    done
  done
done
python3 - "$out" <<'PY'
import re,json,sys,hashlib
from pathlib import Path
out=Path(sys.argv[1]); rows={}
for f in sorted(out.glob('*.log')):
    txt=f.read_text(errors='replace')
    stats=dict(re.findall(r'^ACO_STAT (.+?) = (.+)$',txt,re.M))
    assert stats, f
    source=f.stem.rsplit('-',2)[0]
    rows[f.stem]={'stats':stats,'sha256':hashlib.sha256((out/(source+'.spv')).read_bytes()).hexdigest(),'placement':' '.join(re.findall(r'^DR11_(?:SCALAR_SINK|SINK_CENSUS|TEMP_REMAT) .+,txt,re.M))}
assert len(rows)==36,len(rows)
(out/'stats.json').write_text(json.dumps(rows,indent=2))
PY
,txt,re.M))}
assert len(rows)==24,len(rows)
(out/'stats.json').write_text(json.dumps(rows,indent=2))
PY
