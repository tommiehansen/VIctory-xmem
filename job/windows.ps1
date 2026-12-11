$ErrorActionPreference = 'Stop'
$PSNativeCommandUseErrorActionPreference = $true
$env:CARGO_INCREMENTAL = '0'
$base = 'a25b1b5ea906ed06ff30202ebe5e97a946d59109'
$job = Join-Path $PWD 'job'
$out = $env:CI_ARTIFACT_DIR
$root = Join-Path $env:RUNNER_TEMP 'dev2-twin-screen'
New-Item -ItemType Directory -Force $root,$out | Out-Null
git init -q $root
git -C $root config core.autocrlf false
git -C $root fetch --no-tags --depth=1 https://github.com/tommiehansen/VIctory-xmem.git $base
git -C $root checkout --detach FETCH_HEAD
if ((git -C $root rev-parse HEAD).Trim() -ne $base) { throw 'source mismatch' }
$fixture = Join-Path $root 'crates/victory-gpu/src/texture.rs'
$expected = @{
	'crates/victory-gpu/src/resource.rs' = 'a3c4c6be5184ae438e869be72edd8f44b766a3de'
	'crates/victory-gpu/src/texture.rs' = '2bcffe6f76621addef296641911755022654b728'
}
foreach ($p in $expected.Keys) {
	if ((git -C $root rev-parse "HEAD:$p").Trim() -ne $expected[$p]) { throw "source blob mismatch: $p" }
}
$env:VICTORY_D3D12_WARP = '1'
Push-Location $root
try {
	rustc +stable -Vv | Set-Content -Encoding ascii (Join-Path $out 'rustc.txt')
	$log = Join-Path $env:RUNNER_TEMP 'twin-build.jsonl'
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
	foreach ($arm in @('0','1')) {
		$env:VICTORY_DIRECT_TWIN_COPY = $arm
		& $exe texture::direct_twin_current_exact --exact --ignored --nocapture --test-threads=1 2>&1 | Tee-Object -FilePath (Join-Path $out "warp-$arm.log")
		if ($LASTEXITCODE -ne 0) { throw "WARP failed $arm" }
		$text = Get-Content (Join-Path $out "warp-$arm.log") -Raw
		if ([regex]::Matches($text,'TWIN_COMPLETE format=\d+ width=\d+ blocks=1 physical=false exact=1').Count -ne 6 -or [regex]::Matches($text,'TWIN_BLOCK format=').Count -ne 6 -or $text -notmatch 'test result: ok\. 1 passed; 0 failed;') { throw 'incomplete exact twin test' }
	}
} finally { Pop-Location }
@("source=$base","fixture=$((Get-FileHash $fixture -Algorithm SHA256).Hash.ToLowerInvariant())","family=direct-twin-current-v1") | Set-Content -Encoding ascii (Join-Path $out 'source.txt')
(Get-FileHash (Join-Path $out 'victory-gpu.exe') -Algorithm SHA256).Hash.ToLowerInvariant() | Set-Content -Encoding ascii (Join-Path $out 'binary-sha256.txt')
