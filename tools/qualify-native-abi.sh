#!/usr/bin/env bash
# Run only on a real AMD GPU with the project's patched RADV and legal game.
set -euo pipefail
root=$(cd "$(dirname "$0")/.." && pwd)
cd "$root"
res=${1:-1920x1080}
profile=${2:-release}
minutes=${3:-5}
case "$res" in 1920x1080|2560x1440) ;; *) exit 2;; esac
case "$profile" in release|diag) ;; *) exit 2;; esac
[[ "$minutes" =~ ^[0-9]+$ ]] && (( minutes >= 2 && minutes <= 240 )) || exit 2
git diff --quiet HEAD -- && git diff --cached --quiet || { echo "tracked checkout is dirty"; exit 1; }
rev=$(git rev-parse HEAD)
# Build this exact checkout; do not silently reuse a different executable.
PROFILE="$profile" ./build.sh
exe="$root/target/x86_64-pc-windows-msvc/$profile/victory.exe"
test -f "$exe"
test -f deps/mesa-inst/share/vulkan/icd.d/radeon_icd.x86_64.json
id=$(date -u +%Y%m%dT%H%M%SZ)-${rev:0:12}-$profile
out="$root/local/native-qualification/$id"
mkdir -p "$(dirname "$out")"
mkdir "$out"
{
  echo "revision=$rev"
  echo "profile=$profile"
  echo "requested_resolution=$res"
  echo "minutes=$minutes"
  sha256sum "$exe"
  uname -srmo
  lspci -nn | grep -Ei 'VGA|3D controller' || true
  git -C deps/mesa rev-parse HEAD
  git -C deps/vkd3d rev-parse HEAD
  sha256sum patches/mesa*.patch patches/vkd3d*.patch
} > "$out/provenance.txt"
case "$profile" in
  release) order=(legacy uncached cached cached uncached legacy); trace=0;;
  diag) order=(legacy uncached cached); trace=1;;
esac
for i in "${!order[@]}"; do
  arm=${order[$i]}
  native=1; cache=1
  case "$arm" in legacy) native=0; cache=0;; uncached) cache=0;; esac
  # Each arm starts from a separate empty cache and executes the same
  # route twice: cold first, then variant-specific warm measurement.
  cache_root="$out/cache-$i"
  mkdir -p "$cache_root"/{victory,mesa,vkd3d}
  printf -v win_cache 'Z:%s' "${cache_root//\//\\}"
  cache_args=("VICTORY_CACHE_DIR=$win_cache\\victory"
    "MESA_SHADER_CACHE_DIR=$cache_root/mesa" "VKD3D_SHADER_CACHE_PATH=$cache_root/vkd3d")
  for phase in cold warm; do
  label="$id-$i-$arm-$phase"
  log="$out/$i-$arm-$phase.log"
  echo "Starting $label"
  EXE="$exe" ./run.sh play "${cache_args[@]}" VICTORY_BENCH=rt VICTORY_BENCH_ROUTE=downtown \
    VICTORY_BENCH_MINUTES="$minutes" VICTORY_BENCH_NATIVE_RES="$res" \
    VICTORY_BENCH_NATIVE_LABEL="$label" VICTORY_RECORD_RANGES=1 \
    VICTORY_NATIVE_RAW_SRV="$native" VICTORY_NATIVE_ABI_CACHE="$cache" \
    VICTORY_NATIVE_ABI_PROFILE="$trace" VICTORY_LOG=info \
    LSFGVK_PROFILE= LSFG_PROCESS= > "$log" 2>&1
  folder="$root/local/native-qualification/$label"
  stats="$folder/bench_stats.txt"
  test -s "$stats"
  grep -q '^route=downtown$' "$stats"
  grep -q '^route_status=ran$' "$stats"
  grep -q "^width=${res%x*}$" "$stats"
  grep -q "^height=${res#*x}$" "$stats"
  grep -q 'unified memory: title graphics memory is the card driver' "$log"
  if grep -q 'resolution: not patched' "$log"; then echo "resolution patch failed: $log"; exit 1; fi
  if (( trace )) && (( native )); then
    grep -q 'native_dispatch_recorded' "$log" || { echo "no native recording activation: $log"; exit 1; }
  fi
  cp "$stats" "$out/$i-$arm-$phase.stats"
  if [ -f "$folder/screenshot.png" ]; then cp "$folder/screenshot.png" "$out/$i-$arm-$phase.png"; fi
  done
done
echo "Evidence saved locally: $out"
echo "Check actual internal resolution, visual equivalence and GPU execution before qualification."
