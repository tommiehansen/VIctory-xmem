$ErrorActionPreference = 'Stop'
$PSNativeCommandUseErrorActionPreference = $true
$env:CARGO_INCREMENTAL = '0'
$source = '94cec7934c008753e98c7e6558794fcfd538cc0c'
$out = $env:CI_ARTIFACT_DIR
$root = Join-Path $env:RUNNER_TEMP 'dev2-quad-vote'
New-Item -ItemType Directory -Force $root,$out | Out-Null
git init -q $root
git -C $root config core.autocrlf false
git -C $root fetch --no-tags --depth=1 https://github.com/tommiehansen/VIctory-xmem.git $source
git -C $root checkout --detach FETCH_HEAD
if ((git -C $root rev-parse HEAD).Trim() -ne $source) { throw 'source mismatch' }
$expected = @{
	'crates/victory-shader/src/emit/lower.rs' = 'a7cf3ab6775579103d06a32e9e41eb3b182fc510'
	'crates/victory-shader/src/emit/shader.rs' = 'a87887b2f2164f769ca1271f49694dfc48b856f5'
	'crates/victory-shader/src/emit/mod.rs' = '2f014827c5f92a8d86d38ee2c0f4257612cd065a'
}
foreach ($p in $expected.Keys) {
	if ((git -C $root rev-parse "HEAD:$p").Trim() -ne $expected[$p]) { throw "source blob mismatch: $p" }
}
Push-Location $root
try {
	rustc +stable -Vv | Set-Content -Encoding ascii (Join-Path $out 'rustc.txt')
	$log = Join-Path $env:RUNNER_TEMP 'packed-i16-build.jsonl'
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
	& $exe 'emit::tests::a_killed_pixel_is_read_by_its_quad' --exact --list | Set-Content -Encoding ascii (Join-Path $out 'test-list.txt')
	if ((Get-Content (Join-Path $out 'test-list.txt') -Raw) -notmatch 'emit::tests::a_killed_pixel_is_read_by_its_quad: test') { throw 'missing test' }
	'warp_status=not_run; physical timing export only' | Set-Content -Encoding ascii (Join-Path $out 'warp-status.txt')
} finally { Pop-Location }
@("source=$source","fixture_blob=$($expected['crates/victory-shader/src/emit/mod.rs'])","lower_blob=$($expected['crates/victory-shader/src/emit/lower.rs'])","family=quad-vote-probe-v1","profile=release") | Set-Content -Encoding ascii (Join-Path $out 'source.txt')
(Get-FileHash (Join-Path $out 'victory-shader.exe') -Algorithm SHA256).Hash.ToLowerInvariant() | Set-Content -Encoding ascii (Join-Path $out 'binary-sha256.txt')
