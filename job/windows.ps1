$ErrorActionPreference = 'Stop'
$PSNativeCommandUseErrorActionPreference = $true
$env:CARGO_INCREMENTAL = '0'
$root = Join-Path $env:RUNNER_TEMP 'hwrt-integrated-source'
$payload = $env:CI_ARTIFACT_DIR
New-Item -ItemType Directory -Force $root,$payload | Out-Null
git init -q $root
git -C $root config core.autocrlf false
git -C $root fetch --no-tags --depth=1 https://github.com/tommiehansen/VIctory-xmem.git 85ed67919aaa8abd870578a7751f9476d391508a
git -C $root checkout --detach FETCH_HEAD
if ((git -C $root rev-parse HEAD).Trim() -ne '85ed67919aaa8abd870578a7751f9476d391508a') { throw 'source mismatch' }
if ((git -C $root hash-object crates/victory-gpu/src/hwrt.rs).Trim() -ne '88d9c630b346de734d3be459cf24eb9cf563977a') { throw 'source blob mismatch: 0' }
if ((git -C $root hash-object crates/victory-gpu/src/hwrt/integrated_blas_bench.rs).Trim() -ne 'a15ab3da769637368cd85bc9e574d950472cdff0') { throw 'source blob mismatch: 1' }
if ((git -C $root hash-object crates/victory-gpu/src/host.rs).Trim() -ne 'af0194d1319b788e6c56180548619d3f18bb26f6') { throw 'source blob mismatch: 2' }
rustup toolchain install stable --profile minimal
Push-Location $root
try {
    $rows = @(cargo +stable test --locked --release -p victory-gpu --features diagnostics --lib --no-run --message-format=json-render-diagnostics)
    $targets = @($rows | ForEach-Object { $_ | ConvertFrom-Json } | Where-Object { $_.reason -eq 'compiler-artifact' -and $_.profile.test -and $_.executable } | ForEach-Object { $_.executable })
    if ($targets.Count -ne 1) { throw "expected exactly one test binary: $($targets.Count)" }
    $exe = Join-Path $payload 'gpu-tests.exe'
    Copy-Item $targets[0] $exe
    $list = @(& $exe --list)
    if (-not ($list -contains 'hwrt::integrated_blas_bench::integrated_blas_production_exact: test')) { throw 'fixture missing' }
    $list | Set-Content -Encoding utf8 (Join-Path $payload 'tests.txt')
    $env:VICTORY_D3D12_WARP = '1'
    & $exe hwrt:: --test-threads=1
    $dxc = Get-ChildItem 'C:\Program Files (x86)\Windows Kits\10\bin' -Directory | Sort-Object Name -Descending | ForEach-Object { Join-Path $_.FullName 'x64\dxc.exe' } | Where-Object { Test-Path $_ } | Select-Object -First 1
    if (-not $dxc) { throw 'SDK DXC missing' }
    $sdk = Split-Path $dxc
    foreach ($name in @('dxc.exe','dxcompiler.dll','dxil.dll')) { Copy-Item (Join-Path $sdk $name) (Join-Path $payload $name) }
    $hash = (Get-FileHash $exe -Algorithm SHA256).Hash.ToLowerInvariant()
    @("source=85ed67919aaa8abd870578a7751f9476d391508a","production=85ed67919aaa8abd870578a7751f9476d391508a","fixture=a15ab3da769637368cd85bc9e574d950472cdff0","sha256=$hash") | Set-Content -Encoding utf8 (Join-Path $payload 'source.txt')
} finally { Pop-Location }
