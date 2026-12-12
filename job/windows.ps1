$ErrorActionPreference = 'Stop'
$PSNativeCommandUseErrorActionPreference = $true
$source_sha = 'f67f3ac292bae56137cba3344ea0529fbee09655'
$root = Join-Path $env:RUNNER_TEMP 'dev66-actual-draw-census'
$payload = $env:CI_ARTIFACT_DIR
New-Item -ItemType Directory -Force $root,$payload | Out-Null
git init -q $root
git -C $root config core.autocrlf false
git -C $root fetch --no-tags --depth=1 https://github.com/tommiehansen/VIctory-xmem.git $source_sha
git -C $root checkout --detach FETCH_HEAD
if ((git -C $root rev-parse HEAD).Trim() -ne $source_sha) { throw 'source mismatch' }
if ((git -C $root hash-object crates/victory-gpu/src/pipeline/make.rs).Trim() -ne '96fee48b977830df214604f50df1859ebba56724') { throw 'pso diagnostics blob mismatch' }
if ((git -C $root hash-object crates/victory-gpu/src/draw.rs).Trim() -ne '1c5815194f7149ff606aab03d5b02b2b5b06688e') { throw 'draw scope blob mismatch' }
if ((git -C $root hash-object crates/victory-gpu/src/pipeline.rs).Trim() -ne 'b4170c5fcbe7a00fecc04c40c642dedad2fd141e') { throw 'pipeline scope blob mismatch' }
if ((git -C $root hash-object crates/victory-gpu/src/pipeline/host.rs).Trim() -ne '8b94de2797396fa83dbadcf10d7fb758e8393fdc') { throw 'host fixture blob mismatch' }
$env:VICTORY_D3D12_WARP = '1'
Push-Location $root
try {
  & rustc +stable -Vv | Set-Content -Encoding ascii (Join-Path $payload 'rustc.txt')
  $build = Join-Path $payload 'gpu-build.jsonl'
  & cargo +stable test --locked --profile diag -p victory-gpu --lib --features diagnostics --no-run --message-format=json-render-diagnostics 1> $build
  if ($LASTEXITCODE -ne 0) { throw 'Dev66 diagnostic compile failed' }
  $exes = @()
  Get-Content $build | ForEach-Object {
    try { $item = $_ | ConvertFrom-Json } catch { $item = $null }
    if ($item -and $item.reason -eq 'compiler-artifact' -and $item.executable -and $item.profile.test -and $item.target.name -eq 'victory_gpu') { $exes += $item.executable }
  }
  if ($exes.Count -ne 1 -or -not (Test-Path $exes[0])) { throw 'expected single test exe' }
  $binary = Join-Path $payload 'victory-gpu.exe'
  Copy-Item $exes[0] $binary
  $test_name = 'pipeline::host::tests::dev66_actual_draw_readiness_census'
  $available = & $binary --list
  if ($LASTEXITCODE -ne 0 -or -not ($available -contains "$($test_name): test")) { throw 'missing actual draw test' }
  $env:VICTORY_PSO_READINESS_CENSUS = '1'
  $env:VICTORY_DEV66_DXIL_EXPORT = Join-Path $payload 'dxil-fixtures'
  $test_log = Join-Path $payload 'draw-census.txt'
  & $binary $test_name --exact --ignored --nocapture --test-threads=1 2>&1 | Tee-Object -FilePath $test_log
  if ($LASTEXITCODE -ne 0) { throw 'actual draw test failed' }
  if (-not (Select-String -Quiet -SimpleMatch 'test result: ok. 1 passed; 0 failed;' $test_log)) { throw 'incomplete actual draw test' }
  if (-not (Select-String -Quiet -SimpleMatch 'DEV66_DRAW_CENSUS operations=1792' $test_log)) { throw 'missing actual readiness census' }
  if (@(Get-ChildItem $env:VICTORY_DEV66_DXIL_EXPORT -File).Count -ne 3) { throw 'missing three exact shader fixtures' }
  Write-Output 'DEV66_ACTUAL_DRAW_CENSUS_PASS'
} finally { Pop-Location }
@('source=f67f3ac292bae56137cba3344ea0529fbee09655','base=fb940ae57d36031be7447fbb34c1a6cfa7e3c5e4','family=dev66-actual-draw-census-v1','profile=diag-fast-correctness-v1','scope=actual-path-diagnostic-only') | Set-Content -Encoding ascii (Join-Path $payload 'source.txt')
