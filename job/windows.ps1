$ErrorActionPreference = 'Stop'
$PSNativeCommandUseErrorActionPreference = $true
$env:CARGO_INCREMENTAL = '0'
$source = 'c823d980d105f6f37fbefeba4806e931300884c7'
$out = $env:CI_ARTIFACT_DIR
$root = Join-Path $env:RUNNER_TEMP 'dev2-short-buffer'
New-Item -ItemType Directory -Force $root,$out | Out-Null
git init -q $root
git -C $root config core.autocrlf false
git -C $root fetch --no-tags --depth=1 https://github.com/tommiehansen/VIctory-xmem.git $source
git -C $root checkout --detach FETCH_HEAD
if ((git -C $root rev-parse HEAD).Trim() -ne $source) { throw 'source mismatch' }
$expected = @{
	'crates/victory-shader/src/emit/host.rs' = 'b632d07530bb3b5f060fc40fc5278136110a21df'
	'crates/victory-shader/src/emit/lower.rs' = '886fc492480e24aec61beb9db78604435b343be5'
}
foreach ($p in $expected.Keys) {
	if ((git -C $root rev-parse "HEAD:$p").Trim() -ne $expected[$p]) { throw "source blob mismatch: $p" }
}
Push-Location $root
try {
	rustc +stable -Vv | Set-Content -Encoding ascii (Join-Path $out 'rustc.txt')
	$log = Join-Path $env:RUNNER_TEMP 'short-buffer-build.jsonl'
	& cargo +stable test --locked --profile diag -p victory-shader --lib --no-run --message-format=json-render-diagnostics 1> $log
	if ($LASTEXITCODE -ne 0) { throw 'build failed' }
	$exes = @()
	Get-Content $log | ForEach-Object {
		try { $entry = $_ | ConvertFrom-Json } catch { $entry = $null }
		if ($entry -and $entry.reason -eq 'compiler-artifact' -and $entry.profile.test -and $entry.executable -and $entry.target.name -eq 'victory_shader') { $exes += $entry.executable }
	}
	if ($exes.Count -ne 1 -or -not (Test-Path $exes[0])) { throw 'test binary mismatch' }
	$exe = Join-Path $out 'victory-shader.exe'
	Copy-Item $exes[0] $exe
	& $exe 'emit::lower::tests::short_buffer_guest_gpu_correctness' --exact --list | Set-Content -Encoding ascii (Join-Path $out 'test-list.txt')
	if ((Get-Content (Join-Path $out 'test-list.txt') -Raw) -notmatch 'emit::lower::tests::short_buffer_guest_gpu_correctness: test') { throw 'missing test' }
	'warp_status=not_run; physical correctness export only' | Set-Content -Encoding ascii (Join-Path $out 'warp-status.txt')
} finally { Pop-Location }
@("source=$source","host_blob=$($expected['crates/victory-shader/src/emit/host.rs'])","fixture_blob=$($expected['crates/victory-shader/src/emit/lower.rs'])","family=short-buffer-gpu-correctness-v1","profile=diag-fast-correctness-v1") | Set-Content -Encoding ascii (Join-Path $out 'source.txt')
(Get-FileHash (Join-Path $out 'victory-shader.exe') -Algorithm SHA256).Hash.ToLowerInvariant() | Set-Content -Encoding ascii (Join-Path $out 'binary-sha256.txt')
