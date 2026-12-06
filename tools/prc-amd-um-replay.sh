#!/usr/bin/env bash
# Run only on an AMD-backed D3D12/Vulkan host with real title UM support.
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"
pin=5b32841b94939339ef7061a141b9e8819092fb76
git diff --quiet "$pin" -- crates Cargo.toml Cargo.lock || { echo "replay source differs from qualified pin" >&2; exit 1; }
logdir="${1:-prc-amd-um-results}"
mkdir -p "$logdir"
cargo test --locked --release -p victory-gpu --lib full_texture_overwrite_chain_exact --no-run
: > "$logdir/paired.log"
for block in {0..8}; do
  for mode in $((block % 2)) $((1 - block % 2)); do
    log="$logdir/block-${block}-mode-${mode}.log"
    PRC_TEXTURE_CHAIN_BLOCK="$block" PRC_TRY_TEXTURE_UM=1 PRC_REQUIRE_DIRECT_TEXTURE_CHAIN=1 \
    VICTORY_D3D12_WARP=0 VICTORY_TEXTURE_FULL_OVERWRITE="$mode" \
    VICTORY_TEXTURE_DIRECT_SOURCE="$mode" VICTORY_TEXTURE_DIRECT_READBACK="$mode" \
    VICTORY_TEXTURE_GPU_OWNER_SKIP="$mode" VICTORY_TEXTURE_PARTIAL_GPU_OWNER="$mode" \
      cargo test --locked --release -p victory-gpu --lib full_texture_overwrite_chain_exact -- --nocapture --test-threads=1 2>&1 | tee "$log"
    # Both arms must have actual coverage and placement; no synthetic admission.
    if [[ "$mode" == 1 ]]; then
      grep -Eq 'PRC_TEXTURE_ACTIVATION source_covered=true destination_covered=true source_placed=true destination_placed=true source_hits=[1-9][0-9]* destination_hits=[1-9][0-9]* guest_exact=1024' "$log"
    else
      grep -q 'PRC_TEXTURE_ACTIVATION source_covered=true destination_covered=true source_placed=true destination_placed=true source_hits=0 destination_hits=0 guest_exact=1024' "$log"
    fi
    grep 'PRC_TEXTURE_CHAIN block=' "$log" >> "$logdir/paired.log"
  done
done
test "$(wc -l < "$logdir/paired.log")" -eq 18
# block 0 is warm-up; report nonoverlapping replay intervals separately from title FPS
awk '/PRC_TEXTURE_CHAIN block=/ {
  for(i=1;i<=NF;i++){split($i,v,"="); if(v[1]=="block") b=v[2]; if(v[1]=="enabled") m=v[2]; if(v[1]=="record_us") r=v[2]; if(v[1]=="translate_us") t=v[2]; if(v[1]=="submit_us") s=v[2]; if(v[1]=="readback_us") q=v[2]}
  if(b>0){ key=b SUBSEP m; record[key]=r; translate[key]=t; submit[key]=s; readback[key]=q }
}
END {
  print "block,record_delta_us,translate_delta_us,submit_delta_us,readback_delta_us,replay_delta_us"
  for(b=1;b<=8;b++){a=b SUBSEP "false"; c=b SUBSEP "true"; if(!(a in record)||!(c in record)) exit 1;
    r=record[c]-record[a]; t=translate[c]-translate[a]; s=submit[c]-submit[a]; q=readback[c]-readback[a];
    printf "%d,%.3f,%.3f,%.3f,%.3f,%.3f\n",b,r,t,s,q,r+t+s+q
  }
}' "$logdir/paired.log" | tee "$logdir/paired-deltas.csv"
