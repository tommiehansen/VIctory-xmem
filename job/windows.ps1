$ErrorActionPreference = 'Stop'
$PSNativeCommandUseErrorActionPreference = $true
$env:CARGO_INCREMENTAL = '0'
$root = Join-Path $env:RUNNER_TEMP 'hwrt-dxr-source'
$payload = $env:CI_ARTIFACT_DIR
New-Item -ItemType Directory -Force $root,$payload | Out-Null
git init -q $root
git -C $root config core.autocrlf false
rustup toolchain install stable --profile minimal
git -C $root fetch --no-tags --depth=1 https://github.com/tommiehansen/VIctory-xmem.git 90af9165632d729e9f89894a300ee7919c340632
git -C $root checkout --detach FETCH_HEAD
if ((git -C $root rev-parse HEAD).Trim() -ne '90af9165632d729e9f89894a300ee7919c340632') { throw 'source mismatch' }
if ((git -C $root hash-object crates/victory-gpu/src/pipeline/host.rs).Trim() -ne '7c1315e8098777e38fbc5881eeb1fbce598a09eb') { throw 'fixture mismatch' }
Push-Location $root
try {
    $rows = @(cargo +stable test --locked --release -p victory-gpu --features diagnostics --lib --no-run --message-format=json)
    $targets = @($rows | ForEach-Object { $_ | ConvertFrom-Json } | Where-Object { $_.reason -eq 'compiler-artifact' -and $_.profile.test -and $_.executable } | ForEach-Object { $_.executable })
    if ($targets.Count -ne 1) { throw "expected exactly one test binary: $($targets.Count)" }
    $exe = Join-Path $payload 'persisted-pso.exe'
    Copy-Item $targets[0] $exe
    $list = @(& $exe --ignored --list)
    $test = 'pipeline::host::tests::persisted_compute_pso_diagnostic'
    if (-not ($list -contains ($test + ': test'))) { throw 'diagnostic missing' }
    $list | Set-Content -Encoding utf8 (Join-Path $payload 'tests.txt')
    $env:VICTORY_D3D12_WARP = '1'
    $env:VULKAN_PSO_CACHE = Join-Path $env:RUNNER_TEMP 'vulkan-pso-test-cache'
    $env:VULKAN_PSO_DXIL_DIR = Join-Path $payload 'dxil'
    if (Test-Path $env:VULKAN_PSO_CACHE) { throw 'expected fresh test cache' }
    foreach ($phase in @('cold','warm')) {
        $env:VULKAN_PSO_PHASE = $phase
        $log = @(& $exe --ignored --exact $test --nocapture --test-threads=1)
        if ($LASTEXITCODE -ne 0) { throw "diagnostic failed: $phase" }
        $log | Write-Output
        $log | Set-Content -Encoding utf8 (Join-Path $payload "$phase.log")
        if (@($log | Select-String "VULKAN_PSO phase=$phase .*exact=64").Count -ne 8) { throw "incomplete oracle $phase" }
    }
    if (@(Get-ChildItem (Join-Path $payload 'dxil') -File -Filter '*.dxil').Count -ne 8) { throw 'incomplete fixture' }
} finally { Pop-Location }
@("reference=2f9ebc5de77c9499e0b852e67ba61fd866a7bd89","source=90af9165632d729e9f89894a300ee7919c340632","fixture_blob=7c1315e8098777e38fbc5881eeb1fbce598a09eb") | Set-Content -Encoding utf8 (Join-Path $payload 'source.txt')
