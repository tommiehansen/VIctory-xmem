$ErrorActionPreference = 'Stop'
$PSNativeCommandUseErrorActionPreference = $true
$source_sha = '6f34c01d0600afa61d822ff89513d5d7ec0492ae'
$root = Join-Path $env:RUNNER_TEMP 'dev68-real-mirror-paired'
$payload = $env:CI_ARTIFACT_DIR
New-Item -ItemType Directory -Force $root,$payload | Out-Null
git init -q $root
git -C $root config core.autocrlf false
git -C $root fetch --no-tags --depth=1 https://github.com/tommiehansen/VIctory-xmem.git $source_sha
git -C $root checkout --detach FETCH_HEAD
if ((git -C $root rev-parse HEAD).Trim() -ne $source_sha) { throw 'source mismatch' }
if ((git -C $root hash-object crates/victory-gpu/src/descriptor.rs).Trim() -ne '5fd9abc51217fac0ac7ae8d34a83a9f6b2621bee') { throw 'descriptor fixture mismatch' }
$env:VICTORY_D3D12_WARP = '1'
$env:VICTORY_WAITING_DESCRIPTOR_CENSUS = '1'
$env:VICTORY_DEV68_WARP_QUICK = '1'
Push-Location $root
try {
  & rustc +stable -Vv | Set-Content -Encoding ascii (Join-Path $payload 'rustc.txt')
  $build = Join-Path $payload 'gpu-build.jsonl'
  & cargo +stable test --locked --profile diag -p victory-gpu --lib --features diagnostics --no-run --message-format=json-render-diagnostics 1> $build
  if ($LASTEXITCODE -ne 0) { throw 'Dev68 diagnostic compile failed' }
  $exes = @()
  Get-Content $build | ForEach-Object {
    try { $item = $_ | ConvertFrom-Json } catch { $item = $null }
    if ($item -and $item.reason -eq 'compiler-artifact' -and $item.executable -and $item.profile.test -and $item.target.name -eq 'victory_gpu') { $exes += $item.executable }
  }
  if ($exes.Count -ne 1 -or -not (Test-Path $exes[0])) { throw 'expected single test exe' }
  $binary = Join-Path $payload 'victory-gpu.exe'
  Copy-Item $exes[0] $binary
  $available = & $binary --list
  if ($LASTEXITCODE -ne 0) { throw 'test inventory missing' }
  $available | Set-Content -Encoding ascii (Join-Path $payload 'tests.txt')
  $fixture = @($available | Where-Object { $_ -match 'dev68_waiting_descriptor_activation: test$' })
  if ($fixture.Count -ne 1) { throw 'missing actual descriptor fixture' }
  $name = $fixture[0] -replace ': test$', ''
  $log = Join-Path $payload 'warp-paired.txt'
  & $binary $name --exact --ignored --nocapture --test-threads=1 | Tee-Object -FilePath $log
  if ($LASTEXITCODE -ne 0) { throw 'WARP actual mirror fixture failed' }
  $rows = @(Select-String -Pattern '(?:^| \.\.\. )DEV68_PAIR slots=' -Path $log)
  if ($rows.Count -ne 32) { throw "incomplete WARP matrix: $($rows.Count)" }
  foreach ($slots in @(16,64,256,1024)) {
    foreach ($repeats in @(1,4)) {
      foreach ($leg in @(0,1,2,3)) {
        $arm = [int]($leg -eq 1 -or $leg -eq 2)
        $pattern = "DEV68_PAIR slots=$slots repeats=$repeats seed=0 block=0 family=ab leg=$leg candidate=$arm register_ns=[1-9][0-9]* drain_ns=[1-9][0-9]* calls=[1-9][0-9]* duplicates=[0-9]+ exact=1"
        if (@($rows | Where-Object { $_.Line -match $pattern }).Count -ne 1) { throw "missing exact shape $slots/$repeats/$leg" }
      }
    }
  }
  if (-not (Select-String -Quiet -SimpleMatch 'test result: ok. 1 passed; 0 failed;' $log)) { throw 'missing fixture success' }
  Write-Output 'DEV68_WARP_EXACT_PASS matrix=32'
} finally { Pop-Location }
@('source=6f34c01d0600afa61d822ff89513d5d7ec0492ae','base=fb940ae57d36031be7447fbb34c1a6cfa7e3c5e4','family=dev68-real-mirror-paired','profile=diag-fast-correctness-v1','scope=actual-mirror-registry-drain-warp-correctness-not-performance') | Set-Content -Encoding ascii (Join-Path $payload 'source.txt')
