$ErrorActionPreference = 'Stop'
$PSNativeCommandUseErrorActionPreference = $true
$env:CARGO_INCREMENTAL = '0'
$root = Join-Path $env:RUNNER_TEMP 'hwrt-dxr-source'
$payload = $env:CI_ARTIFACT_DIR
New-Item -ItemType Directory -Force $root,$payload | Out-Null
git init -q $root
git -C $root config core.autocrlf false
git -C $root fetch --no-tags --depth=1 https://github.com/tommiehansen/VIctory-xmem.git 1fbb9370c5f36f5456bb1d1889094784b09301fc
git -C $root checkout --detach FETCH_HEAD
if ((git -C $root rev-parse HEAD).Trim() -ne '1fbb9370c5f36f5456bb1d1889094784b09301fc') { throw 'source mismatch' }
if ((git -C $root hash-object crates/victory-gpu/src/hwrt/foundation_bench.rs).Trim() -ne '1c1f84e9f3f806560529c8ffe955f0ff6fdcba96') { throw 'fixture mismatch' }
if ((git -C $root hash-object crates/victory-gpu/src/hwrt.rs).Trim() -ne '23652bd3ce035d3208a1caf7e5a65a0da4355a16') { throw 'production source mismatch' }
rustup toolchain install stable --profile minimal
Push-Location $root
try {
    $rows = @(cargo +stable test --locked --release -p victory-gpu --features diagnostics --lib --no-run --message-format=json)
    $targets = @($rows | ForEach-Object { $_ | ConvertFrom-Json } | Where-Object { $_.reason -eq 'compiler-artifact' -and $_.profile.test -and $_.executable } | ForEach-Object { $_.executable })
    if ($targets.Count -ne 1) { throw "expected exactly one test binary: $($targets.Count)" }
    Copy-Item $targets[0] (Join-Path $payload 'gpu-tests.exe')
    $list = @(& (Join-Path $payload 'gpu-tests.exe') --list)
    if (-not ($list -contains 'hwrt::foundation_bench::foundation_graph_production_exact: test')) { throw 'production oracle missing' }
    $list | Set-Content -Encoding utf8 (Join-Path $payload 'tests.txt')
    $dxc = Get-ChildItem 'C:\Program Files (x86)\Windows Kits\10\bin' -Directory | Sort-Object Name -Descending | ForEach-Object { Join-Path $_.FullName 'x64\dxc.exe' } | Where-Object { Test-Path $_ } | Select-Object -First 1
    if (-not $dxc) { throw 'SDK DXC missing' }
    $sdk = Split-Path $dxc
    foreach ($name in @('dxc.exe','dxcompiler.dll','dxil.dll')) { Copy-Item (Join-Path $sdk $name) (Join-Path $payload $name) }
    if (-not ($list -contains 'hwrt::foundation_bench::foundation_manager_disabled_exact: test')) { throw 'disabled oracle missing' }
    $rows = @(cargo +stable test --locked --release -p victory-shader --features host --lib --no-run --message-format=json)
    $targets = @($rows | ForEach-Object { $_ | ConvertFrom-Json } | Where-Object { $_.reason -eq 'compiler-artifact' -and $_.profile.test -and $_.executable } | ForEach-Object { $_.executable })
    if ($targets.Count -ne 1) { throw 'expected one shader executable' }
    Copy-Item $targets[0] (Join-Path $payload 'shader-tests.exe')
    $list = @(& (Join-Path $payload 'shader-tests.exe') --list)
    if (-not ($list -contains 'emit::rayquery_tests::a_ray_query_program_validates_and_makes_a_pipeline_on_amd: test')) { throw 'emitted ray-query oracle missing' }
    $env:VICTORY_D3D12_WARP = '1'
    $env:VICTORY_HW_RT = '0'
    & (Join-Path $payload 'gpu-tests.exe') hwrt::foundation_bench::foundation_manager_disabled_exact --exact --ignored --nocapture --test-threads=1
    Remove-Item Env:VICTORY_HW_RT
    cargo +stable test --locked --release -p victory-gpu --lib hwrt -- --test-threads=1
    cargo +stable test --locked --release -p victory-hle --lib xboxbvh -- --test-threads=1
    & (Join-Path $payload 'shader-tests.exe') rayquery --test-threads=1
    & (Join-Path $payload 'shader-tests.exe') natural_loop_prefilter_bench --ignored --nocapture --test-threads=1 | Tee-Object (Join-Path $payload 'natural.log')
    & (Join-Path $payload 'shader-tests.exe') dominator_chain_bench --ignored --nocapture --test-threads=1 | Tee-Object (Join-Path $payload 'dominator.log')
    python (Join-Path $PSScriptRoot 'foundation-gates.py') $payload
    $hash = (Get-FileHash (Join-Path $payload 'gpu-tests.exe') -Algorithm SHA256).Hash.ToLowerInvariant()
    $shaderhash = (Get-FileHash (Join-Path $payload 'shader-tests.exe') -Algorithm SHA256).Hash.ToLowerInvariant()
    @("source=1fbb9370c5f36f5456bb1d1889094784b09301fc","fixture=1c1f84e9f3f806560529c8ffe955f0ff6fdcba96","sha256=$hash","shader_sha256=$shaderhash","dxc=$sdk") | Set-Content -Encoding utf8 (Join-Path $payload 'source.txt')
} finally { Pop-Location }
