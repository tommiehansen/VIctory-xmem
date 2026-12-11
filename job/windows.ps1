$ErrorActionPreference = 'Stop'
$PSNativeCommandUseErrorActionPreference = $true
$env:CARGO_INCREMENTAL = '0'
$env:VICTORY_D3D12_WARP = '1'
$source_sha = '7716423a9648ccfe98ce742e42cc0ebf6e068679'
$root = Join-Path $env:RUNNER_TEMP 'ordinary-ia-readback'
$payload = $env:CI_ARTIFACT_DIR
New-Item -ItemType Directory -Force $root,$payload | Out-Null
git init -q $root
git -C $root config core.autocrlf false
git -C $root fetch --no-tags --depth=1 https://github.com/tommiehansen/VIctory-xmem.git $source_sha
git -C $root checkout --detach FETCH_HEAD
if ((git -C $root rev-parse HEAD).Trim() -ne $source_sha) { throw 'source mismatch' }
$check = @{
  'crates/victory-gpu/src/draw.rs' = '6b604f2de92d1e3ab11dae456ea7637d5231f65f'
  'crates/victory-gpu/src/shadow.rs' = '5976daace4ad7324d01b970660b1e7f3797475df'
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
  if ([regex]::Matches($results, 'IA case=').Count -ne 4) { throw 'expected four provenance rows' }
  foreach ($i in 0..2) {
    if ($results -notmatch ('IA case=' + $i + ' vertex=two-sided-(device-local|host-visible) index=' + $(if ($i -eq 0) { 'none' } else { 'two-sided-(device-local|host-visible)' }))) { throw ('missing ordinary IA row ' + $i) }
  }
  if ($results -notmatch 'IA case=3 vertex=zero-filled-host-visible index=none') { throw 'zero-source activation missing' }
  if ([regex]::Matches($results, 'IA exact_pixels=64 recording_ns=\d+ submit_wait_ns=\d+').Count -ne 1) { throw 'readback evidence missing' }
} finally { Pop-Location }
@('source=7716423a9648ccfe98ce742e42cc0ebf6e068679', 'base=6d35379e9622b490ffcd1ff6b77da212c4554aa5', 'family=ordinary-ia-shadow-readback-v1', 'adapter=WARP-software-only') | Set-Content -Encoding ascii (Join-Path $payload 'source.txt')
