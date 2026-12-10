$ErrorActionPreference = 'Stop'
$PSNativeCommandUseErrorActionPreference = $true
$env:CARGO_INCREMENTAL = '0'
$source_sha = '949da901170034d7e7bdbaa6f21abcd9c26ed2b2'
$host_blob = '8b06c2589021c58e83bcc3816c3ea34a580e1400'
$list_blob = '2f980dc7b66cf5349d84933cdacec2008f561102'
$root = Join-Path $env:RUNNER_TEMP 'dev-title-rider-direct-v2'
$payload = $env:CI_ARTIFACT_DIR
New-Item -ItemType Directory -Force $root,$payload | Out-Null
git init -q $root
git -C $root config core.autocrlf false
git -C $root fetch --no-tags --depth=1 https://github.com/tommiehansen/VIctory-xmem.git $source_sha
git -C $root checkout --detach FETCH_HEAD
if ((git -C $root rev-parse HEAD).Trim() -ne $source_sha) { throw 'source mismatch' }
if ((git -C $root hash-object crates/victory-gpu/src/host.rs).Trim() -ne $host_blob) { throw 'host blob mismatch' }
if ((git -C $root hash-object crates/victory-gpu/src/list.rs).Trim() -ne $list_blob) { throw 'list blob mismatch' }
$env:VICTORY_D3D12_WARP = '1'
Push-Location $root
try {
	$log = Join-Path $payload 'title-rider-direct-v2.log'
	& cargo +stable test --locked --release -p victory-gpu --lib --features diagnostics detached_title_lists_route_real_recordings -- --nocapture --test-threads=1 2>&1 | Tee-Object -FilePath $log
	if ($LASTEXITCODE -ne 0) { throw 'Title rider exact test failed' }
	$result = Get-Content $log -Raw
	if ($result -notmatch 'test result: ok\. 1 passed; 0 failed' -or $result -notmatch 'HOST_LIST_TITLE_RIDER_EXACT') { throw 'direct title rider marker missing' }
} finally { Pop-Location }
@('source=' + $source_sha,'host_blob=' + $host_blob,'list_blob=' + $list_blob,'test_family=title-list-rider-direct-v2','correctness=direct-title-only','performance=not_requested') | Set-Content -Encoding utf8 (Join-Path $payload 'source.txt')
