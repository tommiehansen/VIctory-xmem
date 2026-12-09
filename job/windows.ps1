$ErrorActionPreference = 'Stop'
$script = @'
set -euo pipefail
out="$(cygpath -u "$CI_ARTIFACT_DIR")"
mkdir -p "$out"
git init -q "$RUNNER_TEMP/dev-914-pressure"
cd "$RUNNER_TEMP/dev-914-pressure"
git fetch --depth=1 --no-tags https://github.com/tommiehansen/VIctory-xmem.git 82f40aea72e93f364fb8fd235321e9f458481d3f
git checkout --detach FETCH_HEAD
test "$(git rev-parse HEAD)" = "82f40aea72e93f364fb8fd235321e9f458481d3f"
git rev-parse HEAD > "$out/candidate.source.txt"
sha256sum crates/victory-gpu/src/{draw.rs,pipeline.rs,pipeline/host.rs,pipeline/make.rs} crates/victory-shader/src/emit/{host.rs,lower.rs,mod.rs,shader.rs} > "$out/candidate.source.sha256"
rustc -Vv > "$out/toolchain.txt"
export VICTORY_D3D12_WARP=1 VICTORY_WARP=1
unset DEV2_858_NATIVE
mkdir -p "$out/dxil-fixtures"
export B914_EXPORT_DIR="$(cygpath -w "$out/dxil-fixtures")"
cargo test --locked --release -p victory-gpu --lib --no-run --message-format=json-render-diagnostics > "$out/victory-gpu.build.json"
exe="$(python -c 'import json,sys; xs=[x["executable"] for l in open(sys.argv[1]) if (x:=json.loads(l)).get("reason")=="compiler-artifact" and x.get("executable") and x.get("profile",{}).get("test") and x.get("target",{}).get("name")=="victory_gpu"]; assert len(xs)==1,xs; print(xs[0])' "$out/victory-gpu.build.json")"
cp "$exe" "$out/victory-gpu.exe"
"$out/victory-gpu.exe" --list | tr -d '\r' > "$out/victory-gpu.test-list.txt"
name=pipeline::host::tests::b914_pipeline_compile_pressure_exact
grep -Fx "$name: test" "$out/victory-gpu.test-list.txt"
export B914_COPIES=1 B914_SHARED=0
"$out/victory-gpu.exe" --exact "$name" --ignored --nocapture --test-threads=1 2>&1 | tee "$out/windows-exact.log"
grep -F 'B914_COMPLETE' "$out/windows-exact.log"
grep -F '1 passed; 0 failed' "$out/windows-exact.log"
test "$(find "$out/dxil-fixtures" -type f -name '*.dxil' | wc -l)" -eq 3
(cd "$out/dxil-fixtures" && sha256sum *.dxil) > "$out/dxil-fixtures.sha256"
(cd "$out" && sha256sum victory-gpu.exe) > "$out/executable.sha256"
echo B914_WINDOWS_EXACT
'@
& 'C:/Program Files/Git/bin/bash.exe' -lc $script
if ($LASTEXITCODE -ne 0) { throw "914 diagnostic export failed: $LASTEXITCODE" }
