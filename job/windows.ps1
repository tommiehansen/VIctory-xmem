$ErrorActionPreference = 'Stop'
$PSNativeCommandUseErrorActionPreference = $true
$env:CARGO_INCREMENTAL = '0'
$root = Join-Path $env:RUNNER_TEMP 'hwrt-dxr-source'
$payload = $env:CI_ARTIFACT_DIR
New-Item -ItemType Directory -Force $root,$payload | Out-Null
git init -q $root
git -C $root config core.autocrlf false
git -C $root fetch --no-tags --depth=1 https://github.com/tommiehansen/VIctory-xmem.git 22981f0a51c152dce9860e84cd80339c212eab34
git -C $root checkout --detach FETCH_HEAD
if ((git -C $root rev-parse HEAD).Trim() -ne '22981f0a51c152dce9860e84cd80339c212eab34') { throw 'source mismatch' }
if ((git -C $root hash-object crates/victory-gpu/src/hwrt/quant24_bench.rs).Trim() -ne '5cea7caad5ca4e018c356698b5e0bcc9a912446a') { throw 'fixture mismatch' }
if ((git -C $root hash-object crates/victory-gpu/src/hwrt.rs).Trim() -ne '8aafbc3a1d7056ccbcb47d4723d52d4074e1463b') { throw 'production source mismatch' }
if ((git -C $root hash-object crates/victory-gpu/src/hwrt/quant24_cpu.rs).Trim() -ne '0131c7c5a231989dccfe1b54dd1cd9f97ef36caf') { throw 'decoder source mismatch' }
rustup toolchain install stable --profile minimal
Push-Location $root
try {
    $rows = @(cargo +stable test --locked --release -p victory-gpu --features diagnostics --lib --no-run --message-format=json)
    $targets = @($rows | ForEach-Object { $_ | ConvertFrom-Json } | Where-Object { $_.reason -eq 'compiler-artifact' -and $_.profile.test -and $_.executable } | ForEach-Object { $_.executable })
    if ($targets.Count -ne 1) { throw "expected exactly one test binary: $($targets.Count)" }
    Copy-Item $targets[0] (Join-Path $payload 'gpu-tests.exe')
    $list = @(& (Join-Path $payload 'gpu-tests.exe') --list)
    if (-not ($list -contains 'hwrt::quant24_bench::quant24_production_blas_net: test')) { throw 'production oracle missing' }
    $list | Set-Content -Encoding utf8 (Join-Path $payload 'tests.txt')
    $env:VICTORY_D3D12_WARP = '1'
    & (Join-Path $payload 'gpu-tests.exe') hwrt:: --test-threads=1
    cargo +stable test --locked --release -p victory-hle --lib xboxbvh -- --test-threads=1
    $dxc = Get-ChildItem 'C:\Program Files (x86)\Windows Kits\10\bin' -Directory | Sort-Object Name -Descending | ForEach-Object { Join-Path $_.FullName 'x64\dxc.exe' } | Where-Object { Test-Path $_ } | Select-Object -First 1
    if (-not $dxc) { throw 'SDK DXC missing' }
    $sdk = Split-Path $dxc
    foreach ($name in @('dxc.exe','dxcompiler.dll','dxil.dll')) { Copy-Item (Join-Path $sdk $name) (Join-Path $payload $name) }
    $hash = (Get-FileHash (Join-Path $payload 'gpu-tests.exe') -Algorithm SHA256).Hash.ToLowerInvariant()
    @("source=22981f0a51c152dce9860e84cd80339c212eab34","fixture=5cea7caad5ca4e018c356698b5e0bcc9a912446a","sha256=$hash","dxc=$sdk") | Set-Content -Encoding utf8 (Join-Path $payload 'source.txt')
} finally { Pop-Location }
