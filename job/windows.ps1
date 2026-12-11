$ErrorActionPreference = 'Stop'
$PSNativeCommandUseErrorActionPreference = $true
$env:CARGO_INCREMENTAL = '0'
$base = 'e786c980a5d09ceaeb90e42225d102fb4ba0a2f5'
$out = $env:CI_ARTIFACT_DIR
$root = Join-Path $env:RUNNER_TEMP 'dev2-root-table-current'
New-Item -ItemType Directory -Force $root,$out | Out-Null
git init -q $root
git -C $root config core.autocrlf false
git -C $root fetch --no-tags --depth=1 https://github.com/tommiehansen/VIctory-xmem.git $base
git -C $root checkout --detach FETCH_HEAD
if ((git -C $root rev-parse HEAD).Trim() -ne $base) { throw 'source mismatch' }
$fixture = '9f432e10a6de9454cbf02ca872796d2f399c14b7'
if ((git -C $root rev-parse 'HEAD:crates/victory-gpu/src/draw.rs').Trim() -ne $fixture) { throw 'fixture mismatch' }
if ((git -C $root rev-parse 'HEAD:crates/victory-gpu/src/pipeline/host.rs').Trim() -ne 'f09ce0b3be08efbd8d97538753a9f5f62bebe2fd') { throw 'graphics fixture mismatch' }
$env:VICTORY_D3D12_WARP = '1'
Remove-Item Env:VICTORY_ROOT_TABLE_PHYSICAL -ErrorAction SilentlyContinue
Push-Location $root
try {
	rustc +stable -Vv | Set-Content -Encoding ascii (Join-Path $out 'rustc.txt')
	$log = Join-Path $env:RUNNER_TEMP 'root-table-build.jsonl'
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
	& $exe 'draw::root_table_publication_exact_identity' --exact --nocapture --test-threads=1 2>&1 | Tee-Object -FilePath (Join-Path $out 'identity.log')
	if ($LASTEXITCODE -ne 0 -or (Get-Content (Join-Path $out 'identity.log') -Raw) -notmatch 'test result: ok\. 1 passed; 0 failed;') { throw 'identity test failed' }
	foreach ($kind in @('srv','uav')) {
		& $exe "draw::root_table_publication_current_${kind}_exact" --exact --ignored --nocapture --test-threads=1 2>&1 | Tee-Object -FilePath (Join-Path $out "warp-$kind.log")
		if ($LASTEXITCODE -ne 0) { throw "WARP failed $kind" }
		$text = Get-Content (Join-Path $out "warp-$kind.log") -Raw
		if ($kind -eq 'srv' -and [regex]::Matches($text,'ROOT_TABLE_DEFERRED_COPY_EXACT baseline_hits=0 candidate_hits=255').Count -ne 1) { throw 'missing deferred copy exact result' }
		$count = if ($kind -eq 'srv') { 6 } else { 7 }
		$tag = if ($kind -eq 'srv') { 'table' } else { 'uav' }
		if ([regex]::Matches($text,"ROOT_TABLE_BATCHED_NULL_EXACT kind=$tag baseline_hits=0 candidate_hits=255").Count -ne 1) { throw "missing batched null exact $kind" }
		if ([regex]::Matches($text,'ROOT_TABLE_CURRENT_EXACT kind=').Count -ne $count -or $text -notmatch 'test result: ok\. 1 passed; 0 failed;') { throw "incomplete WARP matrix $kind" }
	}
	& $exe 'pipeline::host::tests::root_table_graphics_bind_exact' --exact --ignored --nocapture --test-threads=1 2>&1 | Tee-Object -FilePath (Join-Path $out 'warp-graphics.log')
	if ($LASTEXITCODE -ne 0) { throw 'graphics State::bind failed' }
	$text = Get-Content (Join-Path $out 'warp-graphics.log') -Raw
	if ([regex]::Matches($text,'ROOT_TABLE_GRAPHICS_BIND_EXACT case=').Count -ne 6 -or $text -notmatch 'test result: ok\. 1 passed; 0 failed;') { throw 'incomplete graphics matrix' }
	& $exe 'pipeline::host::tests::root_table_mesh_bind_exact' --exact --ignored --nocapture --test-threads=1 2>&1 | Tee-Object -FilePath (Join-Path $out 'warp-mesh.log')
	if ($LASTEXITCODE -ne 0) { throw 'mesh State::bind failed' }
	$text = Get-Content (Join-Path $out 'warp-mesh.log') -Raw
	$rows = [regex]::Matches($text,'ROOT_TABLE_MESH_BIND_EXACT case=').Count
	$unsupported = [regex]::Matches($text,'ROOT_TABLE_MESH_BIND_UNSUPPORTED').Count
	if ((($rows -ne 6 -or $unsupported -ne 0) -and ($rows -ne 0 -or $unsupported -ne 1)) -or $text -notmatch 'test result: ok\. 1 passed; 0 failed;') { throw 'incomplete mesh matrix' }
} finally { Pop-Location }
@("source=$base","fixture=$fixture","family=root-table-publication-current-v1") | Set-Content -Encoding ascii (Join-Path $out 'source.txt')
(Get-FileHash (Join-Path $out 'victory-gpu.exe') -Algorithm SHA256).Hash.ToLowerInvariant() | Set-Content -Encoding ascii (Join-Path $out 'binary-sha256.txt')
