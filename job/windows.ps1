$ErrorActionPreference = 'Stop'
$PSNativeCommandUseErrorActionPreference = $true
$env:CARGO_INCREMENTAL = '0'
$env:VICTORY_D3D12_WARP = '1'
$source_sha = '0cdf9a50d77a196101d7627f4f3f263d1ba28652'
$root = Join-Path $env:RUNNER_TEMP 'dev24-move-copy-fixed'
$payload = $env:CI_ARTIFACT_DIR
New-Item -ItemType Directory -Force $root,$payload | Out-Null
git init -q $root
git -C $root config core.autocrlf false
git -C $root fetch --no-tags --depth=1 https://github.com/tommiehansen/VIctory-xmem.git $source_sha
git -C $root checkout --detach FETCH_HEAD
if ((git -C $root rev-parse HEAD).Trim() -ne $source_sha) { throw 'source mismatch' }
if ((git -C $root hash-object 'crates/victory-gpu/src/host.rs').Trim() -ne 'b0b613cbddbf8862cbba921bfa606c9b5f8c1e55') { throw 'real submission fixture blob mismatch' }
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
  $test = 'host::move_copy_real_baseline_tests::state_lock_and_transition_profile'
  $log = Join-Path $payload 'move-copy-real.log'
  & $binary --exact $test --ignored --nocapture --test-threads=1 2>&1 | Tee-Object -FilePath $log
  if ($LASTEXITCODE -ne 0) { throw 'real membership profiling failed' }
  $result = Get-Content $log -Raw
  if ($result -notmatch 'test result: ok\. 1 passed; 0 failed') { throw 'real membership test absent' }
  $rows = [regex]::Matches($result, 'MOVE_COPY_REAL_BASELINE scenario=(?:same|round_robin|write_interleave) count=(?:1|4|16|64|128) rep=[0-2] calls=8192 ns_per_call=\d+ exact=1')
  if ($rows.Count -ne 45) { throw ('expected 45 real state rows, got ' + $rows.Count) }
} finally { Pop-Location }
@('source=0cdf9a50d77a196101d7627f4f3f263d1ba28652','production=6d35379e9622b490ffcd1ff6b77da212c4554aa5','base=6d35379e9622b490ffcd1ff6b77da212c4554aa5','family=move-copy-real-baseline-v1','adapter=Windows-WARP-real-device') | Set-Content -Encoding ascii (Join-Path $payload 'source.txt')
