$ErrorActionPreference = 'Stop'
$PSNativeCommandUseErrorActionPreference = $true
$env:CARGO_INCREMENTAL = '0'
$root = Join-Path $env:RUNNER_TEMP 'hwrt-dxr-source'
$payload = $env:CI_ARTIFACT_DIR
New-Item -ItemType Directory -Force $root,$payload | Out-Null
git init -q $root
git -C $root config core.autocrlf false
rustup toolchain install stable --profile minimal
git -C $root fetch --no-tags --depth=1 https://github.com/tommiehansen/VIctory-xmem.git b84c078492f1dafd4b7f3a96bf0e085ef4352117
git -C $root checkout --detach FETCH_HEAD
if ((git -C $root rev-parse HEAD).Trim() -ne 'b84c078492f1dafd4b7f3a96bf0e085ef4352117') { throw 'source mismatch' }
if ((git -C $root hash-object crates/victory-gpu/src/hwrt.rs).Trim() -ne '19479bf492d02e3a25ae3fb4aaead92d7b2cfeac') { throw 'production source mismatch' }
if ((git -C $root hash-object crates/victory-gpu/src/hwrt/sanitize_vector_bench.rs).Trim() -ne '953357d708ff1152fb2049adeba11648b00e436a') { throw 'fixture mismatch' }
if ((git -C $root hash-object crates/victory-gpu/src/host.rs).Trim() -ne 'b579025e0aaea2bdb4f7af36cb45d40cfdea581e') { throw 'host fixture mismatch' }
Push-Location $root
try {
    $rows = @(cargo +stable test --locked --release -p victory-gpu --features diagnostics --lib --no-run --message-format=json)
    $targets = @($rows | ForEach-Object { $_ | ConvertFrom-Json } | Where-Object { $_.reason -eq 'compiler-artifact' -and $_.profile.test -and $_.executable } | ForEach-Object { $_.executable })
    if ($targets.Count -ne 1) { throw "expected exactly one test binary: $($targets.Count)" }
    $exe = Join-Path $payload 'sanitize.exe'
    Copy-Item $targets[0] $exe
    $list = @(& $exe --list)
    if (-not ($list -contains 'hwrt::sanitize_vector_bench::vector_sanitize_physical_screen: test')) { throw 'oracle missing' }
    $list | Set-Content -Encoding utf8 (Join-Path $payload 'sanitize-tests.txt')
    $env:VICTORY_D3D12_WARP = '1'
    $env:VICTORY_HW_RT_SANITIZE_VECTOR_LOADS = '0'
    & $exe hwrt:: --test-threads=1
    $hash = (Get-FileHash $exe -Algorithm SHA256).Hash.ToLowerInvariant()
} finally { Pop-Location }
@("reference=5588a21ee7d8d7c554b0d54ee71bce08df99ce61","source=b84c078492f1dafd4b7f3a96bf0e085ef4352117","production=51da58b8993733ef2794b621a0572430619d359f","fixture=953357d708ff1152fb2049adeba11648b00e436a","sanitize_sha256=$hash") | Set-Content -Encoding utf8 (Join-Path $payload 'source.txt')
