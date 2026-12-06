#!/usr/bin/env bash
set -euo pipefail
out="$PWD/offline-export"
cc -O2 -Wall -Wextra -Werror tools/offline-aco/compile.c -lvulkan -o "$out/compile"
shim="$PWD/mesa-build/src/amd/drm-shim/libamdgpu_noop_drm_shim.so"
python3 - "$PWD/mesa-build/src/amd/vulkan/libvulkan_radeon.so" "$out/icd.json" <<'PY'
import json,sys
json.dump({"file_format_version":"1.0.0","ICD":{"library_path":sys.argv[1],"api_version":"1.3.0"}},open(sys.argv[2],"w"))
PY
new="$(dirname "$(find position-input/new -name 'abi-*.dxil' -print -quit)")"
families=("$@")
if (( ${#families[@]} == 0 )); then families=(abi abi-structured abi-wide2 abi-wide3 abi-wide4); fi
expected=0
modes=(0 1)
if [[ "${PRC_BVH_ISOLATE:-0}" == 1 ]]; then modes=(0 1 2 3); fi
for family in "${families[@]}"; do
if [[ "$family" == abi-wide* ]]; then offsets=(0 12 16);
elif [[ "$family" == abi-cbv || "$family" == abi-dynamic-cbv ]]; then offsets=(0 4 12 16);
elif [[ "$family" == abi-visibility ]]; then offsets=(8 12 16);
elif [[ "$family" == abi-visibility-pressure ]]; then offsets=(20 24 28);
elif [[ "$family" == abi-texture-pair || "$family" == abi-dynamic-texture ]]; then offsets=(0);
elif [[ "$family" == abi-dynamic-raw* ]]; then offsets=(0 4 12 16);
else offsets=(0 4 8); fi
expected=$((expected + ${#offsets[@]} * ${#modes[@]} * 6))
for offset in "${offsets[@]}"; do
  for mode in "${modes[@]}"; do
    stem="$out/$family-$offset-$mode"
    cp "$new/$family-$offset-$mode.dxil" "$stem.dxil"
    words="$(cat "$new/$family-$offset-$mode.words")"
    test "$words" -gt 0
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
      for wave in 32 64; do
        env ACO_LAYOUT="$stem.layout" ACO_PUSH_BYTES="$push" LD_PRELOAD="$shim" AMDGPU_GPU_ID="$target" VK_DRIVER_FILES="$out/icd.json" MESA_SHADER_CACHE_DISABLE=true RADV_DEBUG=shaders,shaderstats timeout 90 "$out/compile" "$stem.mapped.spv" "$words" "$wave" "${target^^}" 2>&1 | tee "$stem-$target-$wave.log"
        grep -qx ACO_COMPILE_ONLY_OK "$stem-$target-$wave.log"
      done
    done
  done
  for mode in "${modes[@]:1}"; do
    if cmp -s "$out/$family-$offset-0.dxil" "$out/$family-$offset-$mode.dxil"; then
      echo "PRC_BVH_IDENTICAL family=$family offset=$offset mode=$mode"
      test "${PRC_BVH_ISOLATE:-0}" = 1 || test "${PRC_ABI_FLAG_QUALIFY:-0}" = 1
    fi
  done
done
done
sha256sum "$out"/*.dxil "$out"/*.spv > "$out/abi-input-sha256.txt"
python3 - "$out" "$expected" <<'PY'
from pathlib import Path
import re,sys,json
out=Path(sys.argv[1]); rows=[]
expected=int(sys.argv[2])
for f in sorted(out.glob('abi-*-*-*-*.log')):
    txt=f.read_text(errors='replace')
    groups=re.split(r'^ACO_EXECUTABLE (.+)$',txt,flags=re.M)
    for i in range(1,len(groups),2):
        if 'stages=0x20' not in groups[i]: continue
        stats=dict(re.findall(r'^ACO_STAT (.+?) = (.+)$',groups[i+1],re.M))
        assert stats
        family,offset,mode,target,wave=f.stem.rsplit('-',4)
        assert f'wave={wave} ' in groups[i]
        rows.append(dict(family=family,offset=offset,mode=mode,target=target,requested_wave=wave,stats=stats))
assert len(rows)==expected and len({(r['family'],r['offset'],r['mode'],r['target'],r['requested_wave']) for r in rows})==expected
for r in rows: print('RESOURCE_ABI_ACO '+json.dumps(r,separators=(',',':')))
(out/'resource-abi-stats.json').write_text(json.dumps(rows,indent=2))
print('RESOURCE_ABI_COMPILE_ONLY',len(rows))
PY
