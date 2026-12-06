#!/usr/bin/env bash
set -euo pipefail
out="$PWD/offline-export"
cc -O2 -Wall -Wextra -Werror tools/offline-aco/compile.c -lvulkan -o "$out/compile"
shim="$PWD/mesa-build/src/amd/drm-shim/libamdgpu_noop_drm_shim.so"
python3 - "$PWD/mesa-build/src/amd/vulkan/libvulkan_radeon.so" "$out/icd.json" <<'PY'
import json,sys
json.dump({"file_format_version":"1.0.0","ICD":{"library_path":sys.argv[1],"api_version":"1.3.0"}},open(sys.argv[2],"w"))
PY
for case in aligned cross missing; do
  for arm in off base vector scalar combined reuse all; do
    stem="$out/$case-$arm"
    words="$(cat "$stem.words")"
    test "$words" -gt 0
    for wave in 32 64; do
      dxil-build/dxil-spirv "$stem.dxil" --output "$stem-$wave.spv" --root-constant 0 0 0 "$words" --ssbo-uav --ssbo-srv --ssbo-scalar --subgroup-size "$wave" "$wave"
      spirv-val --target-env vulkan1.3 "$stem-$wave.spv"
      spirv-dis "$stem-$wave.spv" -o "$stem-$wave.spvasm"
      python3 tools/offline-aco/reflect-descriptor-layout.py "$stem-$wave.spvasm" > "$stem-$wave.layout"
    done
  done
  for wave in 32 64; do
    # Match pipeline layout across the two arms; an unused binding may disappear.
    layout="$(python3 - "$out/$case-off-$wave.layout" "$out/$case-base-$wave.layout" "$out/$case-vector-$wave.layout" "$out/$case-scalar-$wave.layout" "$out/$case-combined-$wave.layout" "$out/$case-reuse-$wave.layout" "$out/$case-all-$wave.layout" <<'PY'
import sys
entries={}
for path in sys.argv[1:]:
    for row in open(path).read().strip().split(','):
        s,b,k,n=map(int,row.split(':'))
        assert (s,b) not in entries or entries[s,b]==(k,n), (path,row)
        entries[s,b]=k,n
print(','.join(f'{s}:{b}:{k}:{n}' for (s,b),(k,n) in sorted(entries.items())))
PY
)"
    words="$(cat "$out/$case-base.words")"
    for arm in off base vector scalar combined reuse all; do test "$words" = "$(cat "$out/$case-$arm.words")"; done
    for target in navi31 gfx1201 gfx1200; do
      for arm in off base vector scalar combined reuse all; do
        stem="$out/$case-$arm"
        log="$stem-$target-$wave.log"
        env ACO_DESCRIPTOR_LAYOUT="$layout" LD_PRELOAD="$shim" AMDGPU_GPU_ID="$target" VK_DRIVER_FILES="$out/icd.json" MESA_SHADER_CACHE_DISABLE=true RADV_DEBUG=shaders,shaderstats timeout 90 "$out/compile" "$stem-$wave.spv" "$words" "$wave" "${target^^}" 2>&1 | tee "$log"
        grep -qx ACO_COMPILE_ONLY_OK "$log"
      done
    done
  done
done
sha256sum "$out"/*.dxil "$out"/*.spv > "$out/compute-input-sha256.txt"
python3 - "$out" <<'PY'
from pathlib import Path
import re,sys,json
out=Path(sys.argv[1]); rows=[]
for f in sorted(out.glob('*-*-*-*.log')):
    txt=f.read_text(errors='replace')
    stats=dict(re.findall(r'^ACO_STAT (.+?) = (.+)$',txt,re.M))
    rows.append({'case':f.stem, 'compile_ok':'ACO_COMPILE_ONLY_OK' in txt, 'stats':stats})
(out/'cluster351-pairs.json').write_text(json.dumps(rows,indent=2))
for row in rows: print('SHADER_FAMILY_ACO '+json.dumps(row))
assert len(rows)==126 and all(row['compile_ok'] and row['stats'] for row in rows)
PY
