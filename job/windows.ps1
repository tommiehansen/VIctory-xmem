$ErrorActionPreference = 'Stop'
$script = @'
set -euo pipefail
out="$(cygpath -u "$CI_ARTIFACT_DIR")"
mkdir -p "$out"
git init -q "$RUNNER_TEMP/b38-readlane-timing"
cd "$RUNNER_TEMP/b38-readlane-timing"
git fetch --depth=2 --no-tags https://github.com/tommiehansen/VIctory-xmem.git ffbc9f2c24ba3502c4a60234fcb4a1176c15e0d3
git checkout --detach FETCH_HEAD
test "$(git rev-parse HEAD)" = "ffbc9f2c24ba3502c4a60234fcb4a1176c15e0d3"
git rev-parse HEAD > "$out/candidate.source.txt"
sha256sum crates/victory-shader/src/emit/{lower.rs,wave64_tests.rs,host.rs} > "$out/candidate.source.sha256"
rustc -Vv > "$out/toolchain.txt"
cargo test --locked --release -p victory-shader --lib --no-run --message-format=json-render-diagnostics > "$out/build.json"
exe="$(python -c 'import json,sys; xs=[x["executable"] for l in open(sys.argv[1]) if (x:=json.loads(l)).get("reason")=="compiler-artifact" and x.get("executable") and x.get("profile",{}).get("test") and x.get("target",{}).get("name")=="victory_shader"]; assert len(xs)==1,xs; print(xs[0])' "$out/build.json")"
cp "$exe" "$out/candidate.exe"
"$exe" --list | tr -d '\r' > "$out/test-list.txt"
name=emit::wave64_tests::dev2_b38_prebranch_readlane
grep -Fx "$name: test" "$out/test-list.txt"
export VICTORY_WARP=1 VICTORY_D3D12_WARP=1
"$exe" --exact "$name" --ignored --nocapture --test-threads=1 2>&1 | tee "$out/lds.warp.log"
grep -F '1 passed; 0 failed' "$out/lds.warp.log"
grep -E 'DEV2_B38_VALIDATION_ONLY admitted=1 refused=3 dispatches=0|DEV2_B38_PILOT_EXACT admitted=1 refused=3 dispatches=24 words=6144' "$out/lds.warp.log"
name=emit::wave64_tests::dev2_b38_prebranch_readlane_timing
grep -Fx "$name: test" "$out/test-list.txt"
"$exe" --exact "$name" --ignored --nocapture --test-threads=1 2>&1 | tee "$out/timing.warp.log"
grep -F '1 passed; 0 failed' "$out/timing.warp.log"
grep -E 'DEV2_B38_TIMING_VALIDATION_ONLY variants=2 dispatches=0|DEV2_B38_TIMING_COMPLETE cases=8 blocks=64 samples=512 full_readbacks=544' "$out/timing.warp.log"
'@
& 'C:/Program Files/Git/bin/bash.exe' -lc $script
if ($LASTEXITCODE -ne 0) { throw "Closed LDS exact execution failed: $LASTEXITCODE" }
