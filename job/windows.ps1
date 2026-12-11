$ErrorActionPreference = 'Stop'
$PSNativeCommandUseErrorActionPreference = $true
$env:CARGO_INCREMENTAL = '0'
$base = '8ee35728a6fb9b13e3bd3e45c0861f0ee15a3451'
$job = Join-Path $PWD 'job'
$out = $env:CI_ARTIFACT_DIR
$root = Join-Path $env:RUNNER_TEMP 'dev2-detile-screen'
New-Item -ItemType Directory -Force $root,$out | Out-Null
git init -q $root
git -C $root config core.autocrlf false
git -C $root fetch --no-tags --depth=1 https://github.com/tommiehansen/VIctory-xmem.git $base
git -C $root checkout --detach FETCH_HEAD
if ((git -C $root rev-parse HEAD).Trim() -ne $base) { throw 'source mismatch' }
$lib = Join-Path $root 'crates/victory-gpu/src/lib.rs'
$fixture = Join-Path $root 'crates/victory-gpu/src/dev2_detile_screen.rs'
Copy-Item (Join-Path $job 'fixture.rs') $fixture
[System.IO.File]::AppendAllText($lib, "\n#[cfg(all(windows, test))]\nmod dev2_detile_screen;\n".Replace('\n',[Environment]::NewLine))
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
	& $exe dev2_detile_screen::gpu_detile_ --nocapture --test-threads=1 2>&1 | Tee-Object -FilePath (Join-Path $out 'controls.log')
	if ($LASTEXITCODE -ne 0) { throw 'budget/admission controls failed' }
	if ((Get-Content (Join-Path $out 'controls.log') -Raw) -notmatch 'test result: ok\. 3 passed; 0 failed;') { throw 'incomplete controls' }
	foreach ($shape in @('2m','8m','16m')) {
		$env:VICTORY_GPU_DETILE_TEST_SHAPE = $shape
		& $exe dev2_detile_screen::dev2_detile_current_screen --exact --ignored --nocapture --test-threads=1 2>&1 | Tee-Object -FilePath (Join-Path $out "warp-$shape.log")
		if ($LASTEXITCODE -ne 0) { throw "WARP failed $shape" }
		$text = Get-Content (Join-Path $out "warp-$shape.log") -Raw
		if ($text -notmatch "DETILE_WARP_EXACT shape=$shape " -or $text -notmatch 'test result: ok\. 1 passed; 0 failed;') { throw 'incomplete WARP exact test' }
	}
} finally { Pop-Location }
@("source=$base","fixture=$((Get-FileHash $fixture -Algorithm SHA256).Hash.ToLowerInvariant())","family=detile-current-main-screen-v1") | Set-Content -Encoding ascii (Join-Path $out 'source.txt')
(Get-FileHash (Join-Path $out 'victory-gpu.exe') -Algorithm SHA256).Hash.ToLowerInvariant() | Set-Content -Encoding ascii (Join-Path $out 'binary-sha256.txt')
