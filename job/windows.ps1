$ErrorActionPreference = 'Stop'
$PSNativeCommandUseErrorActionPreference = $true
$source_sha = '74b31f0b3c8177afe5886f4a84bf3e2f3b1d3bed'
$root = Join-Path $env:RUNNER_TEMP 'dev66-pso-readiness'
$payload = $env:CI_ARTIFACT_DIR
New-Item -ItemType Directory -Force $root,$payload | Out-Null
git init -q $root
git -C $root config core.autocrlf false
git -C $root fetch --no-tags --depth=1 https://github.com/tommiehansen/VIctory-xmem.git $source_sha
git -C $root checkout --detach FETCH_HEAD
if ((git -C $root rev-parse HEAD).Trim() -ne $source_sha) { throw 'source mismatch' }
if ((git -C $root hash-object crates/victory-gpu/src/pipeline/make.rs).Trim() -ne '686d3ae58cc2bb5e9cfc814238643188343f2cff') { throw 'pso diagnostics blob mismatch' }
if ((git -C $root hash-object crates/victory-gpu/src/draw.rs).Trim() -ne '1c5815194f7149ff606aab03d5b02b2b5b06688e') { throw 'draw scope blob mismatch' }
if ((git -C $root hash-object crates/victory-gpu/src/pipeline.rs).Trim() -ne 'b4170c5fcbe7a00fecc04c40c642dedad2fd141e') { throw 'pipeline scope blob mismatch' }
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
  $available = & $binary --list
  if ($LASTEXITCODE -ne 0) { throw 'test discovery failed' }
  $tests = @(
    'pipeline::make::readiness_census::tests::repeated_pending_counts_only_adjacent_pipeline_identity',
    'pipeline::make::readiness_census::tests::refused_resolution_does_not_count_as_ready'
  )
  foreach ($test_name in $tests) {
    if (-not ($available -contains "$($test_name): test")) { throw "missing exact test $test_name" }
    $test_log = Join-Path $payload "$($test_name.Split('::')[-1]).txt"
    & $binary $test_name --exact --nocapture --test-threads=1 | Tee-Object -FilePath $test_log
    if ($LASTEXITCODE -ne 0) { throw "failed $test_name" }
    if (-not (Select-String -Quiet -SimpleMatch 'test result: ok. 1 passed; 0 failed;' $test_log)) { throw "incomplete $test_name" }
  }
  Write-Output 'DEV66_PSO_READINESS_EXACT_PASS tests=2'
  $release = Join-Path $payload 'release-check.txt'
  & cargo +stable check --locked --release -p victory-gpu --lib --message-format=short 2>&1 | Tee-Object -FilePath $release
  if ($LASTEXITCODE -ne 0) { throw 'Dev66 ordinary release check failed' }
  Write-Output 'DEV66_PSO_READINESS_RELEASE_CHECK_PASS'
} finally { Pop-Location }
@('source=74b31f0b3c8177afe5886f4a84bf3e2f3b1d3bed','base=fb940ae57d36031be7447fbb34c1a6cfa7e3c5e4','family=dev66-pso-readiness-census-correctness-v1','profile=diag-fast-correctness-v1','scope=diagnostics-plus-ordinary-release') | Set-Content -Encoding ascii (Join-Path $payload 'source.txt')
