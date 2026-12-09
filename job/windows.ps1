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
    @{ name='baseline'; source='66e44bc511f09fe2a5e32a702b0c7e10b60e1d44'; hwrt='193acd81ebc37ab8d8bc4166e7325018d7e1d255' },
    @{ name='candidate'; source='65a7eff246ddec1ea26640fdf11e25b7301f4c7b'; hwrt='40e8cb970367d6d78ad47b469f48a6e817dd6922' }
)
$hashes = @{}
foreach ($arm in $arms) {
    git -C $root fetch --no-tags --depth=1 https://github.com/tommiehansen/VIctory-xmem.git $arm.source
    git -C $root checkout --detach FETCH_HEAD
    if ((git -C $root rev-parse HEAD).Trim() -ne $arm.source) { throw 'source mismatch' }
    if ((git -C $root hash-object crates/victory-gpu/src/hwrt.rs).Trim() -ne $arm.hwrt) { throw 'production source mismatch' }
    if ((git -C $root hash-object crates/victory-gpu/src/hwrt/duplicate_blas_bench.rs).Trim() -ne '755a9b91046474986b0ddad903a72f6cd43ecfb8') { throw 'fixture mismatch' }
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
        $env:VICTORY_HW_RT_PREBUILD_CACHE = '0'
        & $exe hwrt:: --test-threads=1
        $hashes[$arm.name] = (Get-FileHash $exe -Algorithm SHA256).Hash.ToLowerInvariant()
    } finally { Pop-Location }
}
$dxc = Get-ChildItem 'C:\Program Files (x86)\Windows Kits\10\bin' -Directory | Sort-Object Name -Descending | ForEach-Object { Join-Path $_.FullName 'x64\dxc.exe' } | Where-Object { Test-Path $_ } | Select-Object -First 1
if (-not $dxc) { throw 'SDK DXC missing' }
$sdk = Split-Path $dxc
foreach ($name in @('dxc.exe','dxcompiler.dll','dxil.dll')) { Copy-Item (Join-Path $sdk $name) (Join-Path $payload $name) }
@("baseline=66e44bc511f09fe2a5e32a702b0c7e10b60e1d44","source=65a7eff246ddec1ea26640fdf11e25b7301f4c7b","production=ea920dc98f1255c042be268567cfc2c26f43b05e","fixture=755a9b91046474986b0ddad903a72f6cd43ecfb8","baseline_sha256=$($hashes['baseline'])","candidate_sha256=$($hashes['candidate'])") | Set-Content -Encoding utf8 (Join-Path $payload 'source.txt')
