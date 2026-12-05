#!/usr/bin/env bash
set -euxo pipefail
here=$(cd "$(dirname "$0")" && pwd)
out=$1
mkdir -p "$out"
out=$(realpath "$out")
LLVM_MC=${LLVM_MC:-llvm-mc}
LLVM_OBJCOPY=${LLVM_OBJCOPY:-llvm-objcopy}
LLVM_OBJDUMP=${LLVM_OBJDUMP:-llvm-objdump}
for target in gfx1100 gfx1101; do
  "$LLVM_MC" -triple=amdgcn -mcpu="$target" -mattr=+wavefrontsize32 -filetype=obj "$here/kernel.s" -o "$out/$target.o"
  "$LLVM_OBJCOPY" -O binary --only-section=.text "$out/$target.o" "$out/$target.bin"
  "$LLVM_OBJDUMP" -d --mcpu="$target" --mattr=+wavefrontsize32 "$out/$target.o" > "$out/$target.dis"
  cat "$out/$target.dis"
  grep -Eq 'buffer_load_(dword|b32)' "$out/$target.dis"
  grep -Eq 'buffer_store_(dword|b32)' "$out/$target.dis"
  grep -q s_endpgm "$out/$target.dis"
done
python3 - "$out/gfx1100.bin" "$out/gfx1101.bin" <<'PY'
import pathlib, sys
if pathlib.Path(sys.argv[1]).read_bytes() != pathlib.Path(sys.argv[2]).read_bytes():
    raise SystemExit("GFX1100/GFX1101 machine code differs")
PY
# Assemble separate binaries for the real GFX12 user-SGPR ABI variants.
# No runtime opcode fabrication; unrecognized arguments use normal ACO.
for target in gfx1200 gfx1201; do
  for mode in inline indirect; do
    for lo in $(seq 0 15); do
      if [ "$mode" = indirect ] && [ $((lo % 2)) -ne 0 ]; then continue; fi
      if [ "$lo" = 15 ]; then continue; fi
      indirect=0
      if [ "$mode" = indirect ]; then indirect=1; fi
      name="$target-$mode-$lo"
      sed -e "s/INPUT_LO/$lo/g" -e "s/INPUT_HI/$((lo+1))/g" -e "s/INDIRECT_PUSH/$indirect/g" "$here/kernel-gfx12.s" > "$out/$name.s"
      "$LLVM_MC" -triple=amdgcn -mcpu="$target" -mattr=+wavefrontsize32 -filetype=obj "$out/$name.s" -o "$out/$name.o"
      "$LLVM_OBJCOPY" -O binary --only-section=.text "$out/$name.o" "$out/$name.bin"
      "$LLVM_OBJDUMP" -d --mcpu="$target" --mattr=+wavefrontsize32 "$out/$name.o" > "$out/$name.dis"
      grep -q ttmp9 "$out/$name.dis"
      grep -q s_wait_kmcnt "$out/$name.dis"
      grep -q s_wait_loadcnt "$out/$name.dis"
      grep -q s_wait_storecnt "$out/$name.dis"
      grep -q buffer_load_b32 "$out/$name.dis"
      grep -q buffer_store_b32 "$out/$name.dis"
    done
  done
done
python3 - "$out" <<'PY'
from pathlib import Path
import sys
out = Path(sys.argv[1])
a = sorted(out.glob("gfx1200-*.bin"))
assert len(a) == 23
for p in a:
    q = out / p.name.replace("gfx1200", "gfx1201")
    assert p.read_bytes() == q.read_bytes(), p.name
print("GFX12_ABI_ASSEMBLED variants=23 targets=2")
PY
glslangValidator -V --target-env vulkan1.3 "$here/reference.comp" -o "$out/reference.spv"
spirv-val --target-env vulkan1.3 "$out/reference.spv"
cc -O2 -Wall "$here/harness.c" -lvulkan -o "$out/harness"
sha256sum "$out/"*.bin "$out/reference.spv"
