#!/usr/bin/env bash
set -euo pipefail
out="$PWD/offline-export"
cc -O2 -Wall -Wextra -Werror tools/offline-aco/compile.c -lvulkan -o "$out/compile"
shim="$PWD/mesa-build/src/amd/drm-shim/libamdgpu_noop_drm_shim.so"
python3 - "$PWD/mesa-build/src/amd/vulkan/libvulkan_radeon.so" "$out/icd.json" <<'PY'
import json,sys
json.dump({"file_format_version":"1.0.0","ICD":{"library_path":sys.argv[1],"api_version":"1.3.0"}},open(sys.argv[2],"w"))
PY
new="$(dirname "$(find position-input/new -name 'wave32-*.dxil' -print -quit)")"
for count in 1 2 4 8; do
  for mode in 0 2 1; do
    stem="$out/wave32-$count-$mode"
    cp "$new/wave32-$count-$mode.dxil" "$stem.dxil"
    words="$(cat "$new/wave32-$count-$mode.words")"
    wave="$(cat "$new/wave32-$count-$mode.wave")"
    dxil-build/dxil-spirv "$stem.dxil" --root-constant 0 0 0 "$words" --output "$stem.spv"
    spirv-val --target-env vulkan1.3 "$stem.spv"
    spirv-dis "$stem.spv" -o "$stem.spvasm"
    push=$(python3 - "$stem.spvasm" "$stem.layout" <<'PY'
import runpy,sys
from pathlib import Path
reflect=runpy.run_path('tools/offline-aco/reflect-layout.py')['reflect']
found,push=reflect(sys.argv[1],32)
Path(sys.argv[2]).write_text(''.join(f'{s} {b} {t} {n} {f}\n' for (s,b),(t,n,f) in sorted(found.items())))
print((push+3)//4*4)
PY
)
    spirv-as --target-env vulkan1.3 "$stem.spvasm.mapped" -o "$stem.mapped.spv"
    spirv-val --target-env vulkan1.3 "$stem.mapped.spv"
    for target in navi31 gfx1201 gfx1200; do
      env ACO_LAYOUT="$stem.layout" ACO_PUSH_BYTES="$push" LD_PRELOAD="$shim" AMDGPU_GPU_ID="$target" VK_DRIVER_FILES="$out/icd.json" MESA_SHADER_CACHE_DISABLE=true RADV_DEBUG=shaders,shaderstats timeout 90 "$out/compile" "$stem.mapped.spv" "$words" "$wave" "${target^^}" 2>&1 | tee "$stem-$target-$wave.log"
      grep -qx ACO_COMPILE_ONLY_OK "$stem-$target-$wave.log"
    done
  done
done
sha256sum "$out"/*.dxil "$out"/*.spv > "$out/wave32-input-sha256.txt"
python3 - "$out" <<'PY'
from pathlib import Path
import re,sys,json
out=Path(sys.argv[1]); rows=[]
for f in sorted(out.glob('wave32-*-*-*-*.log')):
    txt=f.read_text(errors='replace')
    groups=re.split(r'^ACO_EXECUTABLE (.+)$',txt,flags=re.M)
    for i in range(1,len(groups),2):
        if 'stages=0x20' not in groups[i]: continue
        stats=dict(re.findall(r'^ACO_STAT (.+?) = (.+)$',groups[i+1],re.M))
        assert stats
        _,count,mode,target,wave=f.stem.split('-')
        assert f'wave={wave} ' in groups[i]
        rows.append(dict(count=count,mode=mode,target=target,requested_wave=wave,stats=stats))
assert len(rows)==36 and len({(r['count'],r['mode'],r['target']) for r in rows})==36
for r in rows: print('PRC_WAVE32_ACO '+json.dumps(r,separators=(',',':')))
(out/'wave32-stats.json').write_text(json.dumps(rows,indent=2))
PY
