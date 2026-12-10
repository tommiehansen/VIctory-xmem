$ErrorActionPreference = 'Stop'
$PSNativeCommandUseErrorActionPreference = $true
$env:CARGO_INCREMENTAL = '0'
$env:VICTORY_D3D12_WARP = '1'
$source_sha = 'd10cb6c9ebc88c04555ead80c0970e33d0c825f6'
$root = Join-Path $env:RUNNER_TEMP 'descriptor-lock-activation'
$payload = $env:CI_ARTIFACT_DIR
New-Item -ItemType Directory -Force $root,$payload | Out-Null
git init -q $root
git -C $root config core.autocrlf false
git -C $root fetch --no-tags --depth=1 https://github.com/tommiehansen/VIctory-xmem.git $source_sha
if ($LASTEXITCODE -ne 0) { throw 'source fetch failed' }
git -C $root checkout --detach FETCH_HEAD
if ($LASTEXITCODE -ne 0 -or (git -C $root rev-parse HEAD).Trim() -ne $source_sha) { throw 'source SHA mismatch' }
$check = @{
  'crates/victory-gpu/src/descriptor.rs' = '956d3a08c72f674b2d5b592c19e75c2f67cd4828'
  'crates/victory-gpu/src/descriptor/host.rs' = '77a815fb0a6dc99037a9eec382d4ebd4e2e735c4'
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
  & (Join-Path $payload 'victory-gpu.exe') descriptor_lock_real_activation --nocapture --test-threads=1 2>&1 | Tee-Object -FilePath (Join-Path $payload 'windows-exact.log')
  if ($LASTEXITCODE -ne 0) { throw 'hosted Windows/WARP exact source check failed' }
  $results = Get-Content (Join-Path $payload 'windows-exact.log') -Raw
  if ($results -notmatch 'test result: ok\. 1 passed; 0 failed') { throw 'expected one real descriptor test' }
  if ($results -notmatch 'DESCRIPTOR_LOCK_REAL_EXACT_PASS rows=16') { throw 'missing exact descriptor marker' }
  if ([regex]::Matches($results, 'DESCRIPTOR_LOCK_RAW heaps=').Count -ne 16) { throw 'expected 16 raw descriptor rows' }
} finally { Pop-Location }
@('source=d10cb6c9ebc88c04555ead80c0970e33d0c825f6', 'base=6d35379e9622b490ffcd1ff6b77da212c4554aa5', 'descriptor=956d3a08c72f674b2d5b592c19e75c2f67cd4828', 'host=77a815fb0a6dc99037a9eec382d4ebd4e2e735c4', 'family=descriptor-real-mirror-activation-v1') | Set-Content -Encoding ascii (Join-Path $payload 'source.txt')
