$ErrorActionPreference = 'Stop'
$PSNativeCommandUseErrorActionPreference = $true
$env:CARGO_INCREMENTAL = '0'
$env:VICTORY_D3D12_WARP = '1'
$source_sha = '18181bbf44f8a6e6fb26515c295b884e26c10c97'
$root = Join-Path $env:RUNNER_TEMP 'dev41-placed-paired'
$payload = $env:CI_ARTIFACT_DIR
New-Item -ItemType Directory -Force $root,$payload | Out-Null
git init -q $root
git -C $root config core.autocrlf false
git -C $root fetch --no-tags --depth=1 https://github.com/tommiehansen/VIctory-xmem.git $source_sha
git -C $root checkout --detach FETCH_HEAD
if ((git -C $root rev-parse HEAD).Trim() -ne $source_sha) { throw 'source mismatch' }
if ((git -C $root hash-object 'crates/victory-gpu/src/resource.rs').Trim() -ne '41b27bc9669b225204b01817b2042a654f6d99aa') { throw 'resource blob mismatch' }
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
  $log = Join-Path $payload 'placed-single-flight-win.log'
  & $binary --exact resource::placed_single_flight_tests::duplicate_miss_preserves_target_registration --ignored --nocapture --test-threads=1 2>&1 | Tee-Object -FilePath $log
  if ($LASTEXITCODE -ne 0) { throw 'duplicate baseline reproduction failed' }
  $result = Get-Content $log -Raw
  if ($result -notmatch 'test result: ok\. 1 passed; 0 failed') { throw 'reproduction test not completed' }
  if ([regex]::Matches($result, 'PLACED_SINGLE_FLIGHT normalized_equal=1 same_live_pointer=1 target_before=1 target_after=1 creates=1').Count -ne 1) { throw 'missing exact duplicate oracle' }
  $admission = Join-Path $payload 'placed-admission-win.log'
  & $binary --exact resource::placed_single_flight_tests::unrelated_address_and_unwind_release --nocapture --test-threads=1 2>&1 | Tee-Object -FilePath $admission
  if ($LASTEXITCODE -ne 0) { throw 'reservation lifetime test failed' }
  $result = Get-Content $admission -Raw
  if ($result -notmatch 'test result: ok\. 1 passed; 0 failed' -or $result -notmatch 'PLACED_ADMISSION unrelated=1 unwind=1') { throw 'missing admission oracle' }
  $paired = Join-Path $payload 'placed-paired-win.log'
  & $binary --exact resource::placed_single_flight_tests::placed_single_flight_actual_ab_aa --ignored --nocapture --test-threads=1 2>&1 | Tee-Object -FilePath $paired
  if ($LASTEXITCODE -ne 0) { throw 'paired placed creation test failed' }
  $result = Get-Content $paired -Raw
  if ($result -notmatch 'test result: ok\. 1 passed; 0 failed') { throw 'paired test not completed' }
  $rows = [regex]::Matches($result, 'PLACED_PAIR shape=([0-3]) seed=([01]) block=(\d+) family=(ab|aa) leg=([0-3]) candidate=(true|false) ns=(\d+) creates=(\d+) exact=1 calls=1280')
  if ($rows.Count -ne 416) { throw 'expected 416 exact rows' }
  $seen = @{}
  foreach ($row in $rows) {
    $shape = [int]$row.Groups[1].Value
    $seed = [int]$row.Groups[2].Value
    $block = [int]$row.Groups[3].Value
    $leg = [int]$row.Groups[5].Value
    $key = "$shape/$seed/$block/$leg"
    if ($seen.ContainsKey($key) -or $block -gt 12) { throw 'invalid row key' }
    $seen[$key] = $true
    $family = if ($block -ge 10) { 'aa' } else { 'ab' }
    $arm = if ($block % 2 -eq 0) { @('false','true','true','false')[$leg] } else { @('true','false','false','true')[$leg] }
    $creates = [int]$row.Groups[8].Value
    $expected = @(320,1280,800,0)[$shape]
    if ($row.Groups[4].Value -ne $family -or $row.Groups[6].Value -ne $arm -or [long]$row.Groups[7].Value -le 0 -or $creates -lt $expected -or $creates -gt 1280) { throw 'invalid paired row' }
    if (($shape -eq 1 -or $shape -eq 3 -or ($family -eq 'ab' -and $arm -eq 'true')) -and $creates -ne $expected) { throw 'unexpected creation count' }
  }
  Write-Output 'PLACED_PAIRED_WINDOWS_EXACT_PASS rows=416 calls=532480'

  & cargo +stable check --locked --release -p victory-gpu
  if ($LASTEXITCODE -ne 0) { throw 'ordinary release check failed' }
} finally { Pop-Location }
@('source=18181bbf44f8a6e6fb26515c295b884e26c10c97','production=ed6f366917521105cc275731bfcdeae3f4c032f2','base=fb940ae57d36031be7447fbb34c1a6cfa7e3c5e4','family=placed-single-flight-paired-v1','adapter=Windows-WARP-cpu-resource') | Set-Content -Encoding ascii (Join-Path $payload 'source.txt')
