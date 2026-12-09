$ErrorActionPreference = 'Stop'
$PSNativeCommandUseErrorActionPreference = $true
$env:CARGO_INCREMENTAL = '0'
$root = Join-Path $env:RUNNER_TEMP 'hwrt-dxr-source'
$payload = $env:CI_ARTIFACT_DIR
New-Item -ItemType Directory -Force $root,$payload | Out-Null
git init -q $root
git -C $root config core.autocrlf false
rustup toolchain install stable --profile minimal
$arms = @(
    @{ name='baseline'; source='57a0f847e6267152027b6819a4ac9f15fb154c64'; hwrt='ad27ab6de027aa39b40ad495a15f6ea815e65b8f' },
    @{ name='candidate'; source='3339e1e39733b649200682e278af4d49d334f338'; hwrt='8c636082a62030b235ed003ab62eabe68d58524d' }
)
$hashes = @{}
foreach ($arm in $arms) {
    git -C $root fetch --no-tags --depth=1 https://github.com/tommiehansen/VIctory-xmem.git $arm.source
    git -C $root checkout --detach FETCH_HEAD
    if ((git -C $root rev-parse HEAD).Trim() -ne $arm.source) { throw 'source mismatch' }
    if ((git -C $root hash-object crates/victory-gpu/src/hwrt.rs).Trim() -ne $arm.hwrt) { throw 'production source mismatch' }
    if ((git -C $root hash-object crates/victory-gpu/src/hwrt/duplicate_blas_bench.rs).Trim() -ne '899a316062f9376d611f2c9eb30de71a4def1866') { throw 'fixture mismatch' }
    if ((git -C $root hash-object crates/victory-gpu/src/host.rs).Trim() -ne 'c69acb2cd4a80352f27377f633f7faa1bdec2053') { throw 'host fixture mismatch' }
    Push-Location $root
    try {
        $rows = @(cargo +stable test --locked --release -p victory-gpu --features diagnostics --lib --no-run --message-format=json)
        $targets = @($rows | ForEach-Object { $_ | ConvertFrom-Json } | Where-Object { $_.reason -eq 'compiler-artifact' -and $_.profile.test -and $_.executable } | ForEach-Object { $_.executable })
        if ($targets.Count -ne 1) { throw "expected exactly one test binary: $($targets.Count)" }
        $exe = Join-Path $payload ($arm.name + '.exe')
        Copy-Item $targets[0] $exe
        $list = @(& $exe --list)
        if (-not ($list -contains 'hwrt::duplicate_blas_bench::duplicate_blas_production_exact: test')) { throw 'oracle missing' }
        $list | Set-Content -Encoding utf8 (Join-Path $payload ($arm.name + '-tests.txt'))
        $env:VICTORY_D3D12_WARP = '1'
        $env:VICTORY_HW_RT_COALESCE_IDENTICAL_BLAS = '0'
        & $exe hwrt:: --test-threads=1
        $hashes[$arm.name] = (Get-FileHash $exe -Algorithm SHA256).Hash.ToLowerInvariant()
    } finally { Pop-Location }
}
$dxc = Get-ChildItem 'C:\Program Files (x86)\Windows Kits\10\bin' -Directory | Sort-Object Name -Descending | ForEach-Object { Join-Path $_.FullName 'x64\dxc.exe' } | Where-Object { Test-Path $_ } | Select-Object -First 1
if (-not $dxc) { throw 'SDK DXC missing' }
$sdk = Split-Path $dxc
foreach ($name in @('dxc.exe','dxcompiler.dll','dxil.dll')) { Copy-Item (Join-Path $sdk $name) (Join-Path $payload $name) }
@("baseline=57a0f847e6267152027b6819a4ac9f15fb154c64","source=3339e1e39733b649200682e278af4d49d334f338","production=f4721c584f9f250b67cb11d9629e5888c8aaf88a","fixture=899a316062f9376d611f2c9eb30de71a4def1866","baseline_sha256=$($hashes['baseline'])","candidate_sha256=$($hashes['candidate'])") | Set-Content -Encoding utf8 (Join-Path $payload 'source.txt')
