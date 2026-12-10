$ErrorActionPreference = 'Stop'
$PSNativeCommandUseErrorActionPreference = $true
$env:CARGO_INCREMENTAL = '0'
$env:VICTORY_D3D12_WARP = '1'
$source_sha = '895398089106916df7e9de8e8ab2653ceb5cf067'
$root = Join-Path $env:RUNNER_TEMP 'readback-epoch-activation'
$payload = $env:CI_ARTIFACT_DIR
New-Item -ItemType Directory -Force $root,$payload | Out-Null
git init -q $root
git -C $root config core.autocrlf false
git -C $root fetch --no-tags --depth=1 https://github.com/tommiehansen/VIctory-xmem.git $source_sha
if ($LASTEXITCODE -ne 0) { throw 'source fetch failed' }
git -C $root checkout --detach FETCH_HEAD
if ($LASTEXITCODE -ne 0 -or (git -C $root rev-parse HEAD).Trim() -ne $source_sha) { throw 'source SHA mismatch' }
$check = @{
  'crates/victory-gpu/src/host.rs' = 'ad52629b52b837228ec1ba131a376e93a3d1a499'
  'crates/victory-gpu/src/list.rs' = 'eb313c9be176b75d39a8fdae687d65e90a95d1f6'
}
foreach ($item in $check.GetEnumerator()) {
  if ((git -C $root hash-object $item.Key).Trim() -ne $item.Value) { throw ('source blob mismatch: ' + $item.Key) }
}
Push-Location $root
try {
  $build_log = Join-Path $payload 'build.jsonl'
  & cargo +stable test --locked --release -p victory-gpu --lib --features diagnostics --no-run --message-format=json-render-diagnostics 1> $build_log
  if ($LASTEXITCODE -ne 0) { throw 'Rust test binary build failed' }
  $exes = @()
  Get-Content $build_log | ForEach-Object {
    try { $entry = $_ | ConvertFrom-Json } catch { $entry = $null }
    if ($entry -and $entry.reason -eq 'compiler-artifact' -and $entry.executable -and $entry.profile.test -and $entry.target.name -eq 'victory_gpu') {
      $exes += $entry.executable
    }
  }
  if ($exes.Count -ne 1 -or -not (Test-Path $exes[0])) { throw 'expected one verified victory-gpu test executable' }
  Copy-Item $exes[0] (Join-Path $payload 'victory-gpu.exe')
  & (Join-Path $payload 'victory-gpu.exe') readback_epoch_real_activation --nocapture --test-threads=1 2>&1 | Tee-Object -FilePath (Join-Path $payload 'windows-exact.log')
  if ($LASTEXITCODE -ne 0) { throw 'hosted Windows/WARP exact source check failed' }
  $results = Get-Content (Join-Path $payload 'windows-exact.log') -Raw
  if ($results -notmatch 'test result: ok\. 1 passed; 0 failed') { throw 'expected one real readback test' }
  if ($results -notmatch 'READBACK_EPOCH_REAL_EXACT_PASS rows=72 regions=984 bytes=64487424') { throw 'missing full exact readback marker' }
  if ([regex]::Matches($results, 'READBACK_EPOCH_RAW mode=').Count -ne 72) { throw 'expected 72 raw readback rows' }
} finally { Pop-Location }
@('source=895398089106916df7e9de8e8ab2653ceb5cf067', 'base=6d35379e9622b490ffcd1ff6b77da212c4554aa5', 'host=ad52629b52b837228ec1ba131a376e93a3d1a499', 'list=eb313c9be176b75d39a8fdae687d65e90a95d1f6', 'family=readback-real-epochs-v1') | Set-Content -Encoding ascii (Join-Path $payload 'source.txt')
