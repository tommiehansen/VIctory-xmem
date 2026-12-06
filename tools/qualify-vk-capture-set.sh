#!/usr/bin/env bash
set -euo pipefail
# One exact SPIR-V, several independent private captures, never auto-install.
[[ $# -ge 4 && $# -le 18 ]] || { echo 'usage: qualify-vk-capture-set.sh mapped.spv new-dir capture1.vk-capture capture2.vk-capture [...]' >&2; exit 2; }
spv="$(realpath "$1")"
out="$(realpath -m "$2")"
shift 2
[[ ! -e "$out" && -d "$(dirname "$out")" ]]
declare -A seen
captures=()
for capture in "$@"; do
    manifest="$(realpath "$capture")"
    [[ -z "${seen[$manifest]+x}" ]]
    seen["$manifest"]=1
    captures+=("$manifest")
done
repo="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$repo"
tmp="$(mktemp -d "$(dirname "$out")/.vk-candidate.XXXXXX")"
trap 'rm -rf "$tmp"' EXIT
mkdir "$tmp/pack" "$tmp/pack/evidence"
key=''
primary=''
variants=0
n=0
for manifest in "${captures[@]}"; do
    n=$((n+1))
    candidate="$tmp/replay-$n"
    bash tools/qualify-vk-capture.sh "$manifest" "$spv" "$candidate"
    capture_key="$(sed -n '2p' "$manifest")"
    plan="$candidate/$capture_key.plan"
    if [[ -z "$key" ]]; then
        key="$capture_key"
        primary="$tmp/pack/$key.plan"
        cp "$plan" "$primary"
        cp "$candidate/$key.spv" "$tmp/pack/$key.spv"
        : > "$tmp/pack/$key.index"
    else
        [[ "$capture_key" == "$key" ]]
        cmp -s "$candidate/$key.spv" "$tmp/pack/$key.spv"
        cmp -s <(tail -n +6 "$primary" | awk '{print $1,$2}') <(tail -n +6 "$plan" | awk '{print $1,$2}')
        if ! cmp -s "$primary" "$plan"; then
            id="$(b3sum "$plan" | cut -c1-32)"
            dest="$tmp/pack/$key.$id.plan"
            if [[ -e "$dest" ]]; then
                cmp -s "$dest" "$plan"
            else
                variants=$((variants+1))
                [[ "$variants" -le 15 ]]
                cp "$plan" "$dest"
                printf '%s\n' "$id" >> "$tmp/pack/$key.index"
            fi
        fi
    fi
    cp "$candidate/replay.log" "$tmp/pack/evidence/$n.log"
    # retain local content identities, not the capture bytes
    b3sum "$manifest" "${manifest%.vk-capture}.dxil" "$spv" > "$tmp/pack/evidence/$n.hashes"
done
if [[ "$variants" == 0 ]]; then rm "$tmp/pack/$key.index"; fi
printf 'captures=%s variants=%s\nstatus=candidate_only\n' "$n" "$((variants+1))" > "$tmp/pack/evidence/status"
[[ ! -e "$out" ]]
mv -T --no-clobber "$tmp/pack" "$out"
[[ ! -e "$tmp/pack" ]]
echo "candidate only: $n independent capture paths, $((variants+1)) exact variants; review semantics and borrowed title lifetime before installation"
