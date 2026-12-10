$ErrorActionPreference = 'Stop'
$PSNativeCommandUseErrorActionPreference = $true
$env:CARGO_INCREMENTAL = '0'
$env:VICTORY_D3D12_WARP = '1'
$source_sha = 'bbb36d7dba1e27a02e772bc2bc250fd6d85deeb7'
$host_blob = '00eca2f2ad9b21975d6dd17cf1101f27fccccac1'
$list_blob = '897e8662b8d40752cba04d36d2bb2269778356fa'
$behind_blob = '4ac6306ac2eb821ab781f4b233f4c79b467db238'
$root = Join-Path $env:RUNNER_TEMP 'dev-joinable-production-ab'
$payload = $env:CI_ARTIFACT_DIR
New-Item -ItemType Directory -Force $root,$payload | Out-Null
git init -q $root
git -C $root config core.autocrlf false
git -C $root fetch --no-tags --depth=1 https://github.com/tommiehansen/VIctory-xmem.git $source_sha
if ($LASTEXITCODE -ne 0) { throw 'source fetch failed' }
git -C $root checkout --detach FETCH_HEAD
if ($LASTEXITCODE -ne 0 -or (git -C $root rev-parse HEAD).Trim() -ne $source_sha) { throw 'source mismatch' }
if ((git -C $root hash-object crates/victory-gpu/src/host.rs).Trim() -ne $host_blob) { throw 'host source blob mismatch' }
if ((git -C $root hash-object crates/victory-gpu/src/list.rs).Trim() -ne $list_blob) { throw 'list source blob mismatch' }
if ((git -C $root hash-object crates/victory-gpu/src/queue/behind.rs).Trim() -ne $behind_blob) { throw 'behind source blob mismatch' }
Push-Location $root
try {
	$log = Join-Path $payload 'joinable-real-job-windows.log'
	& cargo +stable test --locked --release -p victory-gpu --lib --features diagnostics joinable_real_jobs -- --nocapture --test-threads=1 2>&1 | Tee-Object -FilePath $log
	if ($LASTEXITCODE -ne 0) { throw 'real queue Job WARP exact tests failed' }
	$results = Get-Content $log -Raw
	if ($results -notmatch 'test result: ok\. 3 passed; 0 failed') { throw 'expected two real Job tests missing' }
	if ($results -notmatch 'JOINABLE_REAL_JOB_CROSS_QUEUE_EXACT_PASS' -or $results -notmatch 'JOINABLE_REAL_JOB_DEPENDENT_FILL_REJECT_PASS') { throw 'test markers missing' }
	if ($results -notmatch 'JOINABLE_REAL_JOB_AB_COMPLETE') { throw 'actual Job A/B benchmark missing' }
} finally { Pop-Location }
@('source=' + $source_sha,'host_blob=' + $host_blob,'list_blob=' + $list_blob,'behind_blob=' + $behind_blob,'test_family=joinable-real-job-ab-d3d12-warp-v1','correctness=passed','performance=not_requested') | Set-Content -Encoding utf8 (Join-Path $payload 'source.txt')
