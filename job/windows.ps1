$ErrorActionPreference = 'Stop'
$PSNativeCommandUseErrorActionPreference = $true
$script = @'
set -euo pipefail
out="$(cygpath -u "$CI_ARTIFACT_DIR")"
mkdir -p "$out"
export CARGO_TARGET_DIR="$(cygpath -u "${CARGO_TARGET_DIR:-$RUNNER_TEMP/sgm-snapshot-target}")"
pin=9f03bf6752719e89e7811c608ea7285a122ce00a
dir="$(cygpath -u "$RUNNER_TEMP")/sgm-snapshot-source"
git init -q "$dir"
git -C "$dir" config core.autocrlf false
git -C "$dir" fetch --no-tags --depth=1 https://github.com/tommiehansen/VIctory-xmem.git "$pin"
git -C "$dir" checkout --detach FETCH_HEAD
test "$(git -C "$dir" rev-parse HEAD)" = "$pin"
test "$(git -C "$dir" hash-object crates/victory-gpu/src/host.rs)" = ad6634e6471212634e4cafbc0410c8d1b2177461
test "$(git -C "$dir" hash-object crates/victory-gpu/src/host/event_snapshot.rs)" = 032b90a975d177894445613b2ef1547a3d5c9dea
test "$(git -C "$dir" hash-object crates/victory-gpu/src/list.rs)" = e09fe3ae13128111123c48dc8df98a69b683b50f
test "$(git -C "$dir" hash-object crates/victory-gpu/src/host/send.rs)" = 2efa1ddf5f7edce0763cbd2bc872736f0e40116f
(cd "$dir"; git rev-parse HEAD | tr -d '\r' > "$out/source.txt"; sha256sum crates/victory-gpu/src/host.rs crates/victory-gpu/src/list.rs crates/victory-gpu/src/host/event_snapshot.rs crates/victory-gpu/src/host/send.rs > "$out/source.sha256"; rustc -Vv > "$out/toolchain.txt")
status=0
(cd "$dir"; cargo test --locked --release -p victory-gpu --features diagnostics --lib --no-run --message-format=json > "$out/build.json") || status=$?
python -c 'import json,sys; [print(x.get("message",{}).get("rendered") or "") for l in open(sys.argv[1],encoding="utf-8") if (x:=json.loads(l)).get("reason")=="compiler-message"]' "$out/build.json"
test "$status" -eq 0
exe="$(python -c 'import json,sys; xs=[x["executable"] for l in open(sys.argv[1]) if (x:=json.loads(l)).get("reason")=="compiler-artifact" and x.get("executable") and x.get("profile",{}).get("test") and x.get("target",{}).get("name")=="victory_gpu"]; assert len(xs)==1,xs; print(xs[0])' "$out/build.json")"
cp "$exe" "$out/gpu-tests.exe"
"$out/gpu-tests.exe" --list > "$out/tests.txt"
grep -Fx 'host::event_snapshot::tests::snapshot_charge_is_bounded_and_released: test' "$out/tests.txt"
grep -Fx 'host::event_snapshot::tests::immutable_snapshots_survive_recording_and_completion: test' "$out/tests.txt"
"$out/gpu-tests.exe" --exact host::event_snapshot::tests::snapshot_charge_is_bounded_and_released --nocapture --test-threads=1 2>&1 | tee "$out/budget.log"
grep -F '1 passed; 0 failed' "$out/budget.log"
export VICTORY_D3D12_WARP=1
"$out/gpu-tests.exe" --exact host::event_snapshot::tests::immutable_snapshots_survive_recording_and_completion --ignored --nocapture --test-threads=1 2>&1 | tee "$out/warp.log"
grep -F '1 passed; 0 failed' "$out/warp.log"
sha256sum "$out/gpu-tests.exe" | awk '{print $1}' > "$out/exe.sha256"
for name in snapshot_completion_rejects_removed_device_sentinel discarded_snapshot_recordings_release_ownership snapshot_retained_until_delayed_queue_and_replay_complete snapshot_retained_until_engine_flight_finishes snapshot_retained_until_detached_flight_recycled; do
    grep -Fx "host::event_snapshot::tests::$name: test" "$out/tests.txt"
    flags=()
    if [ "$name" != snapshot_completion_rejects_removed_device_sentinel ]; then flags+=(--ignored); fi
    "$out/gpu-tests.exe" --exact "host::event_snapshot::tests::$name" "${flags[@]}" --nocapture --test-threads=1 2>&1 | tee "$out/$name.log"
    grep -F '1 passed; 0 failed' "$out/$name.log"
done

grep -Fx 'host::relay_tests::flights_land_in_the_order_they_were_sent: test' "$out/tests.txt"
"$out/gpu-tests.exe" --exact host::relay_tests::flights_land_in_the_order_they_were_sent --nocapture --test-threads=1 2>&1 | tee "$out/relay-order.log"
grep -F '1 passed; 0 failed' "$out/relay-order.log"

