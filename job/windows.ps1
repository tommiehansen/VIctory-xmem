$ErrorActionPreference = 'Stop'
$PSNativeCommandUseErrorActionPreference = $true
$env:CARGO_INCREMENTAL = '0'
$env:VICTORY_D3D12_WARP = '1'
$source_sha = 'a767d257b551044726b5048622eb09a0e2125f4c'
$queue_blob = 'ebf1421e20df913bf4f49284733ca89621f3c721'
$root = Join-Path $env:RUNNER_TEMP 'dev-thin-title-queue-source'
$payload = $env:CI_ARTIFACT_DIR
New-Item -ItemType Directory -Force $root,$payload | Out-Null
git init -q $root
git -C $root config core.autocrlf false
git -C $root fetch --no-tags --depth=1 https://github.com/tommiehansen/VIctory-xmem.git $source_sha
git -C $root checkout --detach FETCH_HEAD
if ((git -C $root rev-parse HEAD).Trim() -ne $source_sha) { throw 'source mismatch' }
if ((git -C $root hash-object crates/victory-gpu/src/queue.rs).Trim() -ne $queue_blob) { throw 'queue test source mismatch' }
Push-Location $root
try {
	$log = Join-Path $payload 'thin-title-queue-exact.log'
	& cargo +stable test --locked --release -p victory-gpu --lib thin_title_queue_copies_retire_before_signal -- --nocapture --test-threads=1 2>&1 | Tee-Object -FilePath $log
	if ($LASTEXITCODE -ne 0) { throw 'Thin title queue exact test failed' }
	$results = Get-Content $log -Raw
	if ($results -notmatch 'test result: ok\. 1 passed; 0 failed' -or $results -notmatch 'THIN_TITLE_QUEUE_EXACT') { throw 'expected thin queue test missing' }
} finally { Pop-Location }
@('source=' + $source_sha,'queue_blob=' + $queue_blob,'test_family=thin-title-queue-exact','correctness=exact_title_copy_and_fence','performance=not_requested','production_performance_qualified=false') | Set-Content -Encoding utf8 (Join-Path $payload 'source.txt')
