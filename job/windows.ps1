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
if ($m.queue_sha -ne 'fd49f16b64632e20ab8d5a4e57cfbda42dfd11ac' -or [string]$m.run_id -ne '48287940954' -or $m.producer_attempt -ne 1 -or $m.producer_repository -ne 'tommiehansen/VIctory-xmem' -or $m.source_manifest_sha256 -ne 'e91471afc471f74713ba2e03b92e4bf9997ebd20fed38ab6edffbcd01a2e3bd0') { throw 'prior producer mismatch' }
$old_payload = Join-Path $old 'payload'
$old_source = Get-Content (Join-Path $old_payload 'source.txt')
if ($old_source -notcontains 'baseline=66e44bc511f09fe2a5e32a702b0c7e10b60e1d44' -or $old_source -notcontains 'fixture=755a9b91046474986b0ddad903a72f6cd43ecfb8') { throw 'prior source mismatch' }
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
    @{ name='candidate'; source='a43c8088ad5c74975eebfaf122beac1ca9a96fcb'; hwrt='6e9ca873a36cfc61488ab7bbc37cbbd1548873ba' }
)
foreach ($arm in $arms) {
    git -C $root fetch --no-tags --depth=1 https://github.com/tommiehansen/VIctory-xmem.git $arm.source
    git -C $root checkout --detach FETCH_HEAD
    if ((git -C $root rev-parse HEAD).Trim() -ne $arm.source) { throw 'source mismatch' }
    if ((git -C $root hash-object crates/victory-gpu/src/hwrt.rs).Trim() -ne $arm.hwrt) { throw 'production source mismatch' }
    if ((git -C $root hash-object crates/victory-gpu/src/hwrt/duplicate_blas_bench.rs).Trim() -ne '70f3bca33235d19b2ea5afcff6b1f93c2d247599') { throw 'fixture mismatch' }
    if ((git -C $root hash-object crates/victory-gpu/src/host.rs).Trim() -ne 'b579025e0aaea2bdb4f7af36cb45d40cfdea581e') { throw 'host fixture mismatch' }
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
        $env:VICTORY_HW_RT_INLINE_POSTBUILD = '0'
        $env:VICTORY_HW_RT_PREBUILD_CACHE = '0'
        & $exe hwrt:: --test-threads=1
        $hashes[$arm.name] = (Get-FileHash $exe -Algorithm SHA256).Hash.ToLowerInvariant()
    } finally { Pop-Location }
}
@("baseline=66e44bc511f09fe2a5e32a702b0c7e10b60e1d44","source=a43c8088ad5c74975eebfaf122beac1ca9a96fcb","production=336567f04884c42356a1cb17cd504c8da3ed9d59","fixture=755a9b91046474986b0ddad903a72f6cd43ecfb8","candidate_fixture=70f3bca33235d19b2ea5afcff6b1f93c2d247599","baseline_sha256=$($hashes['baseline'])","candidate_sha256=$($hashes['candidate'])") | Set-Content -Encoding utf8 (Join-Path $payload 'source.txt')
