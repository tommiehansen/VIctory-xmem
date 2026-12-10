$ErrorActionPreference = 'Stop'
$PSNativeCommandUseErrorActionPreference = $true
$env:CARGO_INCREMENTAL = '0'
$source_sha = '27628dba652d994640e2fe0fa0af7128e8f4c655'
$root = Join-Path $env:RUNNER_TEMP 'live-pso-cache-source'
$payload = $env:CI_ARTIFACT_DIR
New-Item -ItemType Directory -Force $root,$payload | Out-Null
git init -q $root
git -C $root config core.autocrlf false
git -C $root fetch --no-tags --depth=1 https://github.com/tommiehansen/VIctory-xmem.git $source_sha
git -C $root checkout --detach FETCH_HEAD
if ((git -C $root rev-parse HEAD).Trim() -ne $source_sha) { throw 'source mismatch' }
Push-Location $root
try {
    rustc +stable --version | Tee-Object -FilePath (Join-Path $payload 'rustc.txt')
    cargo +stable test --locked --release -p victory-gpu --lib pipeline::prepared::tests:: -- --test-threads=1 2>&1 | Tee-Object -FilePath (Join-Path $payload 'prepared.log')
    if ($LASTEXITCODE -ne 0) { throw 'prepared tests failed' }
    foreach ($test in @('unavailable_blob_keeps_live_pipeline_only','valid_blob_is_returned_in_both_modes')) {
        if (-not (Select-String -Quiet -Pattern "$test .*ok" (Join-Path $payload 'prepared.log'))) { throw "missing regression: $test" }
    }
} finally { Pop-Location }
Set-Content (Join-Path $payload 'source.txt') $source_sha
