$ErrorActionPreference = 'Stop'
$PSNativeCommandUseErrorActionPreference = $true
$script = @'
set -euo pipefail
out="$(cygpath -u "$CI_ARTIFACT_DIR")"
mkdir -p "$out"
export CARGO_TARGET_DIR="$(cygpath -u "${CARGO_TARGET_DIR:-$RUNNER_TEMP/sgm-snapshot-target}")"
pin=a0b70dbaed846f1cdabe0c45672ab48b07449182
dir="$(cygpath -u "$RUNNER_TEMP")/sgm-snapshot-source"
git init -q "$dir"
git -C "$dir" config core.autocrlf false
git -C "$dir" fetch --no-tags --depth=1 https://github.com/tommiehansen/VIctory-xmem.git "$pin"
git -C "$dir" checkout --detach FETCH_HEAD
test "$(git -C "$dir" rev-parse HEAD)" = "$pin"
test "$(git -C "$dir" hash-object crates/victory-gpu/src/host.rs)" = 55dcc897a3ed5140a23f40dcf847bdf4d9d42d0b
test "$(git -C "$dir" hash-object crates/victory-gpu/src/host/event_snapshot.rs)" = 0df7cc79f63993530e5733dffb0385ec362f5194
(cd "$dir"; git rev-parse HEAD | tr -d '\r' > "$out/source.txt"; sha256sum crates/victory-gpu/src/host.rs crates/victory-gpu/src/host/event_snapshot.rs > "$out/source.sha256"; rustc -Vv > "$out/toolchain.txt")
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
for name in snapshot_completion_rejects_removed_device_sentinel discarded_snapshot_recordings_release_ownership snapshot_retained_until_delayed_queue_and_replay_complete; do
    grep -Fx "host::event_snapshot::tests::$name: test" "$out/tests.txt"
    flags=()
    if [ "$name" != snapshot_completion_rejects_removed_device_sentinel ]; then flags+=(--ignored); fi
    "$out/gpu-tests.exe" --exact "host::event_snapshot::tests::$name" "${flags[@]}" --nocapture --test-threads=1 2>&1 | tee "$out/$name.log"
    grep -F '1 passed; 0 failed' "$out/$name.log"
done

'@
& 'C:/Program Files/Git/bin/bash.exe' -lc $script
if ($LASTEXITCODE -ne 0) { throw "Windows export failed: $LASTEXITCODE" }
