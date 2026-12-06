#!/usr/bin/env bash
set -euo pipefail
out="$PWD/offline-export"
cc -O2 -Wall -Wextra -Werror tools/offline-aco/compile.c -lvulkan -o "$out/compile"
shim="$PWD/mesa-build/src/amd/drm-shim/libamdgpu_noop_drm_shim.so"
python3 - "$PWD/mesa-build/src/amd/vulkan/libvulkan_radeon.so" "$out/icd.json" <<'PY'
import json,sys
json.dump({"file_format_version":"1.0.0","ICD":{"library_path":sys.argv[1],"api_version":"1.3.0"}},open(sys.argv[2],"w"))
PY
# Strictly matched synthetic controls, the negative control writes a
# different invocation's output slot without changing the final values.
for control in local cross; do
  if [[ "$control" == local ]]; then index='lane'; else index='(lane + 1u) & 31u'; fi
  cat > "$out/control-$control.mesh" <<EOF
#version 460
#extension GL_EXT_mesh_shader : require
layout(local_size_x=32) in;
layout(triangles, max_vertices=32, max_primitives=32) out;
void main() {
    SetMeshOutputsEXT(32,32);
    uint lane = gl_LocalInvocationIndex;
    uint i = $index;
    gl_MeshVerticesEXT[i].gl_Position = vec4((i & 1u) != 0u ? 3.0 : -1.0, (i & 2u) != 0u ? 3.0 : -1.0, 0.5, 1.0);
    gl_PrimitiveTriangleIndicesEXT[i] = uvec3(0,1,2);
}
EOF
  glslangValidator -V --target-env vulkan1.3 -S mesh "$out/control-$control.mesh" -o "$out/control-$control.spv"
done
dxil-build/dxil-spirv "$out/pixel.dxil" --output "$out/pixel.spv"
for name in lane-local edge-flags culled; do
  dxil-build/dxil-spirv "$out/$name.dxil" --output "$out/$name.spv"
done
for spv in "$out"/*.spv; do
  spirv-val --target-env vulkan1.3 "$spv"
  spirv-dis "$spv" -o "$spv.asm"
done
for name in lane-local edge-flags culled control-local control-cross; do
  grep -E 'OpEntryPoint MeshEXT.*"main"' "$out/$name.spv.asm"
  # This is deliberately the descriptor-free production mesh fixture.
  if grep -Eq 'DescriptorSet|PushConstant' "$out/$name.spv.asm"; then exit 1; fi
done
grep -E 'OpEntryPoint Fragment.*"main"' "$out/pixel.spv.asm"
if grep -Eq 'DescriptorSet|PushConstant' "$out/pixel.spv.asm"; then exit 1; fi
! cmp -s "$out/control-local.spv" "$out/control-cross.spv"
sha256sum "$out"/*.dxil "$out"/*.spv > "$out/mesh-input-sha256.txt"
failed=0
for target in navi31 gfx1201 gfx1200; do
  for wave in 32 64; do
    for name in lane-local edge-flags culled control-local control-cross; do
      log="$out/mesh-$name-$target-wave$wave.log"
      if ! env LD_PRELOAD="$shim" AMDGPU_GPU_ID="$target" VK_DRIVER_FILES="$out/icd.json" MESA_SHADER_CACHE_DISABLE=true RADV_DEBUG=shaders,shaderstats timeout 90 "$out/compile" "$out/$name.spv" 0 "$wave" "${target^^}" "$out/pixel.spv" 2>&1 | tee "$log"; then
        failed=1; continue
      fi
      grep -qx ACO_COMPILE_ONLY_OK "$log" || failed=1
    done
  done
done
# Compile the already validated #598 exported inputs; no regeneration or
# rerun of the previously neutral bounded-VGPR fixture.
licm_off="$(find licm-input -name nested-licm-off.dxil -print -quit)"
licm_on="$(find licm-input -name nested-licm-on.dxil -print -quit)"
test -s "$licm_off" && test -s "$licm_on"
! cmp -s "$licm_off" "$licm_on"
cp "$licm_off" "$out/licm-off.dxil"
cp "$licm_on" "$out/licm-on.dxil"
for arm in off on; do
  stem="$out/licm-$arm"
  dxil-build/dxil-spirv "$stem.dxil" --output "$stem.spv" --root-constant 0 0 0 1 --ssbo-uav --ssbo-srv --ssbo-scalar --subgroup-size 32 32
  spirv-val --target-env vulkan1.3 "$stem.spv"
  spirv-dis "$stem.spv" -o "$stem.spv.asm"
  python3 - "$stem.spv.asm" <<'PY'
import re,sys
s=open(sys.argv[1]).read()
assert re.findall(r'OpDecorate\s+%\S+\s+DescriptorSet\s+(\d+)',s)==['0']
assert re.findall(r'OpDecorate\s+%\S+\s+Binding\s+(\d+)',s)==['0']
assert re.search(r'OpVariable\s+%\S+\s+StorageBuffer',s)
assert 'OpEntryPoint GLCompute' in s
PY
  for target in navi31 gfx1201 gfx1200; do
    log="$stem-$target.log"
    if ! env LD_PRELOAD="$shim" AMDGPU_GPU_ID="$target" VK_DRIVER_FILES="$out/icd.json" MESA_SHADER_CACHE_DISABLE=true RADV_DEBUG=shaders,shaderstats timeout 90 "$out/compile" "$stem.spv" 1 32 "${target^^}" 2>&1 | tee "$log"; then
      failed=1; continue
    fi
    grep -qx ACO_COMPILE_ONLY_OK "$log" || failed=1
  done
done
sha256sum "$out"/licm-*.dxil "$out"/licm-*.spv > "$out/licm-input-sha256.txt"
python3 - "$out" <<'PY'
from pathlib import Path
import re,sys,json
out=Path(sys.argv[1]); rows=[]
for f in sorted(list(out.glob('mesh-*.log'))+list(out.glob('licm-*.log'))):
    txt=f.read_text(errors='replace')
    groups=re.split(r'^ACO_EXECUTABLE (.+)$',txt,flags=re.M)
    stages=[]
    for i in range(1,len(groups),2):
        section=groups[i+1]
        stats=dict(re.findall(r'^ACO_STAT (.+?) = (.+)$',section,re.M))
        stages.append({'executable':groups[i], 'stats':stats,
          'ds_instruction_mentions':len(re.findall(r'\bds_[a-z0-9_]+',section)),
          'export_instruction_mentions':len(re.findall(r'\bexp(?:_done)?\b',section)),
          'barrier_mentions':len(re.findall(r'\bs_barrier\b',section))})
    rows.append({'case':f.stem, 'compile_ok':'ACO_COMPILE_ONLY_OK' in txt, 'executables':stages})
(out/'ngg-licm-stats.json').write_text(json.dumps(rows,indent=2))
assert len(rows)==36, len(rows)
assert all(row['compile_ok'] and row['executables'] for row in rows)
print('NGG_LICM_COMPILE_ONLY_CASES',len(rows))
PY
exit "$failed"
