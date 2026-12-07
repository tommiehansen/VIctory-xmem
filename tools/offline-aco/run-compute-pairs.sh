#!/usr/bin/env bash
set -euo pipefail
out="$PWD/offline-export"
cc -O2 -Wall -Wextra -Werror tools/offline-aco/compile.c -lvulkan -o "$out/compile"
shim="$PWD/mesa-build/src/amd/drm-shim/libamdgpu_noop_drm_shim.so"
python3 - "$PWD/mesa-build/src/amd/vulkan/libvulkan_radeon.so" "$out/icd.json" <<'PY'
import json,sys
json.dump({"file_format_version":"1.0.0","ICD":{"library_path":sys.argv[1],"api_version":"1.3.0"}},open(sys.argv[2],"w"))
PY
# New variable-exponent material-like chain. Fixed-exponent pairs already qualified.
words=5
for literal in range; do
  if cmp -s "$out/fp16-$literal-0.dxil" "$out/fp16-$literal-1.dxil"; then
    echo "IDENTICAL_DXIL $literal" >&2
    exit 1
  fi
  for arm in 0 1; do
    stem="$out/fp16-$literal-$arm"
    dxil-build/dxil-spirv "$stem.dxil" --output "$stem.spv" --root-constant 0 0 0 "$words" --ssbo-uav --ssbo-srv --ssbo-scalar --subgroup-size 32 32
    spirv-val --target-env vulkan1.3 "$stem.spv"
    spirv-dis "$stem.spv" -o "$stem.spv.asm"
    python3 tools/offline-aco/reflect-descriptor-layout.py "$stem.spv.asm" > "$stem.layout"
  done
  cmp "$out/fp16-$literal-0.layout" "$out/fp16-$literal-1.layout"
  layout="$(cat "$out/fp16-$literal-0.layout")"
  printf 'ACO_DESCRIPTOR_LAYOUT %s\n' "$layout"
  for arm in 0 1; do
    stem="$out/fp16-$literal-$arm"
    for target in navi31 gfx1201 gfx1200; do
      log="$stem-$target.log"
      env ACO_DESCRIPTOR_LAYOUT="$layout" LD_PRELOAD="$shim" AMDGPU_GPU_ID="$target" VK_DRIVER_FILES="$out/icd.json" MESA_SHADER_CACHE_DISABLE=true RADV_DEBUG=shaders,shaderstats timeout 90 "$out/compile" "$stem.spv" "$words" 32 "${target^^}" 2>&1 | tee "$log"
      grep -qx ACO_COMPILE_ONLY_OK "$log"
    done
  done
done
sha256sum "$out"/*.dxil "$out"/*.spv > "$out/compute-input-sha256.txt"
python3 - "$out" <<'PY'
from pathlib import Path
import re,sys,json
out=Path(sys.argv[1]); rows=[]
for f in sorted(out.glob('fp16-*-*-*.log')):
    txt=f.read_text(errors='replace')
    stats=dict(re.findall(r'^ACO_STAT (.+?) = (.+)$',txt,re.M))
    rows.append({'case':f.stem, 'compile_ok':'ACO_COMPILE_ONLY_OK' in txt, 'stats':stats})
(out/'compute-pairs.json').write_text(json.dumps(rows,indent=2))
for row in rows: print('COMPUTE_ACO '+json.dumps(row))
assert len(rows)==6 and all(row['compile_ok'] and row['stats'] for row in rows)
PY
python3 - "$out/compute-pairs.json" <<'PY'
import json,sys
rows={r["case"]:r["stats"] for r in json.load(open(sys.argv[1]))}
for target in ["navi31","gfx1200","gfx1201"]:
    a,b=(rows[f"fp16-range-{i}-{target}"] for i in [0,1])
    print("FP16_RANGE_PAIR",target,a,b)
PY
