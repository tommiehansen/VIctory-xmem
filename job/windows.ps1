$ErrorActionPreference = 'Stop'
$PSNativeCommandUseErrorActionPreference = $true
$env:CARGO_INCREMENTAL = '0'
$base = '1eed41b3271f7ff3adf5c9f2d0c3a16b6cb6b888'
$job = Join-Path $PWD 'job'
$out = $env:CI_ARTIFACT_DIR
$root = Join-Path $env:RUNNER_TEMP 'dev2-detile-screen'
New-Item -ItemType Directory -Force $root,$out | Out-Null
git init -q $root
git -C $root config core.autocrlf false
git -C $root fetch --no-tags --depth=1 https://github.com/tommiehansen/VIctory-xmem.git $base
git -C $root checkout --detach FETCH_HEAD
if ((git -C $root rev-parse HEAD).Trim() -ne $base) { throw 'source mismatch' }
$fixture = Join-Path $root 'crates/victory-gpu/src/gpudetile.rs'
$expected = @{
	'crates/victory-gpu/src/lib.rs' = '41b3a470d0de24e4f6db4e748729d1bdac7d6b06'
	'crates/victory-gpu/src/texture.rs' = '2ef4384c642950a097c1f8857caef2453a465342'
	'crates/victory-gpu/src/host.rs' = '5301ad9704653821ceec0a86c78e501283b58b85'
	'crates/victory-gpu/src/gpudetile.rs' = 'b44474b19c08e876d9620aede28b321ca9b15543'
}
foreach ($p in $expected.Keys) {
	if ((git -C $root rev-parse "HEAD:$p").Trim() -ne $expected[$p]) { throw "source blob mismatch: $p" }
}
$env:VICTORY_D3D12_WARP = '1'
$env:VICTORY_GPU_DETILE = '1'
$env:VICTORY_GPU_DETILE_REUSE = '0'
Push-Location $root
try {
	rustc +stable -Vv | Set-Content -Encoding ascii (Join-Path $out 'rustc.txt')
	$log = Join-Path $env:RUNNER_TEMP 'detile-build.jsonl'
	& cargo +stable test --locked --release -p victory-gpu --features diagnostics --lib --no-run --message-format=json-render-diagnostics 1> $log
	if ($LASTEXITCODE -ne 0) { throw 'build failed' }
	$exes = @()
	Get-Content $log | ForEach-Object {
		try { $entry = $_ | ConvertFrom-Json } catch { $entry = $null }
		if ($entry -and $entry.reason -eq 'compiler-artifact' -and $entry.profile.test -and $entry.executable -and $entry.target.name -eq 'victory_gpu') { $exes += $entry.executable }
	}
	if ($exes.Count -ne 1 -or -not (Test-Path $exes[0])) { throw 'test binary mismatch' }
	$exe = Join-Path $out 'victory-gpu.exe'
	Copy-Item $exes[0] $exe
	& $exe gpudetile::gpu_detile_ --nocapture --test-threads=1 2>&1 | Tee-Object -FilePath (Join-Path $out 'controls.log')
	if ($LASTEXITCODE -ne 0) { throw 'budget/admission controls failed' }
	if ((Get-Content (Join-Path $out 'controls.log') -Raw) -notmatch 'test result: ok\. 3 passed; 0 failed;') { throw 'incomplete controls' }
	foreach ($shape in @('2m','8m','16m')) {
		$env:VICTORY_GPU_DETILE_TEST_SHAPE = $shape
		& $exe gpudetile::dev2_detile_current_screen --exact --ignored --nocapture --test-threads=1 2>&1 | Tee-Object -FilePath (Join-Path $out "warp-$shape.log")
		if ($LASTEXITCODE -ne 0) { throw "WARP failed $shape" }
		$text = Get-Content (Join-Path $out "warp-$shape.log") -Raw
		if ($text -notmatch "DETILE_WARP_EXACT shape=$shape " -or $text -notmatch 'test result: ok\. 1 passed; 0 failed;') { throw 'incomplete WARP exact test' }
	}
} finally { Pop-Location }
@("source=$base","fixture=$((Get-FileHash $fixture -Algorithm SHA256).Hash.ToLowerInvariant())","family=detile-direct-16m-v1") | Set-Content -Encoding ascii (Join-Path $out 'source.txt')
(Get-FileHash (Join-Path $out 'victory-gpu.exe') -Algorithm SHA256).Hash.ToLowerInvariant() | Set-Content -Encoding ascii (Join-Path $out 'binary-sha256.txt')
