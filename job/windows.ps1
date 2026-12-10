$ErrorActionPreference = 'Stop'
$PSNativeCommandUseErrorActionPreference = $true
$env:CARGO_INCREMENTAL = '0'
$source_sha = 'd02520ed8164d6b7f0e0f6fee2aae030b1afb454'
$root = Join-Path $env:RUNNER_TEMP 'demand-window-source'
$payload = $env:CI_ARTIFACT_DIR
New-Item -ItemType Directory -Force $root,$payload | Out-Null
git -C $root init
git -C $root config core.autocrlf false
git -C $root fetch --no-tags --depth=1 https://github.com/tommiehansen/VIctory-xmem.git $source_sha
git -C $root checkout --detach FETCH_HEAD
if ((git -C $root rev-parse HEAD).Trim() -ne $source_sha) { throw 'source mismatch' }
Push-Location $root
try {
    rustc +stable --version | Tee-Object -FilePath (Join-Path $payload 'rustc.txt')
    cargo +stable test --locked --release -p victory-gpu --lib um::demand::tests:: -- --test-threads=1 2>&1 | Tee-Object -FilePath (Join-Path $payload 'demand.log')
    if ($LASTEXITCODE -ne 0) { throw 'demand tests failed' }
    if (-not (Select-String -Quiet -SimpleMatch 'demand_window_detects_any_card_chunk ... ok' (Join-Path $payload 'demand.log'))) { throw 'missing regression test' }
    cargo +stable test --locked --release -p victory-hle --lib dstorage:: -- --test-threads=1 2>&1 | Tee-Object -FilePath (Join-Path $payload 'dstorage.log')
    if ($LASTEXITCODE -ne 0) { throw 'dstorage tests failed' }
    if (-not (Select-String -Quiet -Pattern 'test result: ok\. [1-9][0-9]* passed; 0 failed' (Join-Path $payload 'dstorage.log'))) { throw 'missing dstorage tests' }
    cargo +stable check --locked --release -p victory-hle --features diagnostics 2>&1 | Tee-Object -FilePath (Join-Path $payload 'check.log')
    if ($LASTEXITCODE -ne 0) { throw 'diagnostics check failed' }
} finally { Pop-Location }
Set-Content (Join-Path $payload 'source.txt') $source_sha
