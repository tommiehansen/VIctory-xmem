#!/usr/bin/env bash
set -euo pipefail
out="$PWD/offline-export"
cc -O2 -Wall -Wextra -Werror tools/offline-aco/compile.c -lvulkan -o "$out/compile"
shim="$PWD/mesa-build/src/amd/drm-shim/libamdgpu_noop_drm_shim.so"
python3 - "$PWD/mesa-build/src/amd/vulkan/libvulkan_radeon.so" "$out/icd.json" <<'PY'
import json,sys
json.dump({"file_format_version":"1.0.0","ICD":{"library_path":sys.argv[1],"api_version":"1.3.0"}},open(sys.argv[2],"w"))
PY
for mode in legacy single small; do
  stem="$out/clamp-$mode"
  cp "position-input/new/$mode.spv" "$stem.spv"
  spirv-dis "$stem.spv" -o "$stem.spvasm"
  push=$(python3 - "$stem.spvasm" "$stem.layout" <<'PY'
import runpy,sys
from pathlib import Path
found,push=runpy.run_path('tools/offline-aco/reflect-layout.py')['reflect'](sys.argv[1],32)
Path(sys.argv[2]).write_text(''.join(f'{s} {b} {t} {n} {f}\n' for (s,b),(t,n,f) in sorted(found.items())))
print((push+3)//4*4)
PY
)
  spirv-as --target-env vulkan1.3 "$stem.spvasm.mapped" -o "$stem.mapped.spv"
  spirv-val --target-env vulkan1.3 "$stem.mapped.spv"
  for target in navi31 gfx1201 gfx1200; do
    for wave in 32 64; do
      env ACO_LAYOUT="$stem.layout" ACO_PUSH_BYTES="$push" LD_PRELOAD="$shim" AMDGPU_GPU_ID="$target" VK_DRIVER_FILES="$out/icd.json" MESA_SHADER_CACHE_DISABLE=true RADV_DEBUG=shaders,shaderstats timeout 90 "$out/compile" "$stem.mapped.spv" 6 "$wave" "${target^^}" 2>&1 | tee "$stem-$target-$wave.log"
      grep -qx ACO_COMPILE_ONLY_OK "$stem-$target-$wave.log"
    done
  done
done
python3 - "$out" <<'PY'
from pathlib import Path
import re,sys,json
rows=[]
for f in sorted(Path(sys.argv[1]).glob('clamp-*-*-*.log')):
    txt=f.read_text(errors='replace')
    groups=re.split(r'^ACO_EXECUTABLE (.+)$',txt,flags=re.M)
    for i in range(1,len(groups),2):
        if 'stages=0x20' not in groups[i]: continue
        stats=dict(re.findall(r'^ACO_STAT (.+?) = (.+)$',groups[i+1],re.M))
        assert stats
        _,mode,target,wave=f.stem.split('-')
        rows.append(dict(mode=mode,target=target,requested_wave=wave,stats=stats))
assert len(rows)==18
for r in rows: print('CONSUMER_CLAMP_ACO '+json.dumps(r,separators=(',',':')))
Path(sys.argv[1],'clamp-stats.json').write_text(json.dumps(rows,indent=2))
PY
