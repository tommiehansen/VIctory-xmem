$ErrorActionPreference = 'Stop'
$PSNativeCommandUseErrorActionPreference = $true
$env:CARGO_INCREMENTAL = '0'
$env:VICTORY_D3D12_WARP = '1'
$source_sha = '1df3cbc6d56d14796e6a5d587288b287cf0d71c0'
$root = Join-Path $env:RUNNER_TEMP 'dev36-rider-retirement'
$payload = $env:CI_ARTIFACT_DIR
New-Item -ItemType Directory -Force $root,$payload | Out-Null
git init -q $root
git -C $root config core.autocrlf false
git -C $root fetch --no-tags --depth=1 https://github.com/tommiehansen/VIctory-xmem.git $source_sha
git -C $root checkout --detach FETCH_HEAD
if ((git -C $root rev-parse HEAD).Trim() -ne $source_sha) { throw 'source mismatch' }
if ((git -C $root hash-object 'crates/victory-gpu/src/texture/pass.rs').Trim() -ne '0bc033d103d05da2dfb71c384011e7cde856596a') { throw 'pass blob mismatch' }
if ((git -C $root hash-object 'crates/victory-gpu/src/host.rs').Trim() -ne '8637c5c062d7b76c5d16b557cfdb1a114e9b12cd') { throw 'host blob mismatch' }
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
  $unitlog = Join-Path $payload 'rider-tests-win.log'
  & $binary 'texture::pass::retirement_tests::' --nocapture --test-threads=1 2>&1 | Tee-Object -FilePath $unitlog
  if ($LASTEXITCODE -ne 0 -or (Get-Content $unitlog -Raw) -notmatch 'test result: ok\. 2 passed; 0 failed; 2 ignored;') { throw 'retirement correctness failed' }
  $log = Join-Path $payload 'retirement-paired-win.log'
  & $binary --exact texture::pass::retirement_tests::rider_retirement_actual_ab_aa --ignored --nocapture --test-threads=1 2>&1 | Tee-Object -FilePath $log
  if ($LASTEXITCODE -ne 0) { throw 'paired retirement test failed' }
  $result = Get-Content $log -Raw
  if ($result -notmatch 'test result: ok\. 1 passed; 0 failed') { throw 'paired retirement test not completed' }
  $rows = [regex]::Matches($result, 'RIDER_PAIR count=(?:1|4|12) shape=[012] seed=[01] block=\d+ family=(?:ab|aa) leg=[0-3] candidate=(?:true|false) ns=\d+ exact=1')
  if ($rows.Count -ne 936) { throw ('expected 936 retirement rows, got ' + $rows.Count) }
  $log = Join-Path $payload 'wake-paired-win.log'
  & $binary --exact texture::pass::retirement_tests::rider_wake_actual_ab_aa --ignored --nocapture --test-threads=1 2>&1 | Tee-Object -FilePath $log
  if ($LASTEXITCODE -ne 0) { throw 'paired wake test failed' }
  $result = Get-Content $log -Raw
  if ($result -notmatch 'test result: ok\. 1 passed; 0 failed') { throw 'paired wake test not completed' }
  $rows = [regex]::Matches($result, 'RIDER_WAKE_PAIR order=[01] delay=(?:100|500|1500) seed=[01] block=\d+ family=(?:ab|aa) leg=[0-3] candidate=(?:true|false) ns=\d+ exact=1')
  if ($rows.Count -ne 624) { throw ('expected 624 wake rows, got ' + $rows.Count) }
  & cargo +stable check --locked --release -p victory-gpu
  if ($LASTEXITCODE -ne 0) { throw 'ordinary release check failed' }
} finally { Pop-Location }
@('source=1df3cbc6d56d14796e6a5d587288b287cf0d71c0','production=1df3cbc6d56d14796e6a5d587288b287cf0d71c0','base=fb940ae57d36031be7447fbb34c1a6cfa7e3c5e4','family=rider-retirement-paired-v1','adapter=Windows-WARP-cpu-rider') | Set-Content -Encoding ascii (Join-Path $payload 'source.txt')
