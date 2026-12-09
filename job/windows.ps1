$ErrorActionPreference = 'Stop'
$script = @'
set -euo pipefail
out="$(cygpath -u "$CI_ARTIFACT_DIR")"
mkdir -p "$out/dxil-fixtures"
git init -q "$RUNNER_TEMP/dev-914-direct-family-qual"
cd "$RUNNER_TEMP/dev-914-direct-family-qual"
rustc -Vv > "$out/toolchain.txt"
export VICTORY_D3D12_WARP=1 VICTORY_WARP=1 B914_COPIES=2
for arm in A B; do
    pin=dfd1499c3a9c9dd1da1eb5a3be3387ecd0853ded
    [[ "$arm" != B ]] || pin=24e02710581ecb232962c3e38155dcd8c41d4aca
    git fetch --depth=1 --no-tags https://github.com/tommiehansen/VIctory-xmem.git "$pin"
    git checkout --detach FETCH_HEAD
    test "$(git rev-parse HEAD)" = "$pin"
    printf '%s\n' "$pin" > "$out/$arm.source.txt"
    sha256sum crates/victory-gpu/src/{pipeline.rs,pipeline/make.rs,pipeline/known.rs,pipeline/host.rs} > "$out/$arm.source.sha256"
    cargo test --locked --release -p victory-gpu --lib --no-run --message-format=json-render-diagnostics > "$out/$arm.build.json"
    exe="$(python -c 'import json,sys; xs=[x["executable"] for l in open(sys.argv[1]) if (x:=json.loads(l)).get("reason")=="compiler-artifact" and x.get("executable") and x.get("profile",{}).get("test") and x.get("target",{}).get("name")=="victory_gpu"]; assert len(xs)==1,xs; print(xs[0])' "$out/$arm.build.json")"
    cp "$exe" "$out/$arm.exe"
    "$out/$arm.exe" --list | tr -d '\r' > "$out/$arm.test-list.txt"
    name=pipeline::host::tests::b914_direct_family_pressure_exact
    grep -Fx "$name: test" "$out/$arm.test-list.txt"
    unset B914_EXPORT_DIR B914_DXIL_DIR
    if [[ "$arm" == A ]]; then
        export B914_EXPORT_DIR="$(cygpath -w "$out/dxil-fixtures")"
    else
        export B914_DXIL_DIR="$(cygpath -w "$out/dxil-fixtures")"
    fi
    "$out/$arm.exe" --exact "$name" --ignored --nocapture --test-threads=1 2>&1 | tee "$out/$arm.windows.log"
    grep -F 'B914_EXACT_READBACKS count=232' "$out/$arm.windows.log"
    grep -F 'B914_COMPLETE' "$out/$arm.windows.log"
    grep -F '1 passed; 0 failed' "$out/$arm.windows.log"
done
"$out/B.exe" pipeline::make::tests::sample_family_ --nocapture --test-threads=1 2>&1 | tee "$out/B.family.log"
grep -F '2 passed; 0 failed' "$out/B.family.log"
for name in b9_uniform_sample_mask_rendered_candidate b9_nonuniform_sample_mask_selector_exact; do
    "$out/B.exe" --exact "pipeline::host::tests::$name" --ignored --nocapture --test-threads=1 2>&1 | tee "$out/$name.log"
    grep -F '1 passed; 0 failed' "$out/$name.log"
done
test "$(grep -c 'B9_UNIFORM_EXACT samples=' "$out/b9_uniform_sample_mask_rendered_candidate.log")" -eq 60
test "$(grep -c 'B9_DIRECT_REPLAY_EXACT samples=' "$out/b9_nonuniform_sample_mask_selector_exact.log")" -eq 392
test "$(find "$out/dxil-fixtures" -type f -name '*.dxil' | wc -l)" -eq 3
(cd "$out/dxil-fixtures" && sha256sum *.dxil) > "$out/dxil-fixtures.sha256"
(cd "$out" && sha256sum A.exe B.exe) > "$out/executable.sha256"
echo B914_PRODUCTION_WINDOWS_EXACT
'@
& 'C:/Program Files/Git/bin/bash.exe' -lc $script
if ($LASTEXITCODE -ne 0) { throw "914 family qualification export failed: $LASTEXITCODE" }
