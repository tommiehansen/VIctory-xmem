$ErrorActionPreference = 'Stop'
$PSNativeCommandUseErrorActionPreference = $true
$env:CARGO_INCREMENTAL = '0'
$source_sha = '76fec53a10c8033b45405137125d2f49d1e81304'
$host_blob = '60e751afb15d519a2c802952e73979c13c4ca27c'
$root = Join-Path $env:RUNNER_TEMP 'dev-submit-grouping-source'
$payload = $env:CI_ARTIFACT_DIR
New-Item -ItemType Directory -Force $root,$payload | Out-Null
git init -q $root
git -C $root config core.autocrlf false
git -C $root fetch --no-tags --depth=1 https://github.com/tommiehansen/VIctory-xmem.git $source_sha
git -C $root checkout --detach FETCH_HEAD
if ((git -C $root rev-parse HEAD).Trim() -ne $source_sha) { throw 'source mismatch' }
if ((git -C $root hash-object crates/victory-gpu/src/host.rs).Trim() -ne $host_blob) { throw 'host source blob mismatch' }
Push-Location $root
try {
	$log = Join-Path $payload 'submit-grouping-windows.log'
	& cargo +stable test --locked --release -p victory-gpu --lib --features diagnostics joints_go_before_the_lists_that_begin_parts -- --nocapture --test-threads=1 2>&1 | Tee-Object -FilePath $log
	if ($LASTEXITCODE -ne 0) { throw 'Windows diagnostic compile/order test failed' }
	$results = Get-Content $log -Raw
	if ($results -notmatch 'test result: ok\. 1 passed; 0 failed' -or $results -notmatch 'joints_go_before_the_lists_that_begin_parts') { throw 'expected exact order test missing' }
} finally { Pop-Location }
@('source=' + $source_sha,'host_blob=' + $host_blob,'test_family=submit-grouping-diagnostics-compile-order-v1','correctness=join-order-only','performance=not_requested') | Set-Content -Encoding utf8 (Join-Path $payload 'source.txt')
