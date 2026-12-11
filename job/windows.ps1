$ErrorActionPreference = 'Stop'
$PSNativeCommandUseErrorActionPreference = $true
$env:CARGO_INCREMENTAL = '0'
$env:VICTORY_D3D12_WARP = '1'
$source_sha = 'e39b6f62fba3ea723247b141a33a3b6201eab52c'
$root = Join-Path $env:RUNNER_TEMP 'texture-watch-diagnostic'
$payload = $env:CI_ARTIFACT_DIR
New-Item -ItemType Directory -Force $root,$payload | Out-Null
git init -q $root
git -C $root config core.autocrlf false
git -C $root fetch --no-tags --depth=1 https://github.com/tommiehansen/VIctory-xmem.git $source_sha
git -C $root checkout --detach FETCH_HEAD
if ((git -C $root rev-parse HEAD).Trim() -ne $source_sha) { throw 'source mismatch' }
$check = @{
  'crates/victory-gpu/src/watch.rs' = '64e2e902abfb3c5793a9bc2ea817c1d461968896'
  'crates/victory-gpu/src/texture.rs' = '1eede39b7b8d66bb56a83fa730b4a6d3df598b0d'
  'crates/victory-gpu/src/texture/watch_diagnostic.rs' = '885b94585a607b578acb5d8a8bab773db82e9888'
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
  $log = Join-Path $payload 'texture-watch.log'
  & (Join-Path $payload 'victory-gpu.exe') --exact 'texture::watch_diagnostic::texture_watch_actual_refresh_diagnostic' --nocapture --test-threads=1 2>&1 | Tee-Object -FilePath $log
  if ($LASTEXITCODE -ne 0) { throw 'texture watch diagnostic failed' }
  $results = Get-Content $log -Raw
  if ($results -notmatch 'test result: ok\. 1 passed; 0 failed') { throw 'test absent' }
  if ([regex]::Matches($results, 'TEX_WATCH_DIAG kind=').Count -ne 68) { throw '68 exact diagnostic rows required' }
} finally { Pop-Location }
@('source=e39b6f62fba3ea723247b141a33a3b6201eab52c', 'base=8ee35728a6fb9b13e3bd3e45c0861f0ee15a3451', 'family=texture-watch-diagnostic-v1', 'adapter=WARP-software-only') | Set-Content -Encoding ascii (Join-Path $payload 'source.txt')
