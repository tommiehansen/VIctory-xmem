$ErrorActionPreference = 'Stop'
$PSNativeCommandUseErrorActionPreference = $true
$env:CARGO_INCREMENTAL = '0'
$env:VICTORY_D3D12_WARP = '1'
$source_sha = 'bea868d99056897f653a7cda18203d0a101241b8'
$root = Join-Path $env:RUNNER_TEMP 'pool-nofit-hint'
$payload = $env:CI_ARTIFACT_DIR
New-Item -ItemType Directory -Force $root,$payload | Out-Null
git init -q $root
git -C $root config core.autocrlf false
git -C $root fetch --no-tags --depth=1 https://github.com/tommiehansen/VIctory-xmem.git $source_sha
git -C $root checkout --detach FETCH_HEAD
if ((git -C $root rev-parse HEAD).Trim() -ne $source_sha) { throw 'source mismatch' }
$check = @{
  'crates/victory-gpu/src/pool.rs' = 'f9390477bc35511b73f1a6e5c88246ed945d47fb'
}
foreach ($item in $check.GetEnumerator()) {
  if ((git -C $root hash-object $item.Key).Trim() -ne $item.Value) { throw ('source blob mismatch: ' + $item.Key) }
}
Push-Location $root
try {
  & rustc +stable -Vv | Set-Content -Encoding ascii (Join-Path $payload 'rustc.txt')
  $log = Join-Path $payload 'gpu-build.jsonl'
  & cargo +stable test --locked --release -p victory-gpu --lib --features diagnostics --no-run --message-format=json-render-diagnostics 1> $log
  if ($LASTEXITCODE -ne 0) { throw 'victory-gpu pool compile failed' }
  $exes = @()
  Get-Content $log | ForEach-Object {
    try { $item = $_ | ConvertFrom-Json } catch { $item = $null }
    if ($item -and $item.reason -eq 'compiler-artifact' -and $item.executable -and $item.profile.test -and $item.target.name -eq 'victory_gpu') { $exes += $item.executable }
  }
  if ($exes.Count -ne 1 -or -not (Test-Path $exes[0])) { throw 'expected single test exe' }
  $binary = Join-Path $payload 'victory-gpu.exe'
  Copy-Item $exes[0] $binary
  $test = 'pool::dev26_nofit_tests::nofit_hint_exact_allocation_and_give_sequences'
  $log = Join-Path $payload 'pool-exact.log'
  & $binary --exact $test --nocapture --test-threads=1 2>&1 | Tee-Object -FilePath $log
  if ($LASTEXITCODE -ne 0) { throw 'pool nofit exact failed' }
  if ((Get-Content $log -Raw) -notmatch 'test result: ok\. 1 passed; 0 failed') { throw 'pool exact missing' }
  $test = 'pool::dev26_nofit_tests::nofit_hint_paired_benchmark'
  $log = Join-Path $payload 'pool-paired.log'
  & $binary --exact $test --ignored --nocapture --test-threads=1 2>&1 | Tee-Object -FilePath $log
  if ($LASTEXITCODE -ne 0) { throw 'pool nofit paired failed' }
  $result = Get-Content $log -Raw
  if ($result -notmatch 'test result: ok\. 1 passed; 0 failed') { throw 'pool paired missing' }
  $rows = [regex]::Matches($result, 'POOL26_PAIR scenario=(?:fragmented_nofit|alternating_nofit|fragmented_fit|quiet_fit) block=(?:[0-9]|10|11) family=(?:ab|aa) leg=[0-3] hinted=(?:true|false) ns=\d+ exact=1')
  if ($rows.Count -ne 384) { throw ('expected 384 exact rows, got ' + $rows.Count) }
} finally { Pop-Location }
@('source=bea868d99056897f653a7cda18203d0a101241b8','production=bea868d99056897f653a7cda18203d0a101241b8','base=8ee35728a6fb9b13e3bd3e45c0861f0ee15a3451','family=pool-nofit-hint-v2','adapter=Windows-CPU-software-only') | Set-Content -Encoding ascii (Join-Path $payload 'source.txt')

