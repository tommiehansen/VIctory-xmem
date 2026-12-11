$ErrorActionPreference = 'Stop'
$PSNativeCommandUseErrorActionPreference = $true
$env:CARGO_INCREMENTAL = '0'
$env:VICTORY_D3D12_WARP = '1'
$source_sha = '759b0bd8db457da0e678902114cb1f0723e15de8'
$root = Join-Path $env:RUNNER_TEMP 'dev31-tsharp-overflow-paired'
$payload = $env:CI_ARTIFACT_DIR
New-Item -ItemType Directory -Force $root,$payload | Out-Null
git init -q $root
git -C $root config core.autocrlf false
git -C $root fetch --no-tags --depth=1 https://github.com/tommiehansen/VIctory-xmem.git $source_sha
git -C $root checkout --detach FETCH_HEAD
if ((git -C $root rev-parse HEAD).Trim() -ne $source_sha) { throw 'source mismatch' }
if ((git -C $root hash-object 'crates/victory-gpu/src/records.rs').Trim() -ne '2348b36cb42e9db8998a7f33a7e2641821b91221') { throw 'test/production source blob mismatch' }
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
  $unitlog = Join-Path $payload 'records-tests-win.log'
  & $binary 'records::tests::' --nocapture --test-threads=1 2>&1 | Tee-Object -FilePath $unitlog
  if ($LASTEXITCODE -ne 0) { throw 'records correctness tests failed' }
  if ((Get-Content $unitlog -Raw) -notmatch 'test result: ok\. 10 passed; 0 failed') { throw 'expected 10 records tests' }
  $test = 'records::tsharp_overflow_paired::actual_overflow_ab_aa'
  $log = Join-Path $payload 'tsharp-paired-win.log'
  & $binary --exact $test --ignored --nocapture --test-threads=1 2>&1 | Tee-Object -FilePath $log
  if ($LASTEXITCODE -ne 0) { throw 'actual paired overflow test failed' }
  $result = Get-Content $log -Raw
  if ($result -notmatch 'test result: ok\. 1 passed; 0 failed') { throw 'paired test not completed' }
  $rows = [regex]::Matches($result, 'TSHARP_PAIR shape=[a-z0-9_]+ seed=[01] block=\d+ family=(?:ab|aa) leg=[0-3] candidate=(?:true|false) ns=\d+ exact=1 hits=\d+ cells=1572864')
  if ($rows.Count -ne 1664) { throw ('expected 1664 exact rows, got ' + $rows.Count) }
  & cargo +stable check --locked --release -p victory-gpu
  if ($LASTEXITCODE -ne 0) { throw 'ordinary release check failed' }
} finally { Pop-Location }
@('source=759b0bd8db457da0e678902114cb1f0723e15de8','production=a7ff076ad8c679e45bf38f9516ce21c975c0c2ed','base=f202962206f2358774eabf53eaac09efaf7dfd40','family=tsharp-overflow-simd-paired-v1','adapter=Windows-WARP-cpu-records') | Set-Content -Encoding ascii (Join-Path $payload 'source.txt')
