$ErrorActionPreference = 'Stop'
$PSNativeCommandUseErrorActionPreference = $true
$env:CARGO_INCREMENTAL = '0'
$env:VICTORY_D3D12_WARP = '1'
$source_sha = '628a158dd7bd664bf0d9c76f87d6128d1a7739fe'
$root = Join-Path $env:RUNNER_TEMP 'dev41-placed-duplicate'
$payload = $env:CI_ARTIFACT_DIR
New-Item -ItemType Directory -Force $root,$payload | Out-Null
git init -q $root
git -C $root config core.autocrlf false
git -C $root fetch --no-tags --depth=1 https://github.com/tommiehansen/VIctory-xmem.git $source_sha
git -C $root checkout --detach FETCH_HEAD
if ((git -C $root rev-parse HEAD).Trim() -ne $source_sha) { throw 'source mismatch' }
if ((git -C $root hash-object 'crates/victory-gpu/src/resource.rs').Trim() -ne '1083437328a41670d828212e39e5fc269266aaa9') { throw 'resource blob mismatch' }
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
  $log = Join-Path $payload 'placed-duplicate-win.log'
  & $binary --exact resource::placed_duplicate_repro::duplicate_miss_loses_target_registration --ignored --nocapture --test-threads=1 2>&1 | Tee-Object -FilePath $log
  if ($LASTEXITCODE -ne 0) { throw 'duplicate baseline reproduction failed' }
  $result = Get-Content $log -Raw
  if ($result -notmatch 'test result: ok\. 1 passed; 0 failed') { throw 'reproduction test not completed' }
  if ([regex]::Matches($result, 'PLACED_DUPLICATE_REPRO normalized_equal=1 same_live_pointer=1 target_before=1 target_after=0').Count -ne 1) { throw 'missing exact duplicate oracle' }
  & cargo +stable check --locked --release -p victory-gpu
  if ($LASTEXITCODE -ne 0) { throw 'ordinary release check failed' }
} finally { Pop-Location }
@('source=628a158dd7bd664bf0d9c76f87d6128d1a7739fe','production=fb940ae57d36031be7447fbb34c1a6cfa7e3c5e4','base=fb940ae57d36031be7447fbb34c1a6cfa7e3c5e4','family=placed-duplicate-baseline-v1','adapter=Windows-WARP-cpu-resource') | Set-Content -Encoding ascii (Join-Path $payload 'source.txt')
