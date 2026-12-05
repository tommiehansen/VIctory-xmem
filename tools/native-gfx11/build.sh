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
glslangValidator -V --target-env vulkan1.3 "$here/reference.comp" -o "$out/reference.spv"
spirv-val --target-env vulkan1.3 "$out/reference.spv"
cc -O2 -Wall "$here/harness.c" -lvulkan -o "$out/harness"
sha256sum "$out/"*.bin "$out/reference.spv"