unset SGM_SNAPSHOT_BENCH
grep -Fx 'host::event_snapshot::tests::pooled_snapshot_replay_exact: test' "$out/tests.txt"
"$out/gpu-tests.exe" --exact host::event_snapshot::tests::pooled_snapshot_replay_exact --ignored --nocapture --test-threads=1 2>&1 | tee "$out/pooled-replay.log"
grep -F '1 passed; 0 failed' "$out/pooled-replay.log"
test "$(grep -c 'SGM_SNAPSHOT_REPLAY .*exact=1' "$out/pooled-replay.log")" -eq 60

for name in pooled_immutable_snapshots_survive_recording_and_completion pooled_discarded_snapshot_recordings_release_ownership pooled_snapshot_retained_until_delayed_queue_and_replay_complete pooled_snapshot_retained_until_engine_flight_finishes pooled_snapshot_retained_until_detached_flight_recycled pooled_snapshot_capacity_and_tail_exact; do
  grep -Fx "host::event_snapshot::tests::$name: test" "$out/tests.txt"
  "$out/gpu-tests.exe" --exact "host::event_snapshot::tests::$name" --ignored --nocapture --test-threads=1 2>&1 | tee "$out/$name.log"
  grep -F '1 passed; 0 failed' "$out/$name.log"
done


grep -Fx 'host::send::tests::exact_and_ordinary_pool_reuse_preserve_trim_and_budget: test' "$out/tests.txt"
"$out/gpu-tests.exe" --exact host::send::tests::exact_and_ordinary_pool_reuse_preserve_trim_and_budget --nocapture --test-threads=1 2>&1 | tee "$out/mixed-pool.log"
grep -F '1 passed; 0 failed' "$out/mixed-pool.log"
grep -Fx 'host::event_snapshot::tests::pooled_snapshot_mixed_budget_exact: test' "$out/tests.txt"
"$out/gpu-tests.exe" --exact host::event_snapshot::tests::pooled_snapshot_mixed_budget_exact --ignored --nocapture --test-threads=1 2>&1 | tee "$out/mixed-budget.log"
grep -F '1 passed; 0 failed' "$out/mixed-budget.log"
test "$(grep -c 'SGM_POOL_BUDGET .*exact=1' "$out/mixed-budget.log")" -eq 3


grep -Fx 'host::event_snapshot::tests::pooled_snapshot_concurrent_budget_exact: test' "$out/tests.txt"
"$out/gpu-tests.exe" --exact host::event_snapshot::tests::pooled_snapshot_concurrent_budget_exact --ignored --nocapture --test-threads=1 2>&1 | tee "$out/concurrent-budget.log"
grep -F '1 passed; 0 failed' "$out/concurrent-budget.log"
test "$(grep -c 'SGM_POOL_CONCURRENT .*workers=8 active_peak=67108864 .*exact=1' "$out/concurrent-budget.log")" -eq 3

grep -Fx 'host::event_snapshot::tests::production_card_plan_delayed_generations_exact: test' "$out/tests.txt"
"$out/gpu-tests.exe" --exact host::event_snapshot::tests::production_card_plan_delayed_generations_exact --ignored --nocapture --test-threads=1 2>&1 | tee "$out/cardplan.log"
grep -F '1 passed; 0 failed' "$out/cardplan.log"
tr -d '\r' < "$out/cardplan.log" | grep -Fx 'test host::event_snapshot::tests::production_card_plan_delayed_generations_exact ... SGM_CORE_CARDPLAN_EXACT generations=2 bytes=131072 sparse_ranges=2 owned=1 delayed=1'

for mode in raw_fallback allocation_failure; do
    name="host::event_snapshot::tests::production_card_plan_${mode}_exact"
    grep -Fx "$name: test" "$out/tests.txt"
    "$out/gpu-tests.exe" --exact "$name" --ignored --nocapture --test-threads=1 2>&1 | tee "$out/cardplan-$mode.log"
    grep -F '1 passed; 0 failed' "$out/cardplan-$mode.log"
    if [[ "$mode" == raw_fallback ]]; then marker='SGM_CORE_CARDPLAN_FALLBACK_EXACT generations=2 bytes=131072 raw=true allocation_failure=false owned=true waited=true'; else marker='SGM_CORE_CARDPLAN_FALLBACK_EXACT generations=2 bytes=131072 raw=false allocation_failure=true owned=false waited=true'; fi
    tr -d '\r' < "$out/cardplan-$mode.log" | grep -Fx "test $name ... $marker"
done
'@
& 'C:/Program Files/Git/bin/bash.exe' -lc $script
if ($LASTEXITCODE -ne 0) { throw "Windows export failed: $LASTEXITCODE" }
