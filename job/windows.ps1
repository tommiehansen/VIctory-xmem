$ErrorActionPreference = 'Stop'
$PSNativeCommandUseErrorActionPreference = $true
$env:CARGO_INCREMENTAL = '0'
$source_sha = '4f9b507a4e8ef0441034e5f5f215efb965d1845b'
$source_blob = '93dd38006fd3d8d2c53f4ae07207d68ee0cb58d6'
$root = Join-Path $env:RUNNER_TEMP 'dev2-dstorage-abba'
$payload = $env:CI_ARTIFACT_DIR
New-Item -ItemType Directory -Force $root,$payload | Out-Null
git init -q $root
git -C $root config core.autocrlf false
git -C $root fetch --no-tags --depth=1 https://github.com/tommiehansen/VIctory-xmem.git $source_sha
if ($LASTEXITCODE -ne 0) { throw 'source fetch failed' }
git -C $root checkout --detach FETCH_HEAD
if ($LASTEXITCODE -ne 0 -or (git -C $root rev-parse HEAD).Trim() -ne $source_sha) { throw 'source checkout mismatch' }
$path = 'crates/victory-hle/src/modules/dstorage.rs'
if ((git -C $root rev-parse ('HEAD:' + $path)).Trim() -ne $source_blob) { throw 'source blob mismatch' }
Push-Location $root
try {
	rustc +stable -Vv | Set-Content -Encoding ascii (Join-Path $payload 'rustc.txt')
	$build_log = Join-Path $env:RUNNER_TEMP 'dstorage-build.jsonl'
	& cargo +stable test --locked --release -p victory-hle --lib --no-run --message-format=json-render-diagnostics 1> $build_log
	if ($LASTEXITCODE -ne 0) { throw 'test binary build failed' }
	$exes = @()
	Get-Content $build_log | ForEach-Object {
		try { $entry = $_ | ConvertFrom-Json } catch { $entry = $null }
		if ($entry -and $entry.reason -eq 'compiler-artifact' -and $entry.profile.test -and $entry.executable -and $entry.target.name -eq 'victory_hle') { $exes += $entry.executable }
	}
	if ($exes.Count -ne 1 -or -not (Test-Path $exes[0])) { throw "expected one test binary, found $($exes.Count)" }
	$exe = Join-Path $payload 'victory-hle.exe'
	Copy-Item $exes[0] $exe
	$listing = @(& $exe --list)
	if ($LASTEXITCODE -ne 0) { throw 'test listing failed' }
	foreach ($name in @('mixed_real_worker_status_census','unstaged_admission_controls')) {
		if (@($listing | Select-String ($name + ': test')).Count -ne 1) { throw "missing test $name" }
	}
	$listing | Set-Content -Encoding ascii (Join-Path $payload 'tests.txt')
	foreach ($arm in @('0','1')) {
		$env:VICTORY_DSTORAGE_UNSTAGED_ADMISSION = $arm
		$log = Join-Path $payload ('windows-' + $arm + '.log')
		& $exe dstorage::tests --nocapture --test-threads=1 2>&1 | Tee-Object -FilePath $log
		if ($LASTEXITCODE -ne 0) { throw "Windows scheduler tests failed $arm" }
		$text = Get-Content $log -Raw
		if ($text -notmatch 'test result: ok\. 24 passed; 0 failed;') { throw 'incomplete Windows exact suite' }
		if ([regex]::Matches($text, 'DSTORAGE_REAL_WORKER constrained=').Count -ne 8) { throw 'incomplete worker census' }
		$expected = if ($arm -eq '0') { 'false' } else { 'true' }
		if (-not $text.Contains("DSTORAGE_UNSTAGED_CONTROLS enabled=$expected cases=16")) { throw 'incomplete status controls' }
	}
	Remove-Item Env:VICTORY_DSTORAGE_UNSTAGED_ADMISSION
} finally { Pop-Location }
@("source=$source_sha","blob=$source_blob",'family=dstorage-actual-wine-scheduler-abba-v1','baseline=env-0','candidate=env-1') | Set-Content -Encoding ascii (Join-Path $payload 'source.txt')
(Get-FileHash (Join-Path $payload 'victory-hle.exe') -Algorithm SHA256).Hash.ToLowerInvariant() | Set-Content -Encoding ascii (Join-Path $payload 'binary-sha256.txt')
