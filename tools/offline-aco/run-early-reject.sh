#!/usr/bin/env bash
set -euo pipefail
out="$PWD/offline-export"
cc -O2 -Wall -Wextra -Werror tools/offline-aco/compile-early.c -lvulkan -o "$out/compile"
shim="$PWD/mesa-build/src/amd/drm-shim/libamdgpu_noop_drm_shim.so"
python3 - "$PWD/mesa-build/src/amd/vulkan/libvulkan_radeon.so" "$out/icd.json" <<'PY'
import json,sys
json.dump({"file_format_version":"1.0.0","ICD":{"library_path":sys.argv[1],"api_version":"1.3.0"}},open(sys.argv[2],"w"))
PY
# Preserve the pinned driver's actual early/late depth selection source.
if ! test -d mesa-src/.git; then
  git clone --depth 1 --branch mesa-26.3.1 https://gitlab.freedesktop.org/mesa/mesa.git mesa-src
fi
test "$(git -C mesa-src rev-parse HEAD)" = fec8830e9c94b1d67f3d8469467d5529fb2978cd
grep -n -C 12 -E 'EARLY_Z_THEN_LATE_Z|DEPTH_BEFORE_SHADER' mesa-src/src/amd/vulkan/radv_shader.c | tee "$out/radv-depth-order.txt"

! cmp -s "$out/buffer-0.dxil" "$out/buffer-1.dxil"
for name in mesh buffer-0 buffer-1; do
  root=()
  if [[ "$name" == buffer-* ]]; then root=(--root-constant 0 0 0 4); fi
  dxil-build/dxil-spirv "$out/$name.dxil" --output "$out/$name.spv" --ssbo-uav --ssbo-srv --ssbo-scalar "${root[@]}"
  spirv-val --target-env vulkan1.3 "$out/$name.spv"
  spirv-dis "$out/$name.spv" -o "$out/$name.asm"
done
! grep -q 'OpExecutionMode .* EarlyFragmentTests' "$out/buffer-0.asm"
grep 'OpExecutionMode .* EarlyFragmentTests' "$out/buffer-1.asm"
! grep -q 'OpDecorate .* DescriptorSet' "$out/mesh.asm"
for arm in 0 1; do
  python3 tools/offline-aco/reflect-fragment-layout.py "$out/buffer-$arm.asm" > "$out/buffer-$arm.layout"
done
cmp "$out/buffer-0.layout" "$out/buffer-1.layout"
layout="$(cat "$out/buffer-0.layout")"
for target in navi31 gfx1201 gfx1200; do
  for arm in 0 1; do
    log="$out/buffer-$arm-$target.log"
    env ACO_DESCRIPTOR_LAYOUT="$layout" LD_PRELOAD="$shim" AMDGPU_GPU_ID="$target" VK_DRIVER_FILES="$out/icd.json" MESA_SHADER_CACHE_DISABLE=true RADV_DEBUG=shaders,shaderstats timeout 90 "$out/compile" "$out/mesh.spv" 4 32 "${target^^}" "$out/buffer-$arm.spv" 2>&1 | tee "$log"
    grep -qx ACO_COMPILE_ONLY_OK "$log"
  done
done
sha256sum "$out"/*.dxil "$out"/*.spv > "$out/input-sha256.txt"
python3 - "$out" <<'PY'
from pathlib import Path
import re,sys,json
out=Path(sys.argv[1]); rows=[]
for f in sorted(out.glob('buffer-*-*.log')):
    txt=f.read_text(errors='replace')
    groups=re.split(r'^ACO_EXECUTABLE (.+)$',txt,flags=re.M)
    for i in range(1,len(groups),2):
        if 'stages=0x10' not in groups[i]: continue
        stats=dict(re.findall(r'^ACO_STAT (.+?) = (.+)$',groups[i+1],re.M))
        assert stats
        rows.append(dict(case=f.stem,executable=groups[i],stats=stats))
assert len(rows)==6 and len({r['case'] for r in rows})==6
for row in rows: print('EARLY_ACO '+json.dumps(row))
(out/'early-stats.json').write_text(json.dumps(rows,indent=2))
PY
