$ErrorActionPreference = 'Stop'
$PSNativeCommandUseErrorActionPreference = $true
$env:CARGO_INCREMENTAL = '0'
$base = '04327240597882b885fb20b296ec17ee939b02d8'
$out = $env:CI_ARTIFACT_DIR
$root = Join-Path $env:RUNNER_TEMP 'dev2-f64-pair-native'
New-Item -ItemType Directory -Force $root,$out | Out-Null
git init -q $root
git -C $root config core.autocrlf false
git -C $root fetch --no-tags --depth=1 https://github.com/tommiehansen/VIctory-xmem.git $base
git -C $root checkout --detach FETCH_HEAD
if ((git -C $root rev-parse HEAD).Trim() -ne $base) { throw 'source mismatch' }
$expected = @{
	'crates/victory-shader/src/emit/host.rs' = 'b91c0e4298df59a1bdf5a433872f9f1ade316635'
	'crates/victory-shader/src/emit/lower.rs' = 'ce2a47f259850c202a2e325b8db0054167a5ffcb'
}
foreach ($p in $expected.Keys) {
	if ((git -C $root rev-parse "HEAD:$p").Trim() -ne $expected[$p]) { throw "source blob mismatch: $p" }
}
$env:VICTORY_D3D12_WARP = '1'
$env:VICTORY_F64_PAIR_BACKEND = 'warp'
Push-Location $root
try {
	rustc +stable -Vv | Set-Content -Encoding ascii (Join-Path $out 'rustc.txt')
	$log = Join-Path $env:RUNNER_TEMP 'f64-pair-build.jsonl'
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
	& $exe 'emit::lower::tests::f64_wave_pair_census' --exact --list | Set-Content -Encoding ascii (Join-Path $out 'test-list.txt')
	if ((Get-Content (Join-Path $out 'test-list.txt') -Raw) -notmatch 'emit::lower::tests::f64_wave_pair_census: test') { throw 'missing test' }
	$env:VICTORY_D3D12_DEBUG = '1'
	$PSNativeCommandUseErrorActionPreference = $false
	try {
		& $exe 'emit::lower::tests::f64_wave_pair_census' --exact --nocapture --test-threads=1 2>&1 | Tee-Object -FilePath (Join-Path $out 'warp.log')
		$warpExit = $LASTEXITCODE
	} finally { $PSNativeCommandUseErrorActionPreference = $true }
	$text = Get-Content (Join-Path $out 'warp.log') -Raw
	$exact = [regex]::Matches($text,'F64_PAIR_NATIVE_EXACT console64=').Count
	$status = 'not_qualified'
	if ($warpExit -eq 0 -and $exact -eq 72 -and $text -match 'F64_PAIR_NATIVE_COMPLETE backend=warp shapes=9') { $status = 'passed' }
	@("warp_exit=$warpExit","exact_cases=$exact","warp_status=$status") | Set-Content -Encoding ascii (Join-Path $out 'warp-status.txt')
	Write-Host "F64_WARP_DIAGNOSTIC exit=$warpExit exact=$exact status=$status"

} finally { Pop-Location }
@("source=$base","host_blob=$($expected['crates/victory-shader/src/emit/host.rs'])","fixture_blob=$($expected['crates/victory-shader/src/emit/lower.rs'])","family=f64-wave-pair-native-diagnostics-v2") | Set-Content -Encoding ascii (Join-Path $out 'source.txt')
(Get-FileHash (Join-Path $out 'victory-shader.exe') -Algorithm SHA256).Hash.ToLowerInvariant() | Set-Content -Encoding ascii (Join-Path $out 'binary-sha256.txt')
