$ErrorActionPreference = 'Stop'
$PSNativeCommandUseErrorActionPreference = $true
$env:CARGO_INCREMENTAL = '0'
Write-Host "HWRT_WINDOWS_BUILD_ROOT=$env:RUNNER_TEMP\hwrt-dxr-source; RUSTC_WRAPPER=$env:RUSTC_WRAPPER"
$root = Join-Path $env:RUNNER_TEMP 'hwrt-dxr-source'
$payload = $env:CI_ARTIFACT_DIR
New-Item -ItemType Directory -Force $root,$payload | Out-Null
git init -q $root
git -C $root config core.autocrlf false
git -C $root fetch --no-tags --depth=1 https://github.com/tommiehansen/VIctory-xmem.git 4589d0c110b042a1bfd9fee26179c190fd9f9c3a
git -C $root checkout --detach FETCH_HEAD
if ((git -C $root rev-parse HEAD).Trim() -ne '4589d0c110b042a1bfd9fee26179c190fd9f9c3a') { throw 'source mismatch' }
if ((git -C $root hash-object crates/victory-gpu/src/hwrt/wave_bench.rs).Trim() -ne '961ddfb6e47f52c94bfbf466e8c1ceec68eabd97') { throw 'fixture mismatch' }
if ((git -C $root hash-object crates/victory-gpu/src/hwrt.rs).Trim() -ne '53a8a7d6a1061ee0f9674ce4f572d9012dedf9ed') { throw 'production source mismatch' }
if ((git -C $root hash-object crates/victory-gpu/src/host.rs).Trim() -ne 'c69acb2cd4a80352f27377f633f7faa1bdec2053') { throw 'host fixture source mismatch' }
rustup toolchain install stable --profile minimal
Push-Location $root
try {
    $rows = @(cargo +stable test --locked --release -p victory-gpu --features diagnostics --lib --no-run --message-format=json)
    $targets = @($rows | ForEach-Object { $_ | ConvertFrom-Json } | Where-Object { $_.reason -eq 'compiler-artifact' -and $_.profile.test -and $_.executable } | ForEach-Object { $_.executable })
    if ($targets.Count -ne 1) { throw "expected exactly one test binary: $($targets.Count)" }
    Copy-Item $targets[0] (Join-Path $payload 'gpu-tests.exe')
    $list = @(& (Join-Path $payload 'gpu-tests.exe') --list)
    if (-not ($list -contains 'hwrt::wave_bench::wave_graph_production_exact: test')) { throw 'production oracle missing' }
    $list | Set-Content -Encoding utf8 (Join-Path $payload 'tests.txt')
    $env:VICTORY_D3D12_WARP = '1'
    & (Join-Path $payload 'gpu-tests.exe') hwrt:: --test-threads=1
    cargo +stable test --locked --release -p victory-hle --lib xboxbvh -- --test-threads=1
    $dxc = Get-ChildItem 'C:\Program Files (x86)\Windows Kits\10\bin' -Directory | Sort-Object Name -Descending | ForEach-Object { Join-Path $_.FullName 'x64\dxc.exe' } | Where-Object { Test-Path $_ } | Select-Object -First 1
    if (-not $dxc) { throw 'SDK DXC missing' }
    $sdk = Split-Path $dxc
    foreach ($name in @('dxc.exe','dxcompiler.dll','dxil.dll')) { Copy-Item (Join-Path $sdk $name) (Join-Path $payload $name) }
    $hash = (Get-FileHash (Join-Path $payload 'gpu-tests.exe') -Algorithm SHA256).Hash.ToLowerInvariant()
    @("source=4589d0c110b042a1bfd9fee26179c190fd9f9c3a","fixture=961ddfb6e47f52c94bfbf466e8c1ceec68eabd97","sha256=$hash","dxc=$sdk") | Set-Content -Encoding utf8 (Join-Path $payload 'source.txt')
} finally { Pop-Location }
