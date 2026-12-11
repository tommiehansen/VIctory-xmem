$ErrorActionPreference = 'Stop'
$PSNativeCommandUseErrorActionPreference = $true
$env:CARGO_INCREMENTAL = '0'
$env:VICTORY_D3D12_WARP = '1'
$source_sha = 'bdbcb7b49ccc093470c70a72c78786f2a55f7cdc'
$root = Join-Path $env:RUNNER_TEMP 'shadow-staging-reuse'
$payload = $env:CI_ARTIFACT_DIR
New-Item -ItemType Directory -Force $root,$payload | Out-Null
git init -q $root
git -C $root config core.autocrlf false
git -C $root fetch --no-tags --depth=1 https://github.com/tommiehansen/VIctory-xmem.git $source_sha
git -C $root checkout --detach FETCH_HEAD
if ((git -C $root rev-parse HEAD).Trim() -ne $source_sha) { throw 'source mismatch' }
$check = @{
  'crates/victory-gpu/src/shadow.rs' = '0cf126bad1d7d392f73ba3c8035fb35dae155d1c'
  'crates/victory-gpu/src/host.rs' = '76aba3f4d306986c7c77844ee0e73280ce34fe8b'
  'crates/victory-gpu/src/shadow/staging_pool.rs' = 'eee5a993afe1ed9542b54142240c5d6c3c8fe132'
  'crates/victory-gpu/src/shadow/staging_reuse.rs' = '843d6e9e1f885f4f6389bcc34de20188ebe7bdfc'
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
  foreach ($name in @('staging_retirement_and_zero_oracle', 'staging_reuse_smoke')) {
    $log = Join-Path $payload "$name.log"
    & (Join-Path $payload 'victory-gpu.exe') --exact "shadow::staging_reuse::$name" --nocapture --test-threads=1 2>&1 | Tee-Object -FilePath $log
    if ($LASTEXITCODE -ne 0) { throw "WARP staging test failed: $name" }
    $results = Get-Content $log -Raw
    if ($results -notmatch 'test result: ok\. 1 passed; 0 failed') { throw "test absent: $name" }
    if ($name -eq 'staging_retirement_and_zero_oracle') {
      if ($results -notmatch 'STAGING_LIFETIME_PASS arc=1 com=1 retired=1 exact_size=1 zero_bytes=65536 fresh_id=1') { throw 'lifetime evidence absent' }
    } else {
      if ([regex]::Matches($results, 'STAGING_PAIR size=65536 count=4 .*exact_bytes=262144').Count -ne 8) { throw 'eight exact paired smoke rows required' }
    }
  }
} finally { Pop-Location }
@('source=bdbcb7b49ccc093470c70a72c78786f2a55f7cdc', 'base=8ee35728a6fb9b13e3bd3e45c0861f0ee15a3451', 'family=shadow-staging-reuse-v1', 'adapter=WARP-software-only') | Set-Content -Encoding ascii (Join-Path $payload 'source.txt')
