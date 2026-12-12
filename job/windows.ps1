$ErrorActionPreference = 'Stop'
$PSNativeCommandUseErrorActionPreference = $true
$source_sha = 'b402ef92f36f81d375002cd065e3e984c24be4bd'
$root = Join-Path $env:RUNNER_TEMP 'dev40-host-pingpong'
$payload = $env:CI_ARTIFACT_DIR
New-Item -ItemType Directory -Force $root,$payload | Out-Null
git init -q $root
git -C $root config core.autocrlf false
git -C $root fetch --no-tags --depth=1 https://github.com/tommiehansen/VIctory-xmem.git $source_sha
git -C $root checkout --detach FETCH_HEAD
if ((git -C $root rev-parse HEAD).Trim() -ne $source_sha) { throw 'source mismatch' }
if ((git -C $root hash-object crates/victory-gpu/src/queue/behind.rs).Trim() -ne '85111528d0669673eb7a898da64ab24e9b1fad49') { throw 'queue fixture mismatch' }
if ((git -C $root hash-object crates/victory-gpu/src/list.rs).Trim() -ne 'ff8c50be0189c59325cb784fa45494c38461fdc1') { throw 'list fixture mismatch' }
$env:VICTORY_D3D12_WARP = '1'
$env:VICTORY_JOIN_OPPORTUNITY_CENSUS = '1'
Push-Location $root
try {
  & rustc +stable -Vv | Set-Content -Encoding ascii (Join-Path $payload 'rustc.txt')
  $build = Join-Path $payload 'gpu-build.jsonl'
  & cargo +stable test --locked --profile diag -p victory-gpu --lib --features diagnostics --no-run --message-format=json-render-diagnostics 1> $build
  if ($LASTEXITCODE -ne 0) { throw 'Dev40 diagnostic compile failed' }
  $exes = @()
  Get-Content $build | ForEach-Object {
    try { $item = $_ | ConvertFrom-Json } catch { $item = $null }
    if ($item -and $item.reason -eq 'compiler-artifact' -and $item.executable -and $item.profile.test -and $item.target.name -eq 'victory_gpu') { $exes += $item.executable }
  }
  if ($exes.Count -ne 1 -or -not (Test-Path $exes[0])) { throw 'expected single test exe' }
  $binary = Join-Path $payload 'victory-gpu.exe'
  Copy-Item $exes[0] $binary
  $available = & $binary --list
  if ($LASTEXITCODE -ne 0) { throw 'test inventory missing' }
  $available | Set-Content -Encoding ascii (Join-Path $payload 'tests.txt')
  $guard = @($available | Where-Object { $_ -match '(join_opportunity::tests::.*|join_census_uses_each_first_queue_head_before_present): test$' })
  if ($guard.Count -ne 3) { throw 'expected 3 Dev40 guard tests' }
  $fixture = @($available | Where-Object { $_ -match 'dev40_host_queue_ping_pong: test$' })
  $ping = @($available | Where-Object { $_ -match 'cross_queue_joining_walks_ping_pong_waits_and_respects_present: test$' })
  if ($fixture.Count -ne 1 -or $ping.Count -ne 1) { throw 'missing actual queue fixture or ordering test' }
  $fixture_name = $fixture[0] -replace ': test$', ''
  $ping_name = $ping[0] -replace ': test$', ''
  foreach ($mode in @('0','1')) {
    $env:VICTORY_CROSS_QUEUE_JOIN = $mode
    $log = Join-Path $payload "warp-join-$mode.txt"
    & $binary $fixture_name --ignored --exact --nocapture --test-threads=1 | Tee-Object -FilePath $log
    if ($LASTEXITCODE -ne 0) { throw "WARP actual queue fixture failed mode=$mode" }
    if (@(Select-String -Pattern '^DEV40_HOST_QUEUE ' -Path $log).Count -ne 18 -or @(Select-String -Pattern '(?:^| \.\.\. )DEV40_CENSUS queues=' -Path $log).Count -ne 18) { throw "incomplete WARP matrix mode=$mode" }
    if (-not (Select-String -Quiet -SimpleMatch 'test result: ok. 1 passed; 0 failed;' $log)) { throw 'missing fixture success' }
    & $binary $ping_name --exact --nocapture --test-threads=1 | Tee-Object -FilePath (Join-Path $payload "order-join-$mode.txt")
    if ($LASTEXITCODE -ne 0) { throw "queue order failed mode=$mode" }
  }
  foreach ($item in $guard) {
    $name = $item -replace ': test$', ''
    & $binary $name --exact --nocapture --test-threads=1
    if ($LASTEXITCODE -ne 0) { throw "census guard failed $name" }
  }
  Write-Output 'DEV40_WARP_EXACT_PASS guards=3 ordering=2 matrix=36'
} finally { Pop-Location }
@('source=b402ef92f36f81d375002cd065e3e984c24be4bd','base=fb940ae57d36031be7447fbb34c1a6cfa7e3c5e4','family=dev40-real-lane-host-queue','profile=diag-fast-correctness-v1','scope=copy-topology-activation-warp-correctness-not-performance') | Set-Content -Encoding ascii (Join-Path $payload 'source.txt')
