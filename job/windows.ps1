$ErrorActionPreference = 'Stop'
$PSNativeCommandUseErrorActionPreference = $true
$env:CARGO_INCREMENTAL = '0'
$base = 'd646c50d32d171a117177aa456c9991e37bd7bf8'
$out = $env:CI_ARTIFACT_DIR
$root = Join-Path $env:RUNNER_TEMP 'dev2-wave64-mask-oracle'
New-Item -ItemType Directory -Force $root,$out | Out-Null
git init -q $root
git -C $root config core.autocrlf false
git -C $root fetch --no-tags --depth=1 https://github.com/tommiehansen/VIctory-xmem.git $base
git -C $root checkout --detach FETCH_HEAD
if ((git -C $root rev-parse HEAD).Trim() -ne $base) { throw 'source mismatch' }
$fixture = 'def1c759085202214229f2120cdc749efc1fea67'
if ((git -C $root rev-parse 'HEAD:crates/victory-shader/src/emit/wave64_tests.rs').Trim() -ne $fixture) { throw 'fixture mismatch' }
Push-Location $root
try {
	rustc +stable -Vv | Set-Content -Encoding ascii (Join-Path $out 'rustc.txt')
	$log = Join-Path $env:RUNNER_TEMP 'wave64-mask-build.jsonl'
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
	& $exe 'emit::wave64_tests::raster_wave64_depth_threshold_branch_exact' --exact --list | Set-Content -Encoding ascii (Join-Path $out 'test-list.txt')
	if ($LASTEXITCODE -ne 0 -or (Get-Content (Join-Path $out 'test-list.txt') -Raw) -notmatch 'emit::wave64_tests::raster_wave64_depth_threshold_branch_exact: test') { throw 'missing test' }
} finally { Pop-Location }
@("source=$base","fixture=$fixture","family=raster-wave64-threshold-oracle-v1") | Set-Content -Encoding ascii (Join-Path $out 'source.txt')
(Get-FileHash (Join-Path $out 'victory-shader.exe') -Algorithm SHA256).Hash.ToLowerInvariant() | Set-Content -Encoding ascii (Join-Path $out 'binary-sha256.txt')
