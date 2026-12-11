$ErrorActionPreference = 'Stop'
$PSNativeCommandUseErrorActionPreference = $true
$env:CARGO_INCREMENTAL = '0'
$env:VICTORY_D3D12_WARP = '1'
$source_sha = 'c81136cdd26515c2a0cb7e4433ebe92f93e99876'
$root = Join-Path $env:RUNNER_TEMP 'shadow799-grouped'
$payload = $env:CI_ARTIFACT_DIR
New-Item -ItemType Directory -Force $root,$payload | Out-Null
git init -q $root
git -C $root config core.autocrlf false
git -C $root fetch --no-tags --depth=1 https://github.com/tommiehansen/VIctory-xmem.git $source_sha
git -C $root checkout --detach FETCH_HEAD
if ((git -C $root rev-parse HEAD).Trim() -ne $source_sha) { throw 'source mismatch' }
$check = @{
  'crates/victory-gpu/src/shadow.rs' = '0557608cbbd9ddaa9540d1db8c573412aea2d2e3'
}
foreach ($item in $check.GetEnumerator()) {
  if ((git -C $root hash-object $item.Key).Trim() -ne $item.Value) { throw ('source blob mismatch: ' + $item.Key) }
}
Push-Location $root
try {
  & rustc +stable -Vv | Set-Content -Encoding ascii (Join-Path $payload 'rustc.txt')
  $build_log = Join-Path $payload 'build.jsonl'
  & cargo +stable test --locked --release -p victory-gpu --lib --features diagnostics --no-run --message-format=json-render-diagnostics 1> $build_log
  if ($LASTEXITCODE -ne 0) { throw 'Rust test build failed' }
  $exes = @()
  Get-Content $build_log | ForEach-Object {
    try { $entry = $_ | ConvertFrom-Json } catch { $entry = $null }
    if ($entry -and $entry.reason -eq 'compiler-artifact' -and $entry.executable -and $entry.profile.test -and $entry.target.name -eq 'victory_gpu') {
      $exes += $entry.executable
    }
  }
  if ($exes.Count -ne 1 -or -not (Test-Path $exes[0])) { throw 'expected one verified test executable' }
  Copy-Item $exes[0] (Join-Path $payload 'victory-gpu.exe')
  $test = 'shadow::card_tests::first_shadow_fill_is_exact_and_preserves_known_gpu_stores'
  $log = Join-Path $payload 'shadow-initial-exact.log'
  & (Join-Path $payload 'victory-gpu.exe') --exact $test --nocapture --test-threads=1 2>&1 | Tee-Object -FilePath $log
  if ($LASTEXITCODE -ne 0) { throw 'shadow initial exact failed' }
  if ((Get-Content $log -Raw) -notmatch 'test result: ok\. 1 passed; 0 failed') { throw 'exact test absent' }
  $test = 'shadow::dev799_grouped_paired'
  $log = Join-Path $payload 'shadow-grouped-paired.log'
  & (Join-Path $payload 'victory-gpu.exe') --exact $test --ignored --nocapture --test-threads=1 2>&1 | Tee-Object -FilePath $log
  if ($LASTEXITCODE -ne 0) { throw 'grouped smoke failed' }
  $result = Get-Content $log -Raw
  if ($result -notmatch 'test result: ok\. 1 passed; 0 failed') { throw 'grouped test absent' }
  $rows = [regex]::Matches($result, 'SHADOW799_PAIR size=\d+ sparse=(?:true|false) block=\d+ family=(?:ab|aa) leg=\d+ grouped=(?:true|false) ns=\d+ read=\d+ exact=1')
  if ($rows.Count -ne 768) { throw ('expected 768 exact rows, got ' + $rows.Count) }
} finally { Pop-Location }
@('source=c81136cdd26515c2a0cb7e4433ebe92f93e99876','base=8ee35728a6fb9b13e3bd3e45c0861f0ee15a3451','family=shadow-799-grouped-v1','adapter=WARP-software-only') | Set-Content -Encoding ascii (Join-Path $payload 'source.txt')

