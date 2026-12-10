$ErrorActionPreference = 'Stop'
$PSNativeCommandUseErrorActionPreference = $true
$env:CARGO_INCREMENTAL = '0'
$source_sha = 'd31b1222aae2c4f37a7004d0c57f1e0434079df6'
$host_blob = '8b06c2589021c58e83bcc3816c3ea34a580e1400'
$root = Join-Path $env:RUNNER_TEMP 'dev-submit-grouping-source'
$payload = $env:CI_ARTIFACT_DIR
New-Item -ItemType Directory -Force $root,$payload | Out-Null
git init -q $root
git -C $root config core.autocrlf false
git -C $root fetch --no-tags --depth=1 https://github.com/tommiehansen/VIctory-xmem.git $source_sha
git -C $root checkout --detach FETCH_HEAD
if ((git -C $root rev-parse HEAD).Trim() -ne $source_sha) { throw 'source mismatch' }
if ((git -C $root hash-object crates/victory-gpu/src/host.rs).Trim() -ne $host_blob) { throw 'host source blob mismatch' }
if ((git -C $root hash-object crates/victory-gpu/src/list.rs).Trim() -ne 'bf1afebad555ca361a08737a10b202263108229e') { throw 'fixture blob mismatch' }
$env:VICTORY_D3D12_WARP = '1'
Push-Location $root
try {
	$log = Join-Path $payload 'submit-grouping-windows.log'
	& cargo +stable test --locked --release -p victory-gpu --lib --features diagnostics detached_late_parts_preserve_copy_order -- --nocapture --test-threads=1 2>&1 | Tee-Object -FilePath $log
	if ($LASTEXITCODE -ne 0) { throw 'Windows diagnostic late-parts exact test failed' }
	$results = Get-Content $log -Raw
	if ($results -notmatch 'test result: ok\. 1 passed; 0 failed' -or $results -notmatch 'HOST_LIST_LATE_PARTS_EXACT') { throw 'expected late-parts exact marker missing' }
} finally { Pop-Location }
@('source=' + $source_sha,'host_blob=' + $host_blob,'test_family=submit-grouping-late-parts-exact-v1','correctness=late-parts-only','performance=not_requested') | Set-Content -Encoding utf8 (Join-Path $payload 'source.txt')
