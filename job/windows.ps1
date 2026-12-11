$ErrorActionPreference = 'Stop'
$PSNativeCommandUseErrorActionPreference = $true
$env:CARGO_INCREMENTAL = '0'
$env:VICTORY_D3D12_WARP = '1'
$source_sha = '6b39fabaa7192b02bcb1b1292d4df198a64705ee'
$root = Join-Path $env:RUNNER_TEMP 'dev36-rider-submission'
$payload = $env:CI_ARTIFACT_DIR
New-Item -ItemType Directory -Force $root,$payload | Out-Null
git init -q $root
git -C $root config core.autocrlf false
git -C $root fetch --no-tags --depth=1 https://github.com/tommiehansen/VIctory-xmem.git $source_sha
git -C $root checkout --detach FETCH_HEAD
if ((git -C $root rev-parse HEAD).Trim() -ne $source_sha) { throw 'source mismatch' }
if ((git -C $root hash-object 'crates/victory-gpu/src/texture/pass.rs').Trim() -ne 'db7fdcd945bb3f8347cf79cd5349ba9d19bfa226') { throw 'pass blob mismatch' }
if ((git -C $root hash-object 'crates/victory-gpu/src/host.rs').Trim() -ne '8637c5c062d7b76c5d16b557cfdb1a114e9b12cd') { throw 'host blob mismatch' }
if ((git -C $root hash-object 'crates/victory-gpu/src/list.rs').Trim() -ne '9dd5fafe791ced859b7a9bdcdd4d34ee52274a10') { throw 'list blob mismatch' }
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
  $log = Join-Path $payload 'rider-submission-win.log'
  & $binary --exact texture::pass::rider_lifecycle_tests::rider_submission_actual_ab_aa --ignored --nocapture --test-threads=1 2>&1 | Tee-Object -FilePath $log
  if ($LASTEXITCODE -ne 0) { throw 'real rider relay lifecycle failed' }
  $result = Get-Content $log -Raw
  if ($result -notmatch 'test result: ok\. 1 passed; 0 failed') { throw 'lifecycle test not completed' }
  $rows = [regex]::Matches($result, 'RIDER_SUBMIT_PAIR count=(0|1|4|12) seed=([01]) block=(\d+) family=(ab|aa) leg=([0-3]) candidate=(true|false) ns=(\d+) exact=1 copies=(\d+) full=([01])')
  if ($rows.Count -ne 416) { throw 'expected 416 paired exact submission rows' }
  $seen = @{}
  foreach ($row in $rows) {
    $count = [int]$row.Groups[1].Value
    $seed = [int]$row.Groups[2].Value
    $block = [int]$row.Groups[3].Value
    $leg = [int]$row.Groups[5].Value
    $key = "$count/$seed/$block/$leg"
    if ($seen.ContainsKey($key) -or $block -gt 12) { throw 'duplicate or invalid paired row' }
    $seen[$key] = $true
    $family = if ($block -ge 10) { 'aa' } else { 'ab' }
    $expectedArm = if ($block % 2 -eq 0) { @('false','true','true','false')[$leg] } else { @('true','false','false','true')[$leg] }
    $full = if ($count -eq 12) { 1 } else { 0 }
    if ($row.Groups[4].Value -ne $family -or $row.Groups[6].Value -ne $expectedArm -or [long]$row.Groups[7].Value -le 0 -or [int]$row.Groups[8].Value -ne ([Math]::Max(1,$count)*5) -or [int]$row.Groups[9].Value -ne $full) { throw 'paired row mismatch' }
  }
  Write-Output 'RIDER_SUBMISSION_WINDOWS_EXACT_PASS rows=416 trials=2080'

  & cargo +stable check --locked --release -p victory-gpu
  if ($LASTEXITCODE -ne 0) { throw 'ordinary release check failed' }
} finally { Pop-Location }
@('source=6b39fabaa7192b02bcb1b1292d4df198a64705ee','production=1df3cbc6d56d14796e6a5d587288b287cf0d71c0','base=fb940ae57d36031be7447fbb34c1a6cfa7e3c5e4','family=rider-submission-paired-v1','adapter=Windows-WARP-rider-submission') | Set-Content -Encoding ascii (Join-Path $payload 'source.txt')
