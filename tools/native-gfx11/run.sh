#!/usr/bin/env bash
set -euo pipefail
out=$(realpath "$1")
export VK_ICD_FILENAMES="$2"
export MESA_SHADER_CACHE_DISABLE=true
for groups in 1 4 32 4096; do
  for enabled in 0 1 1 0 1 0 0 1; do
    log="$out/run-$groups-$enabled-$(date +%s%N).txt"
    VICTORY_NATIVE_GFX11_TEST=$enabled timeout 60 "$out/harness" "$out/reference.spv" 32 "$groups" 2>&1 | tee "$log"
    grep -Eq 'threads: 0 wrong' "$log"
    if [ "$enabled" = 1 ]; then
      grep -q VICTORY_NATIVE_GFX11_ACTIVE "$log"
    else
      if grep -q VICTORY_NATIVE_GFX11_ACTIVE "$log"; then exit 1; fi
    fi
  done
done
