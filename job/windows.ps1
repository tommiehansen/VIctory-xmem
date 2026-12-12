$ErrorActionPreference = 'Stop'
$PSNativeCommandUseErrorActionPreference = $true
$source_sha = '042698e8d79e562e0955c380ded515283e3a9a65'
$root = Join-Path $env:RUNNER_TEMP 'dev8-cardroom-census'
$payload = $env:CI_ARTIFACT_DIR
New-Item -ItemType Directory -Force $root,$payload | Out-Null
git init -q $root
git -C $root config core.autocrlf false
git -C $root fetch --no-tags --depth=1 https://github.com/tommiehansen/VIctory-xmem.git $source_sha
git -C $root checkout --detach FETCH_HEAD
if ((git -C $root rev-parse HEAD).Trim() -ne $source_sha) { throw 'source mismatch' }
if ((git -C $root hash-object crates/victory-gpu/src/card_pool.rs).Trim() -ne '61df6d367f04a446a7e75a05d45c08cf57548b8b') { throw 'card pool blob mismatch' }
if ((git -C $root hash-object crates/victory-gpu/src/host.rs).Trim() -ne '92ff2196596155b46179b66d6ae6e337c96787a0') { throw 'host reporter blob mismatch' }
$env:VICTORY_D3D12_WARP = '1'
Push-Location $root
try {
  & rustc +stable -Vv | Set-Content -Encoding ascii (Join-Path $payload 'rustc.txt')
  $build = Join-Path $payload 'gpu-build.jsonl'
  & cargo +stable test --locked --profile diag -p victory-gpu --lib --features diagnostics --no-run --message-format=json-render-diagnostics 1> $build
  if ($LASTEXITCODE -ne 0) { throw 'Dev8 diagnostic compile failed' }
  $exes = @()
  Get-Content $build | ForEach-Object {
    try { $item = $_ | ConvertFrom-Json } catch { $item = $null }
    if ($item -and $item.reason -eq 'compiler-artifact' -and $item.executable -and $item.profile.test -and $item.target.name -eq 'victory_gpu') { $exes += $item.executable }
  }
  if ($exes.Count -ne 1 -or -not (Test-Path $exes[0])) { throw 'expected single test exe' }
  $binary = Join-Path $payload 'victory-gpu.exe'
  Copy-Item $exes[0] $binary
  $test_name = 'card_pool::tests::room_census_histogram_reports_upper_bound_for_long_tail'
  $available = & $binary --list
  if ($LASTEXITCODE -ne 0 -or -not ($available -contains "$($test_name): test")) { throw 'missing exact census test' }
  $test_log = Join-Path $payload 'room-census.txt'
  & $binary $test_name --exact --nocapture --test-threads=1 | Tee-Object -FilePath $test_log
  if ($LASTEXITCODE -ne 0) { throw 'census quantile test failed' }
  if (-not (Select-String -Quiet -SimpleMatch 'test result: ok. 1 passed; 0 failed;' $test_log)) { throw 'incomplete histogram test' }
  Write-Output 'DEV8_CARD_ROOM_CENSUS_COMPILE_PASS tests=1'
} finally { Pop-Location }
@('source=042698e8d79e562e0955c380ded515283e3a9a65','base=6d35379e9622b490ffcd1ff6b77da212c4554aa5','family=dev8-card-pool-activation-census-v1','profile=diag-fast-correctness-v1','scope=diagnostics-only') | Set-Content -Encoding ascii (Join-Path $payload 'source.txt')
