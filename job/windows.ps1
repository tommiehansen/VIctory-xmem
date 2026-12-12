$ErrorActionPreference = 'Stop'
$PSNativeCommandUseErrorActionPreference = $true
$env:CARGO_INCREMENTAL = '0'
$source = '5442fac09333b61815b245f509688dc5c1eccdd6'
$out = $env:CI_ARTIFACT_DIR
$root = Join-Path $env:RUNNER_TEMP 'split-lds-timing'
New-Item -ItemType Directory -Force $root,$out | Out-Null
git init -q $root
git -C $root config core.autocrlf false
git -C $root fetch --no-tags --depth=1 https://github.com/tommiehansen/VIctory-xmem.git $source
git -C $root checkout --detach FETCH_HEAD
if ((git -C $root rev-parse HEAD).Trim() -ne $source) { throw 'source mismatch' }
$fixture = '79e9f115a72f8310020da8102047b28e4e03b8e7'
$lower = '4d23fb5752b77798b309ecbeca70fec8f7d8fac7'
$host_fixture = '6a8b7704e38e62d70766a4bb6578ea85ddbf38a7'
if ((git -C $root rev-parse 'HEAD:crates/victory-shader/src/emit/wave64_tests.rs').Trim() -ne $fixture -or (git -C $root rev-parse 'HEAD:crates/victory-shader/src/emit/lower.rs').Trim() -ne $lower -or (git -C $root rev-parse 'HEAD:crates/victory-shader/src/emit/host.rs').Trim() -ne $host_fixture) { throw 'fixture mismatch' }
Push-Location $root
try {
	rustc +stable -Vv | Set-Content -Encoding ascii (Join-Path $out 'rustc.txt')
	$log = Join-Path $env:RUNNER_TEMP 'split-lds-build.jsonl'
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
	$name = 'emit::wave64_tests::split_lds_read_run_gpu_timing'
	& $exe $name --exact --list | Set-Content -Encoding ascii (Join-Path $out 'test-list.txt')
	if ($LASTEXITCODE -ne 0 -or (Get-Content (Join-Path $out 'test-list.txt') -Raw) -notmatch 'split_lds_read_run_gpu_timing: test') { throw 'missing test' }
	$env:VICTORY_WARP = '1'
	$env:VICTORY_D3D12_WARP = '1'
	& $exe 'emit::wave64_tests::split_lds_read_run_gpu_exact' --exact --nocapture --test-threads=1 2>&1 | Tee-Object -FilePath (Join-Path $out 'warp-exact.log')
	if ($LASTEXITCODE -ne 0) { throw 'WARP exact fixture failed' }
	$warp = Get-Content (Join-Path $out 'warp-exact.log') -Raw
	if ($warp -notmatch '1 passed; 0 failed' -or ($warp -notmatch 'SPLIT_LDS_GPU_EXACT_PASS dispatches=72 dwords=18432' -and $warp -notmatch 'SPLIT_LDS_GPU_WARP_VALIDATION_ONLY variants=4 dispatches=0')) { throw 'missing WARP exact evidence' }
	& $exe $name --exact --ignored --nocapture --test-threads=1 2>&1 | Tee-Object -FilePath (Join-Path $out 'warp.log')
	if ($LASTEXITCODE -ne 0) { throw 'WARP timing validation failed' }
	$warp = Get-Content (Join-Path $out 'warp.log') -Raw
	if ($warp -notmatch '1 passed; 0 failed' -or $warp -notmatch 'SPLIT_LDS_TIMING_VALIDATED variants=6 dispatches=0') { throw 'missing WARP timing validation' }
} finally { Pop-Location }
@("source=$source","fixture=$fixture","lower=$lower","host=$host_fixture","family=split-lds-timing-v1") | Set-Content -Encoding ascii (Join-Path $out 'source.txt')
(Get-FileHash (Join-Path $out 'victory-shader.exe') -Algorithm SHA256).Hash.ToLowerInvariant() | Set-Content -Encoding ascii (Join-Path $out 'binary-sha256.txt')
