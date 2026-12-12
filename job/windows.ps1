$ErrorActionPreference = 'Stop'
$PSNativeCommandUseErrorActionPreference = $true
$env:CARGO_INCREMENTAL = '0'
$source = '13dfd14c42fc4541c2707deca7fdcf23d287ac1b'
$out = $env:CI_ARTIFACT_DIR
$root = Join-Path $env:RUNNER_TEMP 'dev2-f16-rne-timestamp'
New-Item -ItemType Directory -Force $root,$out | Out-Null
git init -q $root
git -C $root config core.autocrlf false
git -C $root fetch --no-tags --depth=1 https://github.com/tommiehansen/VIctory-xmem.git $source
git -C $root checkout --detach FETCH_HEAD
if ((git -C $root rev-parse HEAD).Trim() -ne $source) { throw 'source mismatch' }
$expected = @{
	'crates/victory-shader/src/emit/lower.rs' = 'a1d9a33516e0935192166df2a426d752040a96c4'
	'crates/victory-shader/src/emit/host.rs' = '8d01bc4731346e1f071c531beb495fde439f1900'
	'crates/victory-shader/src/emit/valu_tests.rs' = 'f248f2506b19155071be067515cc5142f7ecde75'
}
foreach ($p in $expected.Keys) {
	if ((git -C $root rev-parse "HEAD:$p").Trim() -ne $expected[$p]) { throw "source blob mismatch: $p" }
}
Push-Location $root
try {
	rustc +stable -Vv | Set-Content -Encoding ascii (Join-Path $out 'rustc.txt')
	$log = Join-Path $env:RUNNER_TEMP 'f16-rne-build.jsonl'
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
	$list = Join-Path $out 'test-list.txt'
	& $exe 'emit::valu_tests::f16_binade_rne_' --list | Set-Content -Encoding ascii $list
	if ((Get-Content $list -Raw) -notmatch 'f16_binade_rne_matches_reference_on_physical_hardware: test') { throw 'missing correctness test' }
	if ((Get-Content $list -Raw) -notmatch 'f16_binade_rne_gpu_timestamp_benchmark: test') { throw 'missing timestamp benchmark test' }
	'warp_status=not_run; physical RX 9060 XT is tested on Bazzite' | Set-Content -Encoding ascii (Join-Path $out 'warp-status.txt')
} finally { Pop-Location }
@("source=$source","lower_blob=a1d9a33516e0935192166df2a426d752040a96c4","host_blob=8d01bc4731346e1f071c531beb495fde439f1900","valu_tests_blob=f248f2506b19155071be067515cc5142f7ecde75","family=f16-rne-timestamp-v1","profile=release") | Set-Content -Encoding ascii (Join-Path $out 'source.txt')
(Get-FileHash (Join-Path $out 'victory-shader.exe') -Algorithm SHA256).Hash.ToLowerInvariant() | Set-Content -Encoding ascii (Join-Path $out 'binary-sha256.txt')
