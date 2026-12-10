$ErrorActionPreference = 'Stop'
$PSNativeCommandUseErrorActionPreference = $true
$env:CARGO_INCREMENTAL = '0'
$env:VICTORY_D3D12_WARP = '1'
$source_sha = '37f1dc48ebb8a1ab2372098acab4a8f453792a06'
$queue_blob = '248ffbd4a0e538aa4f330fbdee0d0d54bb565262'
$root = Join-Path $env:RUNNER_TEMP 'dev-thin-title-timing-source'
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
	$executables = @(& cargo +stable test --locked --release -p victory-gpu --lib --no-run --message-format=json | ForEach-Object {
		$msg = ConvertFrom-Json -InputObject $_
		if ($msg.reason -eq 'compiler-artifact' -and $msg.profile.test -and $msg.executable) { $msg.executable }
	})
	if ($LASTEXITCODE -ne 0 -or $executables.Count -ne 1) { throw 'test executable build or identity failed' }
	$log = Join-Path $payload 'thin-title-queue-timing.log'
	& cargo +stable test --locked --release -p victory-gpu --lib thin_title_queue_dependency_timing_diagnostic -- --nocapture --test-threads=1 2>&1 | Tee-Object -FilePath $log
	if ($LASTEXITCODE -ne 0) { throw 'thin queue dependency test failed' }
	$results = Get-Content $log -Raw
	if ($results -notmatch 'test result: ok\. 1 passed; 0 failed' -or $results -notmatch 'THIN_QUEUE_DEPENDENCY_EXACT' -or ([regex]::Matches($results,'THIN_QUEUE_TIMING seed=')).Count -ne 48) { throw 'missing exact test or timing rows' }
	Copy-Item -LiteralPath $executables[0] -Destination (Join-Path $payload 'victory_gpu_tests.exe')
} finally { Pop-Location }
@('source=' + $source_sha,'queue_blob=' + $queue_blob,'test_family=thin-title-queue-dependency-timing','correctness=exact_title_copy_and_fence','performance=diagnostic_only','production_performance_qualified=false') | Set-Content -Encoding utf8 (Join-Path $payload 'source.txt')
