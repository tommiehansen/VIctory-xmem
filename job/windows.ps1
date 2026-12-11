$ErrorActionPreference = 'Stop'
$PSNativeCommandUseErrorActionPreference = $true
$env:CARGO_INCREMENTAL = '0'
$env:VICTORY_D3D12_WARP = '1'
$source_sha = '61e53c5335643e79ff3d023083f63f08e853479d'
$root = Join-Path $env:RUNNER_TEMP 'dev7-submission-membership-fixed'
$payload = $env:CI_ARTIFACT_DIR
New-Item -ItemType Directory -Force $root,$payload | Out-Null
git init -q $root
git -C $root config core.autocrlf false
git -C $root fetch --no-tags --depth=1 https://github.com/tommiehansen/VIctory-xmem.git $source_sha
git -C $root checkout --detach FETCH_HEAD
if ((git -C $root rev-parse HEAD).Trim() -ne $source_sha) { throw 'source mismatch' }
if ((git -C $root hash-object 'crates/victory-gpu/src/list.rs').Trim() -ne '6146f2723b13bfbabb1b41f603c8fd9512058035') { throw 'real submission fixture blob mismatch' }
Push-Location $root
try {
  & rustc +stable -Vv | Set-Content -Encoding ascii (Join-Path $payload 'rustc.txt')
  $build = Join-Path $payload 'gpu-build.jsonl'
  & cargo +stable test --locked --release -p victory-gpu --lib --features diagnostics --no-run --message-format=json-render-diagnostics 1> $build
  if ($LASTEXITCODE -ne 0) { throw 'victory-gpu actual submission compile failed' }
  $exes = @()
  Get-Content $build | ForEach-Object {
    try { $item = $_ | ConvertFrom-Json } catch { $item = $null }
    if ($item -and $item.reason -eq 'compiler-artifact' -and $item.executable -and $item.profile.test -and $item.target.name -eq 'victory_gpu') { $exes += $item.executable }
  }
  if ($exes.Count -ne 1 -or -not (Test-Path $exes[0])) { throw 'expected single test exe' }
  $binary = Join-Path $payload 'victory-gpu.exe'
  Copy-Item $exes[0] $binary
  $test = 'list::submission_membership_baseline_tests::real_detach_membership_profile'
  $log = Join-Path $payload 'submission-membership-real.log'
  & $binary --exact $test --ignored --nocapture --test-threads=1 2>&1 | Tee-Object -FilePath $log
  if ($LASTEXITCODE -ne 0) { throw 'real membership profiling failed' }
  $result = Get-Content $log -Raw
  if ($result -notmatch 'test result: ok\. 1 passed; 0 failed') { throw 'real membership test absent' }
  $rows = [regex]::Matches($result, 'SUBMISSION_MEMBERSHIP_BASELINE scenario=(?:unique|half_repeated|all_repeated|null_mixed) unique=(?:1|2|4|8|16|32|64|128) total=\d+ duplicates=\d+ nulls=\d+ detach_ns=\d+ parts_ns=\d+ exact=1')
  if ($rows.Count -ne 32) { throw ('expected 32 real membership rows, got ' + $rows.Count) }
} finally { Pop-Location }
@('source=61e53c5335643e79ff3d023083f63f08e853479d','production=6d35379e9622b490ffcd1ff6b77da212c4554aa5','base=6d35379e9622b490ffcd1ff6b77da212c4554aa5','family=submission-membership-baseline-v1','adapter=Windows-WARP-real-device') | Set-Content -Encoding ascii (Join-Path $payload 'source.txt')
