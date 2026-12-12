$ErrorActionPreference = 'Stop'
$PSNativeCommandUseErrorActionPreference = $true
$env:CARGO_INCREMENTAL = '0'
$source = '78b433ba08f35c0b7421ce7e0197918b84043fd8'
$out = $env:CI_ARTIFACT_DIR
$root = Join-Path $env:RUNNER_TEMP 'dev2-packed-i16'
New-Item -ItemType Directory -Force $root,$out | Out-Null
git init -q $root
git -C $root config core.autocrlf false
git -C $root fetch --no-tags --depth=1 https://github.com/tommiehansen/VIctory-xmem.git $source
git -C $root checkout --detach FETCH_HEAD
if ((git -C $root rev-parse HEAD).Trim() -ne $source) { throw 'source mismatch' }
$expected = @{
	'crates/victory-shader/src/emit/host.rs' = 'a2dcb24895b2d1da6b51675907d6cc93d2239ccc'
	'crates/victory-shader/src/emit/shader.rs' = 'b35e40652fd1c8e001eaa5ffc0630e85d030fbcd'
	'crates/victory-shader/src/emit/valu_tests.rs' = 'f3e5c0b86ec3844a3c8b227dfc240bee14502025'
	'crates/victory-shader/src/emit/lower.rs' = '33fed51c300c1118cb7d916e5e4dce4774af5ada'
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
	& $exe 'emit::valu_tests::packed_i16_native_timing' --exact --list | Set-Content -Encoding ascii (Join-Path $out 'test-list.txt')
	if ((Get-Content (Join-Path $out 'test-list.txt') -Raw) -notmatch 'emit::valu_tests::packed_i16_native_timing: test') { throw 'missing test' }
	'warp_status=not_run; physical timing export only' | Set-Content -Encoding ascii (Join-Path $out 'warp-status.txt')
} finally { Pop-Location }
@("source=$source","fixture_blob=$($expected['crates/victory-shader/src/emit/valu_tests.rs'])","lower_blob=$($expected['crates/victory-shader/src/emit/lower.rs'])","family=packed-i16-narrow-timing-v2","profile=release") | Set-Content -Encoding ascii (Join-Path $out 'source.txt')
(Get-FileHash (Join-Path $out 'victory-shader.exe') -Algorithm SHA256).Hash.ToLowerInvariant() | Set-Content -Encoding ascii (Join-Path $out 'binary-sha256.txt')
