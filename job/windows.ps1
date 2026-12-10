$ErrorActionPreference = 'Stop'
$PSNativeCommandUseErrorActionPreference = $true
$env:CARGO_INCREMENTAL = '0'
$source_sha = 'e11c83fd11daa2b58430ae77f28f5f85458cb618'
$host_blob = '8b06c2589021c58e83bcc3816c3ea34a580e1400'
$list_blob = '82b01c1bfcd8aec38493f84e0d255907bed6a9be'
$root = Join-Path $env:RUNNER_TEMP 'dev-list-state-profile-source'
$payload = $env:CI_ARTIFACT_DIR
New-Item -ItemType Directory -Force $root,$payload | Out-Null
git init -q $root
git -C $root config core.autocrlf false
git -C $root fetch --no-tags --depth=1 https://github.com/tommiehansen/VIctory-xmem.git $source_sha
git -C $root checkout --detach FETCH_HEAD
if ((git -C $root rev-parse HEAD).Trim() -ne $source_sha) { throw 'source mismatch' }
if ((git -C $root hash-object crates/victory-gpu/src/host.rs).Trim() -ne $host_blob) { throw 'host source blob mismatch' }
if ((git -C $root hash-object crates/victory-gpu/src/list.rs).Trim() -ne $list_blob) { throw 'test source blob mismatch' }
$env:VICTORY_D3D12_WARP = '1'
Push-Location $root
try {
	$log = Join-Path $payload 'title-list-state-lock-profile.log'
	& cargo +stable test --locked --release -p victory-gpu --lib --features diagnostics title_list_state_bind_lock_cost_diagnostic -- --nocapture --test-threads=1 2>&1 | Tee-Object -FilePath $log
	if ($LASTEXITCODE -ne 0) { throw 'Title list state lock diagnostic failed' }
	$results = Get-Content $log -Raw
	if ($results -notmatch 'test result: ok\. 1 passed; 0 failed' -or $results -notmatch 'TITLE_STATE_LOCK_PROFILE:') { throw 'expected native List state marker missing' }
} finally { Pop-Location }
@('source=' + $source_sha,'host_blob=' + $host_blob,'list_blob=' + $list_blob,'test_family=title-list-state-lock-profile-v1','correctness=diagnostic_only','performance=not_requested') | Set-Content -Encoding utf8 (Join-Path $payload 'source.txt')
