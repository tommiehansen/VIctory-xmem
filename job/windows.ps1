$ErrorActionPreference = 'Stop'
$PSNativeCommandUseErrorActionPreference = $true
$env:CARGO_INCREMENTAL = '0'
$env:VICTORY_D3D12_WARP = '1'
$source_sha = '52cf532d09634cec3e3a1ed522c0925ebf8972cb'
$root = Join-Path $env:RUNNER_TEMP 'dev33-single-list-front'
$payload = $env:CI_ARTIFACT_DIR
New-Item -ItemType Directory -Force $root,$payload | Out-Null
git init -q $root
git -C $root config core.autocrlf false
git -C $root fetch --no-tags --depth=1 https://github.com/tommiehansen/VIctory-xmem.git $source_sha
git -C $root checkout --detach FETCH_HEAD
if ((git -C $root rev-parse HEAD).Trim() -ne $source_sha) { throw 'source mismatch' }
if ((git -C $root hash-object 'crates/victory-gpu/src/host.rs').Trim() -ne 'c68000e3327f1445884bf382733dcc2cd82daf27') { throw 'source blob mismatch' }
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
  $unitlog = Join-Path $payload 'refresh-tests-win.log'
  & $binary 'host::refresh_tests::' --nocapture --test-threads=1 2>&1 | Tee-Object -FilePath $unitlog
  if ($LASTEXITCODE -ne 0) { throw 'refresh correctness tests failed' }
  if ((Get-Content $unitlog -Raw) -notmatch 'test result: ok\. 3 passed; 0 failed; 1 ignored') { throw 'expected three refresh tests and one ignored benchmark' }
  $test = 'host::refresh_tests::single_front_actual_ab_aa'
  $log = Join-Path $payload 'front-paired-win.log'
  & $binary --exact $test --ignored --nocapture --test-threads=1 2>&1 | Tee-Object -FilePath $log
  if ($LASTEXITCODE -ne 0) { throw 'paired front test failed' }
  $result = Get-Content $log -Raw
  if ($result -notmatch 'test result: ok\. 1 passed; 0 failed') { throw 'paired test not completed' }
  $rows = [regex]::Matches($result, 'FRONT_PAIR shape=(?:repeated|mixed) count=(?:32|512|4096|16384) seed=[01] block=\d+ family=(?:ab|aa) leg=[0-3] candidate=(?:true|false) ns=\d+ exact=1')
  if ($rows.Count -ne 832) { throw ('expected 832 exact rows, got ' + $rows.Count) }
  & cargo +stable check --locked --release -p victory-gpu
  if ($LASTEXITCODE -ne 0) { throw 'ordinary release check failed' }
} finally { Pop-Location }
@('source=52cf532d09634cec3e3a1ed522c0925ebf8972cb','production=52cf532d09634cec3e3a1ed522c0925ebf8972cb','base=c230027a2bc6a28285e20057757ea875e34681f3','family=single-list-front-paired-v1','adapter=Windows-WARP-cpu-front') | Set-Content -Encoding ascii (Join-Path $payload 'source.txt')
