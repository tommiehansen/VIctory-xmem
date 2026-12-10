$ErrorActionPreference = 'Stop'
$PSNativeCommandUseErrorActionPreference = $true
$env:CARGO_INCREMENTAL = '0'
$source_sha = 'efdee3ad3bfc12b55a064123af17b9910608a50b'
$root = Join-Path $env:RUNNER_TEMP 'native-shader-audit'
$payload = $env:CI_ARTIFACT_DIR
New-Item -ItemType Directory -Force $root,$payload | Out-Null
git init -q $root
git -C $root config core.autocrlf false
git -C $root fetch --no-tags --depth=1 https://github.com/tommiehansen/VIctory-xmem.git $source_sha
git -C $root checkout --detach FETCH_HEAD
if ((git -C $root rev-parse HEAD).Trim() -ne $source_sha) { throw 'source mismatch' }
$kits = Join-Path ${env:ProgramFiles(x86)} 'Windows Kits\10\bin'
$validator = Get-ChildItem $kits -Directory | Sort-Object Name -Descending | ForEach-Object { Join-Path $_.FullName 'x64\dxil.dll' } | Where-Object { Test-Path $_ } | Select-Object -First 1
if (!$validator) { throw 'SDK dxil.dll unavailable' }
$env:VICTORY_DXIL = $validator
$validator | Tee-Object -FilePath (Join-Path $payload 'validator.txt')
Push-Location $root
try {
    rustc +stable --version | Tee-Object -FilePath (Join-Path $payload 'rustc.txt')
    cargo +stable test --locked --release -p victory-shader --lib --no-run
    if ($LASTEXITCODE -ne 0) { throw 'shader test compilation failed' }
    $tests = @('emit::size_tests::a_reused_descriptor_register_read_only_behind_its_flag','emit::size_tests::the_size_of_a_heap_texture_nothing_reads','emit::size_tests::dword_one_swapped_by_exclusive_ors_stays_whole')
    foreach ($test in $tests) {
        $log = Join-Path $payload (($test -replace '::','-') + '.log')
        $PSNativeCommandUseErrorActionPreference = $false
        cargo +stable test --locked --release -p victory-shader --lib $test -- --exact --nocapture --test-threads=1 2>&1 | Tee-Object -FilePath $log
        $code = $LASTEXITCODE
        $PSNativeCommandUseErrorActionPreference = $true
        $s = Get-Content $log -Raw
        if ($s -notmatch 'running 1 test' -or $s -notmatch 'test result: (ok|FAILED)\.') { throw "test did not run: $test ($code)" }
        if ($s -match 'no dxil.dll; validation skipped|no SM 6.6 warp device') { throw "mandatory WARP/validator unavailable: $test" }
        if ($code -eq 0 -and $s -match '1 passed; 0 failed') { $outcome = 'PASS' }
        elseif ($code -ne 0 -and $s -match '0 passed; 1 failed') { $outcome = 'FAIL' }
        else { throw "invalid test result: $test ($code)" }
        "$test $outcome exit=$code" | Tee-Object -FilePath (Join-Path $payload 'audit.txt') -Append
    }
} finally { Pop-Location }
@('source=' + $source_sha,'test_family=shader-native-audit-357','qualification=diagnostic_only') | Set-Content -Encoding utf8 (Join-Path $payload 'source.txt')
