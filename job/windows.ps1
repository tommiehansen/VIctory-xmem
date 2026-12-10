$ErrorActionPreference = 'Stop'
$PSNativeCommandUseErrorActionPreference = $true
$env:CARGO_INCREMENTAL = '0'
$env:VICTORY_D3D12_WARP = '1'
$source_sha = '4861b8a5199471185960728731d2758a07131e80'
$host_blob = '5fc7db4955e90cf72c24b8571d235f522718d5c3'
$root = Join-Path $env:RUNNER_TEMP 'dev-joinable-real-hostlist'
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
	$log = Join-Path $payload 'joinable-real-hostlist-windows.log'
	& cargo +stable test --locked --release -p victory-gpu --lib --features diagnostics joinable_real_lists -- --nocapture --test-threads=1 2>&1 | Tee-Object -FilePath $log
	if ($LASTEXITCODE -ne 0) { throw 'real HostList WARP exact tests failed' }
	$results = Get-Content $log -Raw
	if ($results -notmatch 'test result: ok\. 2 passed; 0 failed') { throw 'expected two real HostList tests missing' }
	if ($results -notmatch 'joinable_real_lists_block_copy_after_write' -or $results -notmatch 'joinable_real_lists_keep_readback_and_fill') { throw 'test names missing' }
} finally { Pop-Location }
@('source=' + $source_sha,'host_blob=' + $host_blob,'test_family=joinable-real-hostlist-d3d12-warp-v1','correctness=passed','performance=not_requested') | Set-Content -Encoding utf8 (Join-Path $payload 'source.txt')
