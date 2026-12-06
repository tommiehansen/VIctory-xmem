#!/usr/bin/env bash
set -euo pipefail
out="$PWD/offline-export"
cc -O2 -Wall -Wextra -Werror tools/offline-aco/compile.c -lvulkan -o "$out/compile"
shim="$PWD/mesa-build/src/amd/drm-shim/libamdgpu_noop_drm_shim.so"
python3 - "$PWD/mesa-build/src/amd/vulkan/libvulkan_radeon.so" "$out/icd.json" <<'PY'
import json,sys
json.dump({"file_format_version":"1.0.0","ICD":{"library_path":sys.argv[1],"api_version":"1.3.0"}},open(sys.argv[2],"w"))
PY
new="$(dirname "$(find position-input/new -name texture-pixel.dxil -print -quit)")"
cp "$new/texture-pixel.dxil" "$out/pixel.dxil"
for case in visible culled; do
  for guest in 32 64; do
    stem="$case-w$guest"
    for mode in 0 1 2; do
      cp "$new/texture-$stem-$mode.dxil" "$out/$stem-$mode.dxil"
    done
    ! cmp -s "$out/$stem-0.dxil" "$out/$stem-1.dxil"
    ! cmp -s "$out/$stem-1.dxil" "$out/$stem-2.dxil"
  done
done
for dxil in "$out"/*.dxil; do
  dxil-build/dxil-spirv "$dxil" --output "${dxil%.dxil}.spv"
  spirv-val --target-env vulkan1.3 "${dxil%.dxil}.spv"
  spirv-dis "${dxil%.dxil}.spv" -o "${dxil%.dxil}.spvasm"
done
sha256sum "$out"/*.dxil "$out"/*.spv > "$out/position-input-sha256.txt"
for case in visible culled; do
  for guest in 32 64; do
    for target in navi31 gfx1201 gfx1200; do
      for wave in 32 64; do
        for mode in 0 1 2; do
          stem="$out/$case-w$guest-$mode"
          layout="$stem.layout"
          push=$(python3 tools/offline-aco/reflect-layout.py "$stem.spvasm" "$out/pixel.spvasm" "$layout")
          spirv-as --target-env vulkan1.3 "$stem.spvasm.mapped" -o "$stem.mapped.spv"
          spirv-as --target-env vulkan1.3 "$out/pixel.spvasm.mapped" -o "$out/pixel.mapped.spv"
          spirv-val --target-env vulkan1.3 "$stem.mapped.spv"
          spirv-val --target-env vulkan1.3 "$out/pixel.mapped.spv"
          if ! env ACO_LAYOUT="$layout" ACO_PUSH_BYTES="$push" LD_PRELOAD="$shim" AMDGPU_GPU_ID="$target" VK_DRIVER_FILES="$out/icd.json" MESA_SHADER_CACHE_DISABLE=true RADV_DEBUG=shaders,shaderstats timeout 90 "$out/compile" "$stem.mapped.spv" 0 "$wave" "${target^^}" "$out/pixel.mapped.spv" 2>&1 | tee "$stem-$target-$wave.log"; then
            command -v gdb || dnf install -y gdb
            timeout 120 gdb -batch -ex "set environment ACO_LAYOUT $layout" -ex "set environment ACO_PUSH_BYTES $push" -ex "set environment LD_PRELOAD $shim" -ex "set environment AMDGPU_GPU_ID $target" -ex "set environment VK_DRIVER_FILES $out/icd.json" -ex "set environment MESA_SHADER_CACHE_DISABLE true" -ex run -ex "thread apply all bt full" --args "$out/compile" "$stem.mapped.spv" 0 "$wave" "${target^^}" "$out/pixel.mapped.spv" > "$stem-$target-$wave.backtrace.txt" 2>&1 || true
            exit 1
          fi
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
assert len(rows)==72,len(rows)
assert len({(r['case'],r['guest'],r['mode'],r['target'],r['requested_wave']) for r in rows})==72
for r in rows:
    assert f"wave={r['requested_wave']} " in r['executable'],r
    print('TEXTURE_ACO '+json.dumps(r,separators=(',',':')))
(out/'position-first-stats.json').write_text(json.dumps(rows,indent=2))
assert {(r['case'],r['guest'],r['mode'],r['target'],r['requested_wave']) for r in rows} == {(c,g,m,t,w) for c in ('visible','culled') for g in ('w32','w64') for m in ('0','1','2') for t in ('navi31','gfx1201','gfx1200') for w in ('32','64')}
print('POSITION_FIRST_TEXTURE_ACO_COMPILE_ONLY',len(rows))
PY
