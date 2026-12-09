$ErrorActionPreference = 'Stop'
$PSNativeCommandUseErrorActionPreference = $true
$env:CARGO_INCREMENTAL = '0'
$root = Join-Path $env:RUNNER_TEMP 'hwrt-dxr-source'
$payload = $env:CI_ARTIFACT_DIR
New-Item -ItemType Directory -Force $root,$payload | Out-Null
git init -q $root
git -C $root config core.autocrlf false
rustup toolchain install stable --profile minimal
# reuse the previously qualified baseline binary, not a second compilation
$old = Join-Path $PWD 'prior-windows-input'
$m = Get-Content (Join-Path $old 'manifest.json') -Raw | ConvertFrom-Json
if ($m.queue_sha -ne '1632fd80effa853b374168a41eda1528f9d138f9' -or [string]$m.run_id -ne '48197477808' -or $m.producer_attempt -ne 1 -or $m.producer_repository -ne 'tommiehansen/VIctory-xmem' -or $m.source_manifest_sha256 -ne '084164cb92bae264c7d5c5b4e8e18d98b3e9c54e99ea83b311affc3b97fad062') { throw 'prior producer mismatch' }
$old_payload = Join-Path $old 'payload'
$old_source = Get-Content (Join-Path $old_payload 'source.txt')
if ($old_source -notcontains 'baseline=57a0f847e6267152027b6819a4ac9f15fb154c64' -or $old_source -notcontains 'fixture=899a316062f9376d611f2c9eb30de71a4def1866') { throw 'prior source mismatch' }
foreach ($name in @('source.txt','baseline.exe','baseline-tests.txt','dxc.exe','dxcompiler.dll','dxil.dll')) {
    $entry = $m.files.PSObject.Properties[$name].Value
    $file = Join-Path $old_payload $name
    if (-not $entry -or (Get-Item $file).Length -ne $entry.size -or (Get-FileHash $file -Algorithm SHA256).Hash.ToLowerInvariant() -ne $entry.sha256) { throw "prior file mismatch: $name" }
    if ($name -ne 'source.txt') { Copy-Item $file (Join-Path $payload $name) }
}
$hashes = @{ baseline = (Get-FileHash (Join-Path $payload 'baseline.exe') -Algorithm SHA256).Hash.ToLowerInvariant() }
if ($old_source -notcontains "baseline_sha256=$($hashes['baseline'])") { throw 'prior baseline hash mismatch' }
Write-Host "HWRT_REUSED_BASELINE sha256=$($hashes['baseline'])"
$arms = @(
    @{ name='candidate'; source='5afb247a6dbd46bfd875b0d92e7c38cf96a054c5'; hwrt='d0530e068adb74ae1a78fdd7f7f0634d24eda896' }
)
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
@("baseline=57a0f847e6267152027b6819a4ac9f15fb154c64","source=5afb247a6dbd46bfd875b0d92e7c38cf96a054c5","production=a4c03c713afb6815bf419d1df9701c4000d159c6","fixture=899a316062f9376d611f2c9eb30de71a4def1866","baseline_sha256=$($hashes['baseline'])","candidate_sha256=$($hashes['candidate'])") | Set-Content -Encoding utf8 (Join-Path $payload 'source.txt')
