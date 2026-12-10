$ErrorActionPreference = 'Stop'
$PSNativeCommandUseErrorActionPreference = $true
$env:CARGO_INCREMENTAL = '0'
$source_sha = 'ff4f0b30e2270015c8f9876ebea8b88982043529'
$host_blob = '65babcacd746e3f340928bf8342806e9b2c91e40'
$root = Join-Path $env:RUNNER_TEMP 'dev-host-joinable-source'
$payload = $env:CI_ARTIFACT_DIR
New-Item -ItemType Directory -Force $root,$payload | Out-Null
git init -q $root
git -C $root config core.autocrlf false
git -C $root fetch --no-tags --depth=1 https://github.com/tommiehansen/VIctory-xmem.git $source_sha
if ($LASTEXITCODE -ne 0) { throw 'source fetch failed' }
git -C $root checkout --detach FETCH_HEAD
if ($LASTEXITCODE -ne 0 -or (git -C $root rev-parse HEAD).Trim() -ne $source_sha) { throw 'source mismatch' }
if ((git -C $root hash-object crates/victory-gpu/src/host.rs).Trim() -ne $host_blob) { throw 'host source blob mismatch' }
Push-Location $root
try {
	$log = Join-Path $payload 'host-joinable-windows.log'
	& cargo +stable test --locked --release -p victory-gpu --lib single_joinable_write_tests -- --nocapture --test-threads=1 2>&1 | Tee-Object -FilePath $log
	if ($LASTEXITCODE -ne 0) { throw 'Windows host exact test failed' }
	$results = Get-Content $log -Raw
	if ($results -notmatch 'test result: ok\. 2 passed; 0 failed') { throw 'expected two exact host tests missing' }
	if ($results -notmatch 'one_write_matches_merged_oracle' -or $results -notmatch 'backs_and_multiwrites_remain_on_original_path') { throw 'test names missing' }
} finally { Pop-Location }
@('source=' + $source_sha,'host_blob=' + $host_blob,'test_family=host-single-joinable-exact-windows-v1','correctness=passed','performance=not_requested') | Set-Content -Encoding utf8 (Join-Path $payload 'source.txt')
