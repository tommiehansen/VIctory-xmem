$ErrorActionPreference = 'Stop'
$PSNativeCommandUseErrorActionPreference = $true
$env:CARGO_INCREMENTAL = '0'
$env:VICTORY_D3D12_WARP = '1'
$source_sha = '99ffaa2a28a44e39202cb7b8468b2bb7cc1dc343'
$root = Join-Path $env:RUNNER_TEMP 'ordinary-ia-readback'
$payload = $env:CI_ARTIFACT_DIR
New-Item -ItemType Directory -Force $root,$payload | Out-Null
git init -q $root
git -C $root config core.autocrlf false
git -C $root fetch --no-tags --depth=1 https://github.com/tommiehansen/VIctory-xmem.git $source_sha
git -C $root checkout --detach FETCH_HEAD
if ((git -C $root rev-parse HEAD).Trim() -ne $source_sha) { throw 'source mismatch' }
$check = @{
  'crates/victory-gpu/src/host.rs' = '85bb59bb9e7c0ac58e476d091f6ad2a15cc492c3'
  'crates/victory-gpu/src/draw.rs' = '3410d1f68271a914ce6aa2781b93484704f6f47b'
  'crates/victory-gpu/src/shadow.rs' = 'de57615bf827e0d8094d406eb41eedb15f0cb14f'
}
foreach ($item in $check.GetEnumerator()) {
  if ((git -C $root hash-object $item.Key).Trim() -ne $item.Value) { throw ('source blob mismatch: ' + $item.Key) }
}
Push-Location $root
try {
  & rustc +stable -Vv | Set-Content -Encoding ascii (Join-Path $payload 'rustc.txt')
  $build_log = Join-Path $payload 'build.jsonl'
  & cargo +stable test --locked --release -p victory-gpu --lib --features diagnostics --no-run --message-format=json-render-diagnostics 1> $build_log
  if ($LASTEXITCODE -ne 0) { throw 'Rust test build failed' }
  $exes = @()
  Get-Content $build_log | ForEach-Object {
    try { $entry = $_ | ConvertFrom-Json } catch { $entry = $null }
    if ($entry -and $entry.reason -eq 'compiler-artifact' -and $entry.executable -and $entry.profile.test -and $entry.target.name -eq 'victory_gpu') {
      $exes += $entry.executable
    }
  }
  if ($exes.Count -ne 1 -or -not (Test-Path $exes[0])) { throw 'expected one verified test executable' }
  Copy-Item $exes[0] (Join-Path $payload 'victory-gpu.exe')
  & (Join-Path $payload 'victory-gpu.exe') ordinary_geometry_shadow_and_zero_readback --nocapture --test-threads=1 2>&1 | Tee-Object -FilePath (Join-Path $payload 'windows-exact.log')
  if ($LASTEXITCODE -ne 0) { throw 'WARP exact test failed' }
  $results = Get-Content (Join-Path $payload 'windows-exact.log') -Raw
  if ($results -notmatch 'test result: ok\. 1 passed; 0 failed') { throw 'expected one exact fixture' }
  if ([regex]::Matches($results, 'IA mode=\S+ case=').Count -ne 8) { throw 'expected eight provenance rows' }
  if ([regex]::Matches($results, 'IA_DRAW_GPU mode=').Count -ne 8) { throw 'expected eight timestamp rows' }
  foreach ($mode in @('default','host-visible')) {
    $backing = if ($mode -eq 'default') { 'two-sided-device-local' } else { 'two-sided-host-visible' }
    foreach ($i in 0..3) {
      $vertex = if ($i -eq 3) { 'zero-filled-host-visible' } else { $backing }
      $index = if ($i -eq 1 -or $i -eq 2) { $backing } else { 'none' }
      $pattern = 'IA mode=' + $mode + ' case=' + $i + ' vertex=' + $vertex + ' index=' + $index + ' cached=false bind_ns=\d+'
      if ([regex]::Matches($results,$pattern).Count -ne 1) { throw ('missing exact IA row: ' + $mode + '/' + $i) }
      $pattern = 'IA_DRAW_GPU mode=' + $mode + ' case=' + $i + ' start=(\d+) end=(\d+) freq=(\d+) ns=(\d+)'
      $rows = [regex]::Matches($results,$pattern)
      if ($rows.Count -ne 1) { throw 'missing draw timestamp row' }
      $g = $rows[0].Groups
      $start = [decimal]$g[1].Value; $end = [decimal]$g[2].Value; $freq = [decimal]$g[3].Value
      if ($start -le 0 -or $end -lt $start -or $freq -le 0 -or [math]::Floor(($end-$start)*1000000000/$freq) -ne [decimal]$g[4].Value) { throw 'invalid draw timestamp interval' }
    }
    if ([regex]::Matches($results, ('IA mode=' + $mode + ' exact_pixels=64 recording_ns=\d+ submit_wait_ns=\d+')).Count -ne 1) { throw 'missing exact readback marker' }
  }
} finally { Pop-Location }
@('source=99ffaa2a28a44e39202cb7b8468b2bb7cc1dc343', 'base=6d35379e9622b490ffcd1ff6b77da212c4554aa5', 'family=ordinary-ia-shadow-readback-v2', 'adapter=WARP-software-only') | Set-Content -Encoding ascii (Join-Path $payload 'source.txt')
