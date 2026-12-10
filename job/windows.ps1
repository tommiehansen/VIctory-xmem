$ErrorActionPreference = 'Stop'
$PSNativeCommandUseErrorActionPreference = $true
$env:CARGO_INCREMENTAL = '0'
$source_sha = 'f701d0c83e6b0828f1800434769707aef2f4b7cb'
$root = Join-Path $env:RUNNER_TEMP 'fidelityfx-exposure-source'
$payload = $env:CI_ARTIFACT_DIR
New-Item -ItemType Directory -Force $root,$payload | Out-Null
git init -q $root
git -C $root config core.autocrlf false
git -C $root fetch --no-tags --depth=1 https://github.com/tommiehansen/VIctory-xmem.git $source_sha
git -C $root checkout --detach FETCH_HEAD
if ((git -C $root rev-parse HEAD).Trim() -ne $source_sha) { throw 'source mismatch' }
if ((git -C $root hash-object crates/victory-hle/src/modules/fidelityfx/exposure.rs).Trim() -ne 'ca25176e9ba33b23d2aa56764cba973a27fb4a0a') { throw 'exposure source mismatch' }
if ((git -C $root hash-object crates/victory-hle/src/modules/fidelityfx.rs).Trim() -ne '0924f5315ff9ec5c151a9eb656581136ef18bd46') { throw 'integration source mismatch' }
Push-Location $root
try {
    rustc +stable --version | Tee-Object -FilePath (Join-Path $payload 'rustc.txt')
    $log = Join-Path $payload 'fidelityfx-tests.log'
    cargo +stable test --locked --release -p victory-hle --lib fidelityfx:: -- --test-threads=1 2>&1 | Tee-Object -FilePath $log
    if ($LASTEXITCODE -ne 0) { throw 'FidelityFX tests failed' }
    $results = Get-Content $log -Raw
    foreach ($test in @('auto_exposure_is_opt_in','pre_exposure_rejects_nonpositive_and_nonfinite_values','default_preserves_all_creation_and_dispatch_bits','overrides_change_only_the_documented_fields','overrides_are_independent')) {
        if ($results -notmatch ("(?m)test .*" + $test + " \.\.\. ok")) { throw "missing test $test" }
    }
    cargo +stable check --locked --release -p victory-hle --features diagnostics 2>&1 | Tee-Object -FilePath (Join-Path $payload 'diagnostics-check.log')
    if ($LASTEXITCODE -ne 0) { throw 'Diagnostics build failed' }
} finally { Pop-Location }
@('source=' + $source_sha,'test_family=fidelityfx-exposure-native','correctness=passed','performance=not_requested') | Set-Content -Encoding utf8 (Join-Path $payload 'source.txt')
