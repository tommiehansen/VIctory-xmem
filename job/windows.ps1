$ErrorActionPreference = 'Stop'
$PSNativeCommandUseErrorActionPreference = $true
$env:CARGO_INCREMENTAL = '0'
$base = 'e5ee203679296a540273ccc9bb0f3b189437f51b'
$out = $env:CI_ARTIFACT_DIR
$root = Join-Path $env:RUNNER_TEMP 'dev2-running-lane-mask'
New-Item -ItemType Directory -Force $root,$out | Out-Null
git init -q $root
git -C $root config core.autocrlf false
git -C $root fetch --no-tags --depth=1 https://github.com/tommiehansen/VIctory-xmem.git $base
git -C $root checkout --detach FETCH_HEAD
if ((git -C $root rev-parse HEAD).Trim() -ne $base) { throw 'source mismatch' }
$fixture = '9576fe6060a5c6cddaf4fd3f49febcb65ea34b71'
if ((git -C $root rev-parse 'HEAD:crates/victory-shader/src/emit/wave64_tests.rs').Trim() -ne $fixture) { throw 'fixture mismatch' }
Push-Location $root
try {
	rustc +stable -Vv | Set-Content -Encoding ascii (Join-Path $out 'rustc.txt')
	$log = Join-Path $env:RUNNER_TEMP 'running-lane-mask-build.jsonl'
	& cargo +stable test --locked --release -p victory-shader --features host --lib --no-run --message-format=json-render-diagnostics 1> $log
	if ($LASTEXITCODE -ne 0) { throw 'build failed' }
	$exes = @()
	Get-Content $log | ForEach-Object {
		try { $entry = $_ | ConvertFrom-Json } catch { $entry = $null }
		if ($entry -and $entry.reason -eq 'compiler-artifact' -and $entry.profile.test -and $entry.executable -and $entry.target.name -eq 'victory_shader') { $exes += $entry.executable }
	}
	if ($exes.Count -ne 1 -or -not (Test-Path $exes[0])) { throw 'test binary mismatch' }
	$exe = Join-Path $out 'victory-shader.exe'
	Copy-Item $exes[0] $exe
	& $exe 'emit::wave64_tests::running_lane_empty_mask_oracle' --exact --list | Set-Content -Encoding ascii (Join-Path $out 'test-list.txt')
	if ($LASTEXITCODE -ne 0 -or (Get-Content (Join-Path $out 'test-list.txt') -Raw) -notmatch 'emit::wave64_tests::running_lane_empty_mask_oracle: test') { throw 'missing test' }
	$env:VICTORY_RUNNING_LANE_BACKEND = 'warp'
	$env:VICTORY_D3D12_DEBUG = '1'
	$PSNativeCommandUseErrorActionPreference = $false
	try {
		& $exe 'emit::wave64_tests::running_lane_empty_mask_oracle' --exact --ignored --nocapture --test-threads=1 2>&1 | Tee-Object -FilePath (Join-Path $out 'warp.log')
		$warpExit = $LASTEXITCODE
	} finally { $PSNativeCommandUseErrorActionPreference = $true }
	$text = Get-Content (Join-Path $out 'warp.log') -Raw
	$exact = [regex]::Matches($text,'RUNNING_LANE_MASK_CASE wave64=').Count
	$status = 'not_qualified'
	if ($warpExit -eq 0 -and $exact -eq 12 -and $text -match 'RUNNING_LANE_MASK_COMPLETE cases=12') { $status = 'passed_reference_oracle' }
	@("warp_exit=$warpExit","reference_cases=$exact","warp_status=$status") | Set-Content -Encoding ascii (Join-Path $out 'warp-status.txt')
	Write-Host "RUNNING_LANE_WARP_DIAGNOSTIC exit=$warpExit exact=$exact status=$status"

} finally { Pop-Location }
@("source=$base","fixture=$fixture","family=running-lane-empty-mask-oracle-v1") | Set-Content -Encoding ascii (Join-Path $out 'source.txt')
(Get-FileHash (Join-Path $out 'victory-shader.exe') -Algorithm SHA256).Hash.ToLowerInvariant() | Set-Content -Encoding ascii (Join-Path $out 'binary-sha256.txt')
