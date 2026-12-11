$ErrorActionPreference = 'Stop'
$PSNativeCommandUseErrorActionPreference = $true
$env:CARGO_INCREMENTAL = '0'
$env:VICTORY_D3D12_WARP = '1'
$source_sha = '50dcb02455211c0cfdd11f4642c3d3645858bd95'
$root = Join-Path $env:RUNNER_TEMP 'ordinary-ia-readback'
$payload = $env:CI_ARTIFACT_DIR
New-Item -ItemType Directory -Force $root,$payload | Out-Null
git init -q $root
git -C $root config core.autocrlf false
git -C $root fetch --no-tags --depth=1 https://github.com/tommiehansen/VIctory-xmem.git $source_sha
git -C $root checkout --detach FETCH_HEAD
if ((git -C $root rev-parse HEAD).Trim() -ne $source_sha) { throw 'source mismatch' }
$check = @{
  'crates/victory-gpu/src/shadow.rs' = '8aad45fb3fc524ea522c3f9011843429fa59d488'
  'crates/victory-gpu/src/shadow/allocation_churn.rs' = 'ad5d9f5462c65f2fb0d6dc7504bbadd589e2a3f8'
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
  & (Join-Path $payload 'victory-gpu.exe') --exact shadow::allocation_churn::shadow_allocation_churn_smoke --nocapture --test-threads=1 2>&1 | Tee-Object -FilePath (Join-Path $payload 'windows-exact.log')
  if ($LASTEXITCODE -ne 0) { throw 'WARP allocation smoke failed' }
  $results = Get-Content (Join-Path $payload 'windows-exact.log') -Raw
  if ($results -notmatch 'test result: ok\. 1 passed; 0 failed') { throw 'expected one exact fixture' }
  if ($results -notmatch 'SHADOW_ALLOC size=65536 count=4 rep=0 local=\d+ shared_alloc=\d+ card_alloc=\d+ find_ns=\d+ warm_ns=\d+ record_ns=\d+ submit_ns=\d+ exact_bytes=262144') { throw 'missing exact allocation row' }
} finally { Pop-Location }
@('source=50dcb02455211c0cfdd11f4642c3d3645858bd95', 'base=8ee35728a6fb9b13e3bd3e45c0861f0ee15a3451', 'family=shadow-ordinary-allocation-churn-v1', 'adapter=WARP-software-only') | Set-Content -Encoding ascii (Join-Path $payload 'source.txt')
