#!/usr/bin/env bash
set -euo pipefail
out="$PWD/offline-export"
cc -O2 -Wall -Wextra -Werror tools/offline-aco/compile.c -lvulkan -o "$out/compile"
shim="$PWD/mesa-build/src/amd/drm-shim/libamdgpu_noop_drm_shim.so"
python3 - "$PWD/mesa-build/src/amd/vulkan/libvulkan_radeon.so" "$out/icd.json" <<'PY'
import json,sys
json.dump({"file_format_version":"1.0.0","ICD":{"library_path":sys.argv[1],"api_version":"1.3.0"}},open(sys.argv[2],"w"))
PY
old="$(dirname "$(find position-input/old -name pixel.dxil -print -quit)")"
new="$(dirname "$(find position-input/new -name pixel.dxil -print -quit)")"
cmp "$old/pixel.dxil" "$new/pixel.dxil"
cp "$new/pixel.dxil" "$out/pixel.dxil"
for case in shared edge culled invalid; do
  for guest in 32 64; do
    stem="$case-w$guest"
    cmp "$old/$stem-0.dxil" "$new/$stem-0.dxil"
    cp "$new/$stem-0.dxil" "$out/$stem-base.dxil"
    cp "$old/$stem-1.dxil" "$out/$stem-lds.dxil"
    cp "$new/$stem-1.dxil" "$out/$stem-wave.dxil"
    ! cmp -s "$out/$stem-lds.dxil" "$out/$stem-wave.dxil"
  done
done
for dxil in "$out"/*.dxil; do
  dxil-build/dxil-spirv "$dxil" --output "${dxil%.dxil}.spv"
  spirv-val --target-env vulkan1.3 "${dxil%.dxil}.spv"
  spirv-dis "${dxil%.dxil}.spv" -o "${dxil%.dxil}.spvasm"
done
sha256sum "$out"/*.dxil "$out"/*.spv > "$out/position-input-sha256.txt"
for case in shared edge culled invalid; do
  for guest in 32 64; do
    for target in navi31 gfx1201 gfx1200; do
      for wave in 32 64; do
        for mode in base lds wave; do
          stem="$out/$case-w$guest-$mode"
          env LD_PRELOAD="$shim" AMDGPU_GPU_ID="$target" VK_DRIVER_FILES="$out/icd.json" MESA_SHADER_CACHE_DISABLE=true RADV_DEBUG=shaders,shaderstats timeout 90 "$out/compile" "$stem.spv" 0 "$wave" "${target^^}" "$out/pixel.spv" 2>&1 | tee "$stem-$target-$wave.log"
          grep -qx ACO_COMPILE_ONLY_OK "$stem-$target-$wave.log"
        done
      done
    done
  done
done
python3 - "$out" <<'PY'
from pathlib import Path
import re,sys,json
out=Path(sys.argv[1]); rows=[]
for f in sorted(out.glob('*-w*-*-*-*.log')):
    txt=f.read_text(errors='replace')
    groups=re.split(r'^ACO_EXECUTABLE (.+)$',txt,flags=re.M)
    for i in range(1,len(groups),2):
        if 'stages=0x80' not in groups[i]: continue
        stats=dict(re.findall(r'^ACO_STAT (.+?) = (.+)$',groups[i+1],re.M))
        assert stats
        case,guest,mode,target,wave=f.stem.split('-')
        rows.append(dict(case=case,guest=guest,mode=mode,target=target,requested_wave=wave,executable=groups[i],stats=stats))
assert len(rows)==144,len(rows)
(out/'position-first-stats.json').write_text(json.dumps(rows,indent=2))
print('POSITION_FIRST_ACO_COMPILE_ONLY',len(rows))
PY
