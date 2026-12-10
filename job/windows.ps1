$ErrorActionPreference = 'Stop'
$PSNativeCommandUseErrorActionPreference = $true
$env:CARGO_INCREMENTAL = '0'
$env:VICTORY_D3D12_WARP = '1'
$source_sha = 'a7f54cdde1cba33e012a161cb270571dc78f8701'
$root = Join-Path $env:RUNNER_TEMP 'joinable-v5-export'
$payload = $env:CI_ARTIFACT_DIR
New-Item -ItemType Directory -Force $root,$payload | Out-Null
git init -q $root
git -C $root config core.autocrlf false
git -C $root fetch --no-tags --depth=1 https://github.com/tommiehansen/VIctory-xmem.git $source_sha
if ($LASTEXITCODE -ne 0) { throw 'source fetch failed' }
git -C $root checkout --detach FETCH_HEAD
if ($LASTEXITCODE -ne 0 -or (git -C $root rev-parse HEAD).Trim() -ne $source_sha) { throw 'source SHA mismatch' }
$check = @{
  'crates/victory-gpu/src/host.rs' = 'cfd5bbdc51a268f655a23c70beee4b5db482cf9b'
  'crates/victory-gpu/src/list.rs' = '897e8662b8d40752cba04d36d2bb2269778356fa'
  'crates/victory-gpu/src/queue/behind.rs' = 'ad1a880a5285ff3c31ece8787306d9d17c458795'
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
  & (Join-Path $payload 'victory-gpu.exe') joinable_real_jobs --nocapture --test-threads=1 2>&1 | Tee-Object -FilePath (Join-Path $payload 'windows-exact.log')
  if ($LASTEXITCODE -ne 0) { throw 'hosted Windows/WARP exact source check failed' }
  $results = Get-Content (Join-Path $payload 'windows-exact.log') -Raw
  if ($results -notmatch 'test result: ok\. 4 passed; 0 failed') { throw 'expected three real job tests' }
  if ($results -notmatch 'JOINABLE_REAL_JOB_AB_COMPLETE' -or $results -notmatch 'JOINABLE_REAL_JOB_CROSS_QUEUE_EXACT_PASS' -or $results -notmatch 'JOINABLE_REAL_JOB_DEPENDENT_FILL_REJECT_PASS' -or $results -notmatch 'JOINABLE_REAL_JOB_THREE_QUEUE_EXACT_PASS') { throw 'missing exact test marker' }
} finally { Pop-Location }
@('source=a7f54cdde1cba33e012a161cb270571dc78f8701', 'base=7ea84bb15bdf35a1c13de07e5eb8ddbabe06c312', 'host=cfd5bbdc51a268f655a23c70beee4b5db482cf9b', 'list=897e8662b8d40752cba04d36d2bb2269778356fa', 'behind=ad1a880a5285ff3c31ece8787306d9d17c458795', 'family=joinable-real-job-bazzite-radv-v5') | Set-Content -Encoding ascii (Join-Path $payload 'source.txt')
