$ErrorActionPreference = 'Stop'
$PSNativeCommandUseErrorActionPreference = $true
$env:CARGO_INCREMENTAL = '0'
$source_sha = '856bc77ade813789dc67e7afa68466f2a84771f3'
$host_blob = 'f31c9294edc62ee606c22efa88d97ad55c9e0add'
$root = Join-Path $env:RUNNER_TEMP 'dev-submit-grouping-source'
$payload = $env:CI_ARTIFACT_DIR
New-Item -ItemType Directory -Force $root,$payload | Out-Null
git init -q $root
git -C $root config core.autocrlf false
git -C $root fetch --no-tags --depth=1 https://github.com/tommiehansen/VIctory-xmem.git $source_sha
git -C $root checkout --detach FETCH_HEAD
if ((git -C $root rev-parse HEAD).Trim() -ne $source_sha) { throw 'source mismatch' }
if ((git -C $root hash-object crates/victory-gpu/src/host.rs).Trim() -ne $host_blob) { throw 'host source blob mismatch' }
if ((git -C $root hash-object crates/victory-gpu/src/indirect.rs).Trim() -ne '4cce923a4e827dd22480365af17b7ed152aa3aed') { throw 'fixture blob mismatch' }
$env:VICTORY_D3D12_WARP = '1'
Push-Location $root
try {
	$log = Join-Path $payload 'submit-grouping-windows.log'
	& cargo +stable test --locked --release -p victory-gpu --lib --features diagnostics host_list_mixed_submission_exact_control -- --nocapture --test-threads=1 2>&1 | Tee-Object -FilePath $log
	if ($LASTEXITCODE -ne 0) { throw 'Windows diagnostic mixed-sync exact test failed' }
	$results = Get-Content $log -Raw
	if ($results -notmatch 'test result: ok\. 1 passed; 0 failed' -or $results -notmatch 'HOST_LIST_MIXED_SYNC_EXACT') { throw 'expected mixed-sync exact marker missing' }
} finally { Pop-Location }
@('source=' + $source_sha,'host_blob=' + $host_blob,'test_family=submit-grouping-mixed-sync-exact-v1','correctness=mixed-sync-only','performance=not_requested') | Set-Content -Encoding utf8 (Join-Path $payload 'source.txt')
