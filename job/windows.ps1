$ErrorActionPreference = 'Stop'
$PSNativeCommandUseErrorActionPreference = $true
$env:CARGO_INCREMENTAL = '0'
$env:VICTORY_D3D12_WARP = '1'
$source_sha = '39f4534cbf737d81248dbefeb5e5fa4ddce442ce'
$root = Join-Path $env:RUNNER_TEMP 'dev-descriptor933-scan'
$payload = $env:CI_ARTIFACT_DIR
New-Item -ItemType Directory -Force $root,$payload | Out-Null
git init -q $root
git -C $root config core.autocrlf false
git -C $root fetch --no-tags --depth=1 https://github.com/tommiehansen/VIctory-xmem.git $source_sha
git -C $root checkout --detach FETCH_HEAD
if ((git -C $root rev-parse HEAD).Trim() -ne $source_sha) { throw 'source mismatch' }
if ((git -C $root hash-object 'crates/victory-gpu/src/draw.rs').Trim() -ne '5e7e520094959ffd6c05bebe2981897d93a91413') { throw 'actual scan fixture blob mismatch' }
Push-Location $root
try {
  & rustc +stable -Vv | Set-Content -Encoding ascii (Join-Path $payload 'rustc.txt')
  $build = Join-Path $payload 'gpu-build.jsonl'
  & cargo +stable test --locked --release -p victory-gpu --lib --features diagnostics --no-run --message-format=json-render-diagnostics 1> $build
  if ($LASTEXITCODE -ne 0) { throw 'victory-gpu actual scan compile failed' }
  $exes = @()
  Get-Content $build | ForEach-Object {
    try { $item = $_ | ConvertFrom-Json } catch { $item = $null }
    if ($item -and $item.reason -eq 'compiler-artifact' -and $item.executable -and $item.profile.test -and $item.target.name -eq 'victory_gpu') { $exes += $item.executable }
  }
  if ($exes.Count -ne 1 -or -not (Test-Path $exes[0])) { throw 'expected single test exe' }
  $binary = Join-Path $payload 'victory-gpu.exe'
  Copy-Item $exes[0] $binary
  $test = 'draw::descriptor933_actual_path_tests::state_scan_real_paired'
  $log = Join-Path $payload 'descriptor933-real.log'
  & $binary --exact $test --ignored --nocapture --test-threads=1 2>&1 | Tee-Object -FilePath $log
  if ($LASTEXITCODE -ne 0) { throw 'descriptor scan real path test failed' }
  $result = Get-Content $log -Raw
  if ($result -notmatch 'test result: ok\. 1 passed; 0 failed') { throw 'scan real path test absent' }
  $rows = [regex]::Matches($result, 'DESCRIPTOR933_PAIR scenario=(?:full|uav|picked) count=(?:16|64|256|1024) block=[0-5] family=(?:ab|aa) leg=[0-3] candidate=(?:true|false) ns=\d+ exact=1')
  if ($rows.Count -ne 576) { throw ('expected 576 actual scan exact rows, got ' + $rows.Count) }
} finally { Pop-Location }
@('source=39f4534cbf737d81248dbefeb5e5fa4ddce442ce','production=6d35379e9622b490ffcd1ff6b77da212c4554aa5','base=6d35379e9622b490ffcd1ff6b77da212c4554aa5','family=descriptor933-actual-path-v1','adapter=Windows-WARP-real-device') | Set-Content -Encoding ascii (Join-Path $payload 'source.txt')
