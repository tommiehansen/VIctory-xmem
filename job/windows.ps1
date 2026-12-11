$ErrorActionPreference = 'Stop'
$PSNativeCommandUseErrorActionPreference = $true
$env:CARGO_INCREMENTAL = '0'
$base = 'cea2931e83fee90ad805dae9f8248c53b416faf5'
$out = $env:CI_ARTIFACT_DIR
$root = Join-Path $env:RUNNER_TEMP 'dev2-smem-native'
New-Item -ItemType Directory -Force $root,$out | Out-Null
git init -q $root
git -C $root config core.autocrlf false
git -C $root fetch --no-tags --depth=1 https://github.com/tommiehansen/VIctory-xmem.git $base
git -C $root checkout --detach FETCH_HEAD
if ((git -C $root rev-parse HEAD).Trim() -ne $base) { throw 'source mismatch' }
$expected = @{
	'crates/victory-shader/src/emit/host.rs' = '9296d334c4f868737d511d32e3580f9ca32c873a'
	'crates/victory-shader/src/emit/raw_load_tests.rs' = '3c856c154dec4eddb7aa4029fce8e1e5afcefc67'
	'crates/victory-shader/src/emit/mod.rs' = '5bd01ac199f647360b5caf60bc8cb234dfb3815c'
	'crates/victory-shader/src/emit/wide_smem_fixture.rs' = '4f2041cc44ba86c6cadc43f81fed29814aa4de71'
}
foreach ($p in $expected.Keys) {
	if ((git -C $root rev-parse "HEAD:$p").Trim() -ne $expected[$p]) { throw "source blob mismatch: $p" }
}
$env:VICTORY_D3D12_WARP = '1'
Push-Location $root
try {
	rustc +stable -Vv | Set-Content -Encoding ascii (Join-Path $out 'rustc.txt')
	$log = Join-Path $env:RUNNER_TEMP 'smem-build.jsonl'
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
	& $exe 'emit::raw_load_tests::wide_smem_native_current_exact' --exact --ignored --nocapture --test-threads=1 2>&1 | Tee-Object -FilePath (Join-Path $out 'warp.log')
	if ($LASTEXITCODE -ne 0) { throw 'WARP exact failed' }
	$text = Get-Content (Join-Path $out 'warp.log') -Raw
	if ([regex]::Matches($text,'SMEM_NATIVE_EXACT case=').Count -ne 28 -or $text -notmatch 'SMEM_NATIVE_COMPLETE physical=false exact=28' -or $text -notmatch 'test result: ok\. 1 passed; 0 failed;') { throw 'incomplete WARP matrix' }
} finally { Pop-Location }
@("source=$base","host_blob=$($expected['crates/victory-shader/src/emit/host.rs'])","fixture_blob=$($expected['crates/victory-shader/src/emit/raw_load_tests.rs'])","family=wide-smem-native-current-v1") | Set-Content -Encoding ascii (Join-Path $out 'source.txt')
(Get-FileHash (Join-Path $out 'victory-shader.exe') -Algorithm SHA256).Hash.ToLowerInvariant() | Set-Content -Encoding ascii (Join-Path $out 'binary-sha256.txt')
