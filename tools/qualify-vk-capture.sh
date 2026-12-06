#!/usr/bin/env bash
set -euo pipefail
[[ $# == 3 ]] || { echo 'usage: qualify-vk-capture.sh manifest mapped.spv new-candidate-dir' >&2; exit 2; }
manifest="$(realpath "$1")"
spv="$(realpath "$2")"
out="$3"
[[ ! -e "$out" ]]
dxil="${manifest%.vk-capture}.dxil"
[[ -s "$dxil" && -s "$spv" ]]
read -r magic < "$manifest"
[[ "$magic" == victory-vk-capture-v1 ]]
key="$(sed -n '2p' "$manifest")"
[[ "$key" =~ ^[0-9a-f]{64}$ && "$(b3sum "$dxil" | cut -d' ' -f1)" == "$key" ]]
spirv-val --target-env vulkan1.1 "$spv"
export VICTORY_VK_COMPUTE=1 VICTORY_VK_CAPTURE_MANIFEST="$manifest" VICTORY_VK_CAPTURE_SPV="$spv"
log="$(mktemp)"
trap 'rm -f "$log"' EXIT
cargo test --locked -p victory-vk --features backend captured_raw_dispatch_exact -- --ignored --nocapture --test-threads=1 2>&1 | tee "$log"
[[ "$(grep -c 'VK_CAPTURE_EXACT replay=' "$log")" == 3 ]]
mkdir "$out"
{
    printf 'victory-vk-title-v1\n%s\n%s\n' "$key" "$(b3sum "$spv" | cut -d' ' -f1)"
    sed -n '3,4p' "$manifest"
    tail -n +5 "$manifest" | awk 'NF != 4 { exit 1 } { print $1, $2, $3 }'
} > "$out/$key.plan"
cp "$spv" "$out/$key.spv"
cp "$log" "$out/replay.log"
echo "candidate only; independent semantic and title lifetime review required"
