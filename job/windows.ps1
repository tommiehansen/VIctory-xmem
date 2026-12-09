$ErrorActionPreference = 'Stop'
$PSNativeCommandUseErrorActionPreference = $true
$env:CARGO_INCREMENTAL = '0'
$job = (Resolve-Path job).Path
$payload = $env:CI_ARTIFACT_DIR
New-Item -ItemType Directory -Force $payload | Out-Null
rustup toolchain install 1.98.1 --profile minimal
$base = '2f9ebc5de77c9499e0b852e67ba61fd866a7bd89'
$prbase = 'f31bd1a5dbca386a3a3bb755f040b56abc4d49ac'
$pr = '298d1199eeb2b1af54caf9759fd83f663678ac15'
$root = Join-Path $env:RUNNER_TEMP 'batch12-warm-production'
git init -q $root
git -C $root config core.autocrlf false
foreach ($pin in @($base,$prbase,$pr)) {
    git -C $root fetch --no-tags --depth=1 https://github.com/lobomfz/VIctory-xmem.git $pin
    if ((git -C $root rev-parse FETCH_HEAD).Trim() -ne $pin) { throw 'source mismatch' }
}
git -C $root checkout --detach $base
if ((git -C $root rev-parse HEAD).Trim() -ne $base) { throw 'base mismatch' }
if ((git -C $root hash-object apps/victory/src/warm.rs).Trim() -ne '650c347efcd9a4084877dee4715fa3df0a4cedb5') { throw 'warm identity mismatch' }
if ((git -C $root hash-object crates/victory-gpu/src/pipeline/known.rs).Trim() -ne 'dbc7501e6bbd1065841e7351a18f7657f3878ffb') { throw 'catalog identity mismatch' }
$patch = Join-Path $payload 'pr811-rebase.patch'
git -C $root diff --no-ext-diff "--output=$patch" $prbase $pr -- apps/victory/src/warm.rs
git -C $root apply --check $patch
git -C $root apply $patch
python (Join-Path $job 'patch.py') $root $job $payload
$changed = @(git -C $root diff --name-only)
$expected = @('apps/victory/src/warm.rs','crates/victory-gpu/src/pipeline/known.rs')
if (Compare-Object @($changed | Sort-Object) @($expected | Sort-Object)) { throw 'unexpected production source change' }
Push-Location $root
try {
    cargo +1.98.1 check --locked --all-targets -p victory
    cargo +1.98.1 check --locked --all-targets -p victory --features diagnostics
    $log = @(& cargo +1.98.1 test --locked --release -p victory --bin victory warm::tests:: -- --nocapture --test-threads=1)
    $log | Set-Content -Encoding utf8 (Join-Path $payload 'warm-tests.log')
    $log | Write-Output
    if (@($log | Select-String 'BATCH12_CATALOG_EXACT records=88481').Count -ne 1) { throw 'catalog production test missing' }
    if (@($log | Select-String 'BATCH12_SORT_EXACT').Count -ne 12) { throw 'sort production test missing' }
    if (-not ($log | Select-String 'test result: ok\. 7 passed; 0 failed;')) { throw 'expected seven warm tests' }
    $tested_patch = Join-Path $payload 'tested-source.patch'
    git diff --no-ext-diff "--output=$tested_patch"
    @("base=$base","pr=$pr","rust=$(& rustc +1.98.1 --version)","warm=$((git hash-object apps/victory/src/warm.rs).Trim())","catalog=$((git hash-object crates/victory-gpu/src/pipeline/known.rs).Trim())") | Set-Content -Encoding utf8 (Join-Path $payload 'source.txt')
} finally { Pop-Location }
