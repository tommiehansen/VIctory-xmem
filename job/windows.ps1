$ErrorActionPreference = 'Stop'
$PSNativeCommandUseErrorActionPreference = $true
$source_sha = 'dc9c01283d4632e1279b6fc6b7f49ff67612f2aa'
$root = Join-Path $env:RUNNER_TEMP 'dev8-bit-run-release'
$payload = $env:CI_ARTIFACT_DIR
New-Item -ItemType Directory -Force $root,$payload | Out-Null
git init -q $root
git -C $root config core.autocrlf false
git -C $root fetch --no-tags --depth=1 https://github.com/tommiehansen/VIctory-xmem.git $source_sha
git -C $root checkout --detach FETCH_HEAD
if ((git -C $root rev-parse HEAD).Trim() -ne $source_sha) { throw 'source mismatch' }
if ((git -C $root hash-object crates/victory-gpu/src/card_pool.rs).Trim() -ne '58e244b2aaca2e119b5202fad66cf84f975cc0b0') { throw 'card pool blob mismatch' }
if ((git -C $root hash-object crates/victory-gpu/src/host.rs).Trim() -ne '8b06c2589021c58e83bcc3816c3ea34a580e1400') { throw 'host reporter blob mismatch' }
$env:VICTORY_D3D12_WARP = '1'
Push-Location $root
try {
  & rustc +stable -Vv | Set-Content -Encoding ascii (Join-Path $payload 'rustc.txt')
  $build = Join-Path $payload 'gpu-build.jsonl'
  & cargo +stable test --locked --release -p victory-gpu --lib --no-run --message-format=json-render-diagnostics 1> $build
  if ($LASTEXITCODE -ne 0) { throw 'Dev8 release compile failed' }
  $exes = @()
  Get-Content $build | ForEach-Object {
    try { $item = $_ | ConvertFrom-Json } catch { $item = $null }
    if ($item -and $item.reason -eq 'compiler-artifact' -and $item.executable -and $item.profile.test -and $item.target.name -eq 'victory_gpu') { $exes += $item.executable }
  }
  if ($exes.Count -ne 1 -or -not (Test-Path $exes[0])) { throw 'expected single test exe' }
  $binary = Join-Path $payload 'victory-gpu.exe'
  Copy-Item $exes[0] $binary
  $env:VICTORY_CARD_POOL = '1'
  $env:VICTORY_DEV8_SCREEN = '1'
  $test_log = Join-Path $payload 'bit-run-screen.txt'
  & $binary 'card_pool::bit_run_tests::first_free_run_exact' --exact --nocapture --test-threads=1 2>&1 | Tee-Object -FilePath $test_log
  if ($LASTEXITCODE -ne 0) { throw 'mask parity failed' }
  if (-not (Select-String -Quiet -SimpleMatch 'DEV8_BIT_RUN_EXACT masks=400000' $test_log)) { throw 'missing exact masks' }
  $pair_log = Join-Path $payload 'bit-run-pairs.txt'
  & $binary 'card_pool::bit_run_tests::dev8_bit_run_paired' --exact --ignored --nocapture --test-threads=1 2>&1 | Tee-Object -FilePath $pair_log
  if ($LASTEXITCODE -ne 0) { throw 'allocation parity failed' }
  if (-not (Select-String -Quiet -SimpleMatch 'DEV8_BIT_RUN_PAIRED_PASS' $pair_log)) { throw 'missing paired result' }
  if (@(Select-String -SimpleMatch 'DEV8_BIT_RUN_PAIR resident=' $pair_log).Count -ne 4) { throw 'missing paired rows' }
  $pool_log = Join-Path $payload 'card-pool-regressions.txt'
  & $binary 'card_pool::tests' --nocapture --test-threads=1 2>&1 | Tee-Object -FilePath $pool_log
  if ($LASTEXITCODE -ne 0) { throw 'card pool regression tests failed' }
  if (-not (Select-String -Quiet -Pattern 'test result: ok\. [1-9][0-9]* passed; 0 failed;' $pool_log)) { throw 'missing pool regression result' }
  Write-Output 'DEV8_BIT_RUN_WARP_PASS'
} finally { Pop-Location }
@('source=dc9c01283d4632e1279b6fc6b7f49ff67612f2aa','base=6d35379e9622b490ffcd1ff6b77da212c4554aa5','family=dev8-bit-run-paired-v1','profile=release','scope=release-qualification') | Set-Content -Encoding ascii (Join-Path $payload 'source.txt')
