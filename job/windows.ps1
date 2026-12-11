$ErrorActionPreference = 'Stop'
$PSNativeCommandUseErrorActionPreference = $true
$env:CARGO_INCREMENTAL = '0'
$base = 'd3653a4b1c84bde0ee0db6d7f5219ecb4bcb008f'
$out = $env:CI_ARTIFACT_DIR
$root = Join-Path $env:RUNNER_TEMP 'dev2-shadow-ia-current'
New-Item -ItemType Directory -Force $root,$out | Out-Null
git init -q $root
git -C $root config core.autocrlf false
git -C $root fetch --no-tags --depth=1 https://github.com/tommiehansen/VIctory-xmem.git $base
git -C $root checkout --detach FETCH_HEAD
if ((git -C $root rev-parse HEAD).Trim() -ne $base) { throw 'source mismatch' }
$fixture = '5ef70ea0049a0babcabfd2ca727284be3c26cbfb'
if ((git -C $root rev-parse 'HEAD:crates/victory-gpu/src/draw.rs').Trim() -ne $fixture) { throw 'fixture mismatch' }
$env:VICTORY_D3D12_WARP = '1'
Remove-Item Env:VICTORY_ROOT_TABLE_PHYSICAL -ErrorAction SilentlyContinue
Push-Location $root
try {
	rustc +stable -Vv | Set-Content -Encoding ascii (Join-Path $out 'rustc.txt')
	$log = Join-Path $env:RUNNER_TEMP 'shadow-ia-build.jsonl'
	& cargo +stable test --locked --release -p victory-gpu --lib --no-run --message-format=json-render-diagnostics 1> $log
	if ($LASTEXITCODE -ne 0) { throw 'build failed' }
	$exes = @()
	Get-Content $log | ForEach-Object {
		try { $entry = $_ | ConvertFrom-Json } catch { $entry = $null }
		if ($entry -and $entry.reason -eq 'compiler-artifact' -and $entry.profile.test -and $entry.executable -and $entry.target.name -eq 'victory_gpu') { $exes += $entry.executable }
	}
	if ($exes.Count -ne 1 -or -not (Test-Path $exes[0])) { throw 'test binary mismatch' }
	$exe = Join-Path $out 'victory-gpu.exe'
	Copy-Item $exes[0] $exe
	& $exe 'draw::pr_shadow_ia_indexed_draw_paired' --exact --ignored --nocapture --test-threads=1 2>&1 | Tee-Object -FilePath (Join-Path $out 'warp.log')
	if ($LASTEXITCODE -ne 0) { throw 'WARP indexed draw failed' }
	$text = Get-Content (Join-Path $out 'warp.log') -Raw
	if ([regex]::Matches($text,'PR_SHADOW_IA case=').Count -ne 240 -or $text -notmatch 'test result: ok\. 1 passed; 0 failed;') { throw 'incomplete 15-cell matrix' }
} finally { Pop-Location }
@("source=$base","fixture=$fixture","family=shadow-ia-current-v1") | Set-Content -Encoding ascii (Join-Path $out 'source.txt')
(Get-FileHash (Join-Path $out 'victory-gpu.exe') -Algorithm SHA256).Hash.ToLowerInvariant() | Set-Content -Encoding ascii (Join-Path $out 'binary-sha256.txt')
