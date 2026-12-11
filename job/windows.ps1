$ErrorActionPreference = 'Stop'
$PSNativeCommandUseErrorActionPreference = $true
$script = @'
set -euo pipefail
out="$(cygpath -u "$CI_ARTIFACT_DIR")"
mkdir -p "$out"
export CARGO_TARGET_DIR="$(cygpath -u "${CARGO_TARGET_DIR:-$RUNNER_TEMP/sgm-snapshot-target}")"
pin=ead8993cd81f01d0e2d595a716abef8da4a185a7
dir="$(cygpath -u "$RUNNER_TEMP")/sgm-snapshot-source"
git init -q "$dir"
git -C "$dir" config core.autocrlf false
git -C "$dir" fetch --no-tags --depth=1 https://github.com/tommiehansen/VIctory-xmem.git "$pin"
git -C "$dir" checkout --detach FETCH_HEAD
test "$(git -C "$dir" rev-parse HEAD)" = "$pin"
test "$(git -C "$dir" hash-object crates/victory-gpu/src/host.rs)" = 9df701d5133630719c17edafa611aac12f2ca6e2
test "$(git -C "$dir" hash-object crates/victory-gpu/src/host/send.rs)" = e50b29bc5e735227972cfdb68a912d9711157dd6
test "$(git -C "$dir" hash-object crates/victory-gpu/src/host/core_tests.rs)" = 517130a7a7d8fd3cc731cbd2572666b7081a9911
(cd "$dir"; git rev-parse HEAD | tr -d '\r' > "$out/source.txt"; sha256sum crates/victory-gpu/src/host.rs crates/victory-gpu/src/host/send.rs crates/victory-gpu/src/host/core_tests.rs > "$out/source.sha256"; rustc -Vv > "$out/toolchain.txt")
status=0
(cd "$dir"; cargo test --locked --release -p victory-gpu --features diagnostics --lib --no-run --message-format=json > "$out/build.json") || status=$?
python -c 'import json,sys; [print(x.get("message",{}).get("rendered") or "") for l in open(sys.argv[1],encoding="utf-8") if (x:=json.loads(l)).get("reason")=="compiler-message"]' "$out/build.json"
test "$status" -eq 0
exe="$(python -c 'import json,sys; xs=[x["executable"] for l in open(sys.argv[1]) if (x:=json.loads(l)).get("reason")=="compiler-artifact" and x.get("executable") and x.get("profile",{}).get("test") and x.get("target",{}).get("name")=="victory_gpu"]; assert len(xs)==1,xs; print(xs[0])' "$out/build.json")"
cp "$exe" "$out/gpu-tests.exe"
"$out/gpu-tests.exe" --list > "$out/tests.txt"
export VICTORY_D3D12_WARP=1
for name in host::core_tests::completion_rejects_removed_device_sentinel host::relay_tests::flights_land_in_the_order_they_were_sent; do
    grep -Fx "$name: test" "$out/tests.txt"
    "$out/gpu-tests.exe" --exact "$name" --nocapture --test-threads=1 2>&1 | tee "$out/${name##*::}.log"
    grep -F '1 passed; 0 failed' "$out/${name##*::}.log"
done
for mode in delayed_generations raw_fallback allocation_failure; do
    name="host::core_tests::production_card_plan_${mode}_exact"
    grep -Fx "$name: test" "$out/tests.txt"
    "$out/gpu-tests.exe" --exact "$name" --ignored --nocapture --test-threads=1 2>&1 | tee "$out/cardplan-$mode.log"
    grep -F '1 passed; 0 failed' "$out/cardplan-$mode.log"
    case "$mode" in
      delayed_generations) marker='SGM_CORE_CARDPLAN_EXACT generations=2 bytes=131072 sparse_ranges=2 owned=1 delayed=1';;
      raw_fallback) marker='SGM_CORE_CARDPLAN_FALLBACK_EXACT generations=2 bytes=131072 raw=true allocation_failure=false owned=true waited=true';;
      allocation_failure) marker='SGM_CORE_CARDPLAN_FALLBACK_EXACT generations=2 bytes=131072 raw=false allocation_failure=true owned=false waited=true';;
    esac
    tr -d '\r' < "$out/cardplan-$mode.log" | grep -Fx "test $name ... $marker"
done
sha256sum "$out/gpu-tests.exe" | awk '{print $1}' > "$out/exe.sha256"
'@
& 'C:/Program Files/Git/bin/bash.exe' -lc $script
if ($LASTEXITCODE -ne 0) { throw "Windows export failed: $LASTEXITCODE" }
