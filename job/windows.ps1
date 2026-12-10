$ErrorActionPreference = 'Stop'
$PSNativeCommandUseErrorActionPreference = $true
$env:CARGO_INCREMENTAL = '0'
$source_sha = '6a31a60262109250b5d7d33e606d0dad5622c36e'
$root = Join-Path $env:RUNNER_TEMP 'pipeline-library-source'
$payload = $env:CI_ARTIFACT_DIR
New-Item -ItemType Directory -Force $root,$payload | Out-Null
git init -q $root
git -C $root config core.autocrlf false
git -C $root fetch --no-tags --depth=1 https://github.com/tommiehansen/VIctory-xmem.git $source_sha
git -C $root checkout --detach FETCH_HEAD
if ((git -C $root rev-parse HEAD).Trim() -ne $source_sha) { throw 'source mismatch' }
$kits = Join-Path ${env:ProgramFiles(x86)} 'Windows Kits\10\bin'
$dxc = Get-ChildItem $kits -Directory | Sort-Object Name -Descending | ForEach-Object { Join-Path $_.FullName 'x64\dxc.exe' } | Where-Object { Test-Path $_ } | Select-Object -First 1
if (!$dxc) { throw 'SDK dxc.exe unavailable' }
$env:VICTORY_PC_DXC = $dxc
Push-Location $root
try {
    rustc +stable --version | Tee-Object -FilePath (Join-Path $payload 'rustc.txt')
    cargo +stable test --locked --release -p victory-gpu --lib pipeline::library::tests:: -- --test-threads=1 --nocapture 2>&1 | Tee-Object -FilePath (Join-Path $payload 'library.log')
    if ($LASTEXITCODE -ne 0) { throw 'pipeline library tests failed' }
    if (-not (Select-String -Quiet -Pattern 'a_new_save_supersedes_a_deferred_library .*ok' (Join-Path $payload 'library.log'))) { throw 'new regression did not execute' }
    foreach ($test in @('pipeline::host::tests::a_mesh_pipeline_loads_from_the_library','pipeline::host::tests::depth_bounds_pipeline_loads_and_filters_draws')) {
        $log = Join-Path $payload (($test -replace '::','-') + '.log')
        $PSNativeCommandUseErrorActionPreference = $false
        cargo +stable test --locked --release -p victory-gpu --lib $test -- --exact --nocapture --test-threads=1 2>&1 | Tee-Object -FilePath $log
        $code = $LASTEXITCODE
        $PSNativeCommandUseErrorActionPreference = $true
        $s = Get-Content $log -Raw
        if ($s -notmatch 'running 1 test' -or $s -notmatch 'test result: (ok|FAILED)\.') { throw "test did not run: $test" }
        "$test exit=$code (audit only, capabilities may skip)" | Tee-Object -FilePath (Join-Path $payload 'audit.txt') -Append
    }
} finally { Pop-Location }
Set-Content (Join-Path $payload 'source.txt') $source_sha
