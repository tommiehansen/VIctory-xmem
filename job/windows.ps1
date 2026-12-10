$ErrorActionPreference = 'Stop'
$PSNativeCommandUseErrorActionPreference = $true
$env:CARGO_INCREMENTAL = '0'
$env:VICTORY_D3D12_WARP = '1'
$source_sha = 'd3c654ecd4f69e095059dd92d1a6a2f606d099ea'
$host_blob = '5fc7db4955e90cf72c24b8571d235f522718d5c3'
$list_blob = '9fcfb54aaab9b6ba7f4572c856a1a78c47eee9a0'
$behind_blob = 'f71df6731eb397c46295402b03b1d3a53edce55d'
$root = Join-Path $env:RUNNER_TEMP 'dev-joinable-real-job'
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
	if ($results -notmatch 'test result: ok\. 2 passed; 0 failed') { throw 'expected two real Job tests missing' }
	if ($results -notmatch 'JOINABLE_REAL_JOB_CROSS_QUEUE_EXACT_PASS' -or $results -notmatch 'JOINABLE_REAL_JOB_DEPENDENT_FILL_REJECT_PASS') { throw 'test markers missing' }
} finally { Pop-Location }
@('source=' + $source_sha,'host_blob=' + $host_blob,'list_blob=' + $list_blob,'behind_blob=' + $behind_blob,'test_family=joinable-real-job-activation-d3d12-warp-v1','correctness=passed','performance=not_requested') | Set-Content -Encoding utf8 (Join-Path $payload 'source.txt')
