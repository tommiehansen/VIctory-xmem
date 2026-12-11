$ErrorActionPreference = 'Stop'
$PSNativeCommandUseErrorActionPreference = $true
$env:CARGO_INCREMENTAL = '0'
$env:VICTORY_D3D12_WARP = '1'
$source_sha = '2f4af26f07b6bfe9e1130432f40337fd2755b600'
$root = Join-Path $env:RUNNER_TEMP 'dev35-thin-bounded-refill'
$payload = $env:CI_ARTIFACT_DIR
New-Item -ItemType Directory -Force $root,$payload | Out-Null
git init -q $root
git -C $root config core.autocrlf false
git -C $root fetch --no-tags --depth=1 https://github.com/tommiehansen/VIctory-xmem.git $source_sha
git -C $root checkout --detach FETCH_HEAD
if ((git -C $root rev-parse HEAD).Trim() -ne $source_sha) { throw 'source mismatch' }
if ((git -C $root hash-object 'crates/victory-gpu/src/list/thin.rs').Trim() -ne '3d80e676ce70bd10d50508b8c18766fdadb2d4a2') { throw 'source blob mismatch' }
Push-Location $root
try {
  & rustc +stable -Vv | Set-Content -Encoding ascii (Join-Path $payload 'rustc.txt')
  $build = Join-Path $payload 'gpu-build.jsonl'
  & cargo +stable test --locked --release -p victory-gpu --lib --features diagnostics --no-run --message-format=json-render-diagnostics 1> $build
  if ($LASTEXITCODE -ne 0) { throw 'victory-gpu paired compile failed' }
  $exes = @()
  Get-Content $build | ForEach-Object {
    try { $item = $_ | ConvertFrom-Json } catch { $item = $null }
    if ($item -and $item.reason -eq 'compiler-artifact' -and $item.executable -and $item.profile.test -and $item.target.name -eq 'victory_gpu') { $exes += $item.executable }
  }
  if ($exes.Count -ne 1 -or -not (Test-Path $exes[0])) { throw 'expected single test exe' }
  $binary = Join-Path $payload 'victory-gpu.exe'
  Copy-Item $exes[0] $binary
  $unitlog = Join-Path $payload 'pool-tests-win.log'
  & $binary --exact list::thin::word_pool_tests::bounded_refills_preserve_budget_and_reject_oversized --nocapture --test-threads=1 2>&1 | Tee-Object -FilePath $unitlog
  if ($LASTEXITCODE -ne 0 -or (Get-Content $unitlog -Raw) -notmatch 'test result: ok\. 1 passed; 0 failed;') { throw 'pool correctness failed' }
  $log = Join-Path $payload 'pool-paired-win.log'
  & $binary --exact list::thin::word_pool_tests::bounded_refill_actual_ab_aa --ignored --nocapture --test-threads=1 2>&1 | Tee-Object -FilePath $log
  if ($LASTEXITCODE -ne 0) { throw 'paired pool test failed' }
  $result = Get-Content $log -Raw
  if ($result -notmatch 'test result: ok\. 1 passed; 0 failed') { throw 'paired test not completed' }
  $rows = [regex]::Matches($result, 'THIN_POOL_PAIR pairs=(?:1|2|5|10) batch=(?:1|16) seed=[01] block=\d+ family=(?:ab|aa) leg=[0-3] candidate=(?:true|false) ns=\d+ p99=\d+ exact=1')
  if ($rows.Count -ne 832) { throw ('expected 832 exact rows, got ' + $rows.Count) }
  & cargo +stable check --locked --release -p victory-gpu
  if ($LASTEXITCODE -ne 0) { throw 'ordinary release check failed' }
} finally { Pop-Location }
@('source=2f4af26f07b6bfe9e1130432f40337fd2755b600','production=2f4af26f07b6bfe9e1130432f40337fd2755b600','base=fb940ae57d36031be7447fbb34c1a6cfa7e3c5e4','family=thin-bounded-refill-paired-v1','adapter=Windows-WARP-cpu-pool') | Set-Content -Encoding ascii (Join-Path $payload 'source.txt')
