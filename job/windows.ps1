$ErrorActionPreference = 'Stop'
$PSNativeCommandUseErrorActionPreference = $true
$env:CARGO_INCREMENTAL = '0'
$base = 'd431141724a4a13ebfe06578fa20b00ec08228a6'
$out = $env:CI_ARTIFACT_DIR
$root = Join-Path $env:RUNNER_TEMP 'dev2-wide-cbv-current'
New-Item -ItemType Directory -Force $root,$out | Out-Null
git init -q $root
git -C $root config core.autocrlf false
git -C $root fetch --no-tags --depth=1 https://github.com/tommiehansen/VIctory-xmem.git $base
git -C $root checkout --detach FETCH_HEAD
if ((git -C $root rev-parse HEAD).Trim() -ne $base) { throw 'source mismatch' }
$expected = @{
	'crates/victory-shader/src/emit/host.rs' = '9296d334c4f868737d511d32e3580f9ca32c873a'
	'crates/victory-shader/src/emit/bitcode.rs' = '2ffd753ff4a8876987928482021ebaccd730fbdc'
	'crates/victory-shader/src/emit/valu_tests.rs' = '372b4f59afe475c12de85df6e77c178a7a11024f'
	'crates/victory-shader/src/emit/mod.rs' = '0ce74475205c95ae07ce703a5aa773b0c4f89b2c'
	'crates/victory-shader/src/emit/lower.rs' = '46a6a3cd3314006f4f6517ce8b0107bbfb354723'
}
foreach ($p in $expected.Keys) {
	if ((git -C $root rev-parse "HEAD:$p").Trim() -ne $expected[$p]) { throw "fixture mismatch: $p" }
}
$env:VICTORY_D3D12_WARP = '1'
Push-Location $root
try {
	rustc +stable -Vv | Set-Content -Encoding ascii (Join-Path $out 'rustc.txt')
	$log = Join-Path $env:RUNNER_TEMP 'wide-cbv-build.jsonl'
	& cargo +stable test --locked --release -p victory-shader --lib --no-run --message-format=json-render-diagnostics 1> $log
	if ($LASTEXITCODE -ne 0) { throw 'build failed' }
	$exes = @()
	Get-Content $log | ForEach-Object {
		try { $entry = $_ | ConvertFrom-Json } catch { $entry = $null }
		if ($entry -and $entry.reason -eq 'compiler-artifact' -and $entry.profile.test -and $entry.executable -and $entry.target.name -eq 'victory_shader') { $exes += $entry.executable }
	}
	if ($exes.Count -ne 1 -or -not (Test-Path $exes[0])) { throw 'test binary mismatch' }
	$exe = Join-Path $out 'victory-shader.exe'
	Copy-Item $exes[0] $exe
	& $exe 'emit::valu_tests::wide_scalar_cbv_current_exact' --exact --ignored --nocapture --test-threads=1 2>&1 | Tee-Object -FilePath (Join-Path $out 'warp.log')
	if ($LASTEXITCODE -ne 0) { throw 'WARP failed' }
	$text = Get-Content (Join-Path $out 'warp.log') -Raw
	if ([regex]::Matches($text,'WIDE_CBV_CURRENT_EXACT case=').Count -ne 10 -or $text -notmatch 'WIDE_CBV_CURRENT_COMPLETE arms=460 paired_words=2116 valid_words=\d+ wrapped_cases=11' -or $text -notmatch 'test result: ok\. 1 passed; 0 failed;') { throw 'incomplete exact matrix' }
} finally { Pop-Location }
@("source=$base","family=wide-scalar-cbv-current-v1") | Set-Content -Encoding ascii (Join-Path $out 'source.txt')
(Get-FileHash (Join-Path $out 'victory-shader.exe') -Algorithm SHA256).Hash.ToLowerInvariant() | Set-Content -Encoding ascii (Join-Path $out 'binary-sha256.txt')
