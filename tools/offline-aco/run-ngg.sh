#!/usr/bin/env bash
set -euo pipefail
out="$PWD/offline-export"
cc -O2 -Wall -Wextra -Werror tools/offline-aco/compile.c -lvulkan -o "$out/compile"
shim="$PWD/mesa-build/src/amd/drm-shim/libamdgpu_noop_drm_shim.so"
python3 - "$PWD/mesa-build/src/amd/vulkan/libvulkan_radeon.so" "$out/icd.json" <<'PY'
import json,sys
json.dump({"file_format_version":"1.0.0","ICD":{"library_path":sys.argv[1],"api_version":"1.3.0"}},open(sys.argv[2],"w"))
PY
for dxil in "$out"/*.dxil; do
  dxil-build/dxil-spirv "$dxil" --output "${dxil%.dxil}.spv"
  spirv-val --target-env vulkan1.3 "${dxil%.dxil}.spv"
  spirv-dis "${dxil%.dxil}.spv" -o "${dxil%.dxil}.spvasm"
done
sha256sum "$out"/*.dxil "$out"/*.spv > "$out/mesh-input-sha256.txt"
for case in plain edge cull constant-add lane-add masked-exec two-guest-waves; do
  ! cmp -s "$out/$case-0.dxil" "$out/$case-1.dxil"
  for target in navi31 gfx1201 gfx1200; do
    for wave in 32 64; do
      for mode in 0 1; do
        stem="$out/$case-$mode"
        env LD_PRELOAD="$shim" AMDGPU_GPU_ID="$target" VK_DRIVER_FILES="$out/icd.json" MESA_SHADER_CACHE_DISABLE=true RADV_DEBUG=shaders,shaderstats timeout 90 "$out/compile" "$stem.spv" 0 "$wave" "${target^^}" "$out/pixel.spv" 2>&1 | tee "$stem-$target-$wave.log"
        grep -qx ACO_COMPILE_ONLY_OK "$stem-$target-$wave.log"
      done
    done
  done
done
python3 - "$out" <<'PY'
from pathlib import Path
import re,sys,json
out=Path(sys.argv[1]); rows=[]
for f in sorted(out.glob('*-[0-9]-*-*.log')):
    txt=f.read_text(errors='replace')
    groups=re.split(r'^ACO_EXECUTABLE (.+)$',txt,flags=re.M)
    for i in range(1,len(groups),2):
        if 'stages=0x80' not in groups[i]: continue
        stats=dict(re.findall(r'^ACO_STAT (.+?) = (.+)$',groups[i+1],re.M))
        assert stats
        rows.append({'case':f.stem, 'executable':groups[i], 'stats':stats})
assert len(rows)==84, len(rows)
(out/'mesh-lane-count-stats.json').write_text(json.dumps(rows,indent=2))
print('MESH_LANE_COUNT_STATS '+json.dumps(rows))
pairs={}
for row in rows:
    case,mode,target,wave=row['case'].rsplit('-',3)
    pairs.setdefault((case,target,wave),{})[mode]=row['stats']
assert len(pairs)==42 and all(set(p)=={'0','1'} for p in pairs.values())
with (out/'mesh-lane-pairs.md').open('w') as f:
    f.write('| Case | Target | Requested host wave | Instructions off/on | VGPRs off/on | Spills off/on |\n|---|---|---:|---|---|---|\n')
    for (case,target,wave),p in sorted(pairs.items()):
        def stat(mode, needle):
            return next((v for k,v in p[mode].items() if needle.lower() in k.lower()),'unavailable')
        f.write(f"| {case} | {target} | {wave} | {stat('0','instructions')} / {stat('1','instructions')} | {stat('0','VGPR')} / {stat('1','VGPR')} | {stat('0','spilled VGPR')} / {stat('1','spilled VGPR')} |\n")
PY
