$ErrorActionPreference = 'Stop'
$PSNativeCommandUseErrorActionPreference = $true
$env:CARGO_INCREMENTAL = '0'
$env:VICTORY_D3D12_WARP = '1'
$source_sha = '5115891158cde5ee753edaf0479967f082c5f022'
$root = Join-Path $env:RUNNER_TEMP 'joinable-v12-timing'
$payload = $env:CI_ARTIFACT_DIR
New-Item -ItemType Directory -Force $root,$payload | Out-Null
git init -q $root
git -C $root config core.autocrlf false
git -C $root fetch --no-tags --depth=1 https://github.com/tommiehansen/VIctory-xmem.git $source_sha
if ($LASTEXITCODE -ne 0) { throw 'source fetch failed' }
git -C $root checkout --detach FETCH_HEAD
if ($LASTEXITCODE -ne 0 -or (git -C $root rev-parse HEAD).Trim() -ne $source_sha) { throw 'source SHA mismatch' }
$check = @{
  'crates/victory-gpu/src/host.rs' = 'edaa9aec9f588b6c909f23983ef305c16a52397d'
  'crates/victory-gpu/src/list.rs' = '23f30cdf249841b500c6610fbdc552ca71ebcf81'
  'crates/victory-gpu/src/queue/behind.rs' = '35362addea300f9f9a99a17a2660e921fdd4924f'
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
  if ($results -notmatch 'test result: ok\. 5 passed; 0 failed') { throw 'expected five real job tests' }
  if ($results -notmatch 'JOINABLE_REAL_JOB_TWO_WRITES_HAZARD_EXACT_PASS' -or $results -notmatch 'JOINABLE_REAL_JOB_AB_COMPLETE' -or $results -notmatch 'JOINABLE_REAL_JOB_CROSS_QUEUE_EXACT_PASS' -or $results -notmatch 'JOINABLE_REAL_JOB_DEPENDENT_FILL_REJECT_PASS' -or $results -notmatch 'JOINABLE_REAL_JOB_THREE_QUEUE_EXACT_PASS') { throw 'missing exact test marker' }
  if ($results -notmatch 'JOINABLE_V9_BOUNDARY_PASS cases=17') { throw 'missing V9 boundary checks' }
  if ($results -notmatch 'JOINABLE_V10_BOUNDARY_PASS cases=4') { throw 'missing V10 boundary checks' }
  if ($results -notmatch 'JOINABLE_V11_BOUNDARY_PASS cases=14') { throw 'missing V11 boundary checks' }
} finally { Pop-Location }
@('source=5115891158cde5ee753edaf0479967f082c5f022', 'base=fd3fb8f369c5a43ed9776654340a38454c40a28b', 'host=edaa9aec9f588b6c909f23983ef305c16a52397d', 'list=23f30cdf249841b500c6610fbdc552ca71ebcf81', 'behind=35362addea300f9f9a99a17a2660e921fdd4924f', 'family=joinable-real-job-balanced-v12') | Set-Content -Encoding ascii (Join-Path $payload 'source.txt')
