$ErrorActionPreference = 'Stop'
$script = @'
set -euo pipefail
out="$(cygpath -u "$CI_ARTIFACT_DIR")"
mkdir -p "$out"
git init -q "$RUNNER_TEMP/lds-s4-affine-timing"
cd "$RUNNER_TEMP/lds-s4-affine-timing"
git fetch --depth=2 --no-tags https://github.com/tommiehansen/VIctory-xmem.git 4f88c31621fabed18fc95e0f3ea1434bfdfda969
git -c core.autocrlf=false checkout --detach FETCH_HEAD
test "$(git rev-parse HEAD)" = "4f88c31621fabed18fc95e0f3ea1434bfdfda969"
git rev-parse HEAD > "$out/candidate.source.txt"
test "$(git hash-object crates/victory-shader/src/emit/lower.rs)" = "659f5dd69a657a1bb46cb7851b2e4ea53388ad06"
test "$(git hash-object crates/victory-shader/src/emit/wave64_tests.rs)" = "125f9a581ab6b8c7e6b91e9caf687c4695096c1d"
test "$(git hash-object validation/dev2-s4-affine-proof.patch)" = "57d815db0b236a27a07f731d85c9d0b4655e49ba"
sha256sum validation/dev2-s4-affine-proof.patch > "$out/affine.patch.sha256"
git apply --check --unidiff-zero validation/dev2-s4-affine-proof.patch
git apply --unidiff-zero validation/dev2-s4-affine-proof.patch
git diff --check
git diff --stat
git diff --name-only | sort > "$out/affine.changed.txt"
test "$(wc -l < "$out/affine.changed.txt")" -eq 2
grep -Fx crates/victory-shader/src/emit/lower.rs "$out/affine.changed.txt"
grep -Fx crates/victory-shader/src/emit/wave64_tests.rs "$out/affine.changed.txt"
sha256sum crates/victory-shader/src/emit/{lower.rs,wave64_tests.rs,host.rs} > "$out/candidate.source.sha256"
rustc -Vv > "$out/toolchain.txt"
cargo test --locked --release -p victory-shader --lib --no-run --message-format=json-render-diagnostics > "$out/build.json"
exe="$(python -c 'import json,sys; xs=[x["executable"] for l in open(sys.argv[1]) if (x:=json.loads(l)).get("reason")=="compiler-artifact" and x.get("executable") and x.get("profile",{}).get("test") and x.get("target",{}).get("name")=="victory_shader"]; assert len(xs)==1,xs; print(xs[0])' "$out/build.json")"
cp "$exe" "$out/candidate.exe"
"$exe" --list | tr -d '\r' > "$out/test-list.txt"
name=emit::wave64_tests::dev2_s4_affine_exact
grep -Fx "$name: test" "$out/test-list.txt"
grep -Fx "emit::wave64_tests::dev2_s4_affine_timing: test" "$out/test-list.txt"
export VICTORY_WARP=1 VICTORY_D3D12_WARP=1
"$exe" --exact "$name" --nocapture --test-threads=1 2>&1 | tee "$out/lds.warp.log"
grep -F '1 passed; 0 failed' "$out/lds.warp.log"
grep -F 'DEV2_S4_AFFINE_CONTROL' "$out/lds.warp.log"
grep -E 'DEV2_S4_AFFINE_VALIDATION_ONLY variants=3 dispatches=0|DEV2_S4_AFFINE_EXACT variants=[1-9][0-9]* dispatches=[1-9][0-9]* words=[1-9][0-9]* max_wave=' "$out/lds.warp.log"
'@
& 'C:/Program Files/Git/bin/bash.exe' -lc $script
if ($LASTEXITCODE -ne 0) { throw "Affine LDS proof failed: $LASTEXITCODE" }
