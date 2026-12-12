$ErrorActionPreference = 'Stop'
$PSNativeCommandUseErrorActionPreference = $true
$env:CARGO_INCREMENTAL = '0'
$source = '94cfc979c4d5479800acc5e5e975cde067c60a3a'
$fixture = 'cfb5f45f158f02cf2fdf2ca0b6b613a614923557'
$out = $env:CI_ARTIFACT_DIR
$root = Join-Path $env:RUNNER_TEMP 'clamp-product'
New-Item -ItemType Directory -Force $root,$out | Out-Null
git init -q $root
git -C $root config core.autocrlf false
git -C $root fetch --no-tags --depth=1 https://github.com/tommiehansen/VIctory-xmem.git $source
git -C $root checkout --detach FETCH_HEAD
if ((git -C $root rev-parse HEAD).Trim() -ne $source) { throw 'source mismatch' }
if ((git -C $root rev-parse 'HEAD:crates/victory-gpu/src/indirect.rs').Trim() -ne $fixture) { throw 'fixture mismatch' }
Push-Location $root
try {
	rustc +stable -Vv | Set-Content -Encoding ascii (Join-Path $out 'rustc.txt')
	$log = Join-Path $env:RUNNER_TEMP 'clamp-product-build.jsonl'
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
	& $exe --list | Set-Content -Encoding ascii (Join-Path $out 'test-list.txt')
	$tests = Get-Content (Join-Path $out 'test-list.txt')
	foreach ($test in @('bounded_product_clamp_isa','bounded_product_clamp_exact','bounded_product_clamp_timing')) {
		if ($tests -notcontains "indirect::tests::${test}: test") { throw "missing test $test" }
	}
	@('warp_exact_reference_run=48957681058','warp_exact_reference_source=89fbf3038bc0b5b67f693dbd0d5d3d84f8fc2e0f','scope=unchanged exact fixture and generated shader; only timing mesh kind corrected') | Set-Content -Encoding ascii (Join-Path $out 'warp-reference.txt')
} finally { Pop-Location }
@("source=$source","fixture=$fixture","family=clamp-product-v1") | Set-Content -Encoding ascii (Join-Path $out 'source.txt')
(Get-FileHash (Join-Path $out 'victory-gpu.exe') -Algorithm SHA256).Hash.ToLowerInvariant() | Set-Content -Encoding ascii (Join-Path $out 'binary-sha256.txt')
