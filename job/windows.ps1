$ErrorActionPreference = 'Stop'
$PSNativeCommandUseErrorActionPreference = $true
$env:CARGO_INCREMENTAL = '0'
$env:VICTORY_D3D12_WARP = '1'
$source_sha = '45305dfd49677a3a72fff8c73a854d20b0b26baa'
$marks_blob = 'a1e55452daccc1fced7f8496faaed63f7a2b6d10'
$root = Join-Path $env:RUNNER_TEMP 'fixer-983-marks-generation-source'
$payload = $env:CI_ARTIFACT_DIR
New-Item -ItemType Directory -Force $root,$payload | Out-Null
git init -q $root
git -C $root config core.autocrlf false
git -C $root fetch --no-tags --depth=1 https://github.com/tommiehansen/VIctory-xmem.git $source_sha
git -C $root checkout --detach FETCH_HEAD
if ((git -C $root rev-parse HEAD).Trim() -ne $source_sha) { throw 'source mismatch' }
if ((git -C $root hash-object crates/victory-gpu/src/port_descriptors.rs).Trim() -ne $marks_blob) { throw 'marks test source mismatch' }
Push-Location $root
try {
	$log = Join-Path $payload 'descriptor-generation-safe-witness.log'
	& cargo +stable test --locked --release -p victory-gpu --lib stale_marks_length_can_select_smaller_new_slot_map -- --nocapture --test-threads=1 2>&1 | Tee-Object -FilePath $log
	if ($LASTEXITCODE -ne 0) { throw 'Descriptor generation safety witness failed' }
	$results = Get-Content $log -Raw
	if ($results -notmatch 'test result: ok\. 1 passed; 0 failed' -or $results -notmatch 'stale_marks_length_can_select_smaller_new_slot_map') { throw 'expected safe witness missing' }
} finally { Pop-Location }
@('source=' + $source_sha,'marks_blob=' + $marks_blob,'test_family=descriptor-generation-safe-witness','correctness=source_interleave_model_only','performance=not_requested','not_a_runtime_crash_reproduction=true') | Set-Content -Encoding utf8 (Join-Path $payload 'source.txt')
