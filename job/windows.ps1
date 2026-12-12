$ErrorActionPreference = 'Stop'
$PSNativeCommandUseErrorActionPreference = $true
$source_sha = '942919c96cb8cff0b38f5b138ce280a536d35694'
$root = Join-Path $env:RUNNER_TEMP 'dev66-ready-only-screen'
$payload = $env:CI_ARTIFACT_DIR
New-Item -ItemType Directory -Force $root,$payload | Out-Null
git init -q $root
git -C $root config core.autocrlf false
git -C $root fetch --no-tags --depth=1 https://github.com/tommiehansen/VIctory-xmem.git $source_sha
git -C $root checkout --detach FETCH_HEAD
if ((git -C $root rev-parse HEAD).Trim() -ne $source_sha) { throw 'source mismatch' }
if ((git -C $root hash-object crates/victory-gpu/src/pipeline/make.rs).Trim() -ne '96fee48b977830df214604f50df1859ebba56724') { throw 'pso diagnostics blob mismatch' }
if ((git -C $root hash-object crates/victory-gpu/src/draw.rs).Trim() -ne 'ff93249ec4ea9da2e79ae995ecd92ac9f5934b2a') { throw 'draw scope blob mismatch' }
if ((git -C $root hash-object crates/victory-gpu/src/pipeline.rs).Trim() -ne 'b4170c5fcbe7a00fecc04c40c642dedad2fd141e') { throw 'pipeline scope blob mismatch' }
if ((git -C $root hash-object crates/victory-gpu/src/pipeline/host.rs).Trim() -ne 'cf5527a778e1f5812d7468633f835bf235edb7be') { throw 'host fixture blob mismatch' }
$env:VICTORY_D3D12_WARP = '1'
Push-Location $root
try {
  & rustc +stable -Vv | Set-Content -Encoding ascii (Join-Path $payload 'rustc.txt')
  $build = Join-Path $payload 'gpu-build.jsonl'
  & cargo +stable test --locked --profile diag -p victory-gpu --lib --no-run --message-format=json-render-diagnostics 1> $build
  if ($LASTEXITCODE -ne 0) { throw 'Dev66 diagnostic compile failed' }
  $exes = @()
  Get-Content $build | ForEach-Object {
    try { $item = $_ | ConvertFrom-Json } catch { $item = $null }
    if ($item -and $item.reason -eq 'compiler-artifact' -and $item.executable -and $item.profile.test -and $item.target.name -eq 'victory_gpu') { $exes += $item.executable }
  }
  if ($exes.Count -ne 1 -or -not (Test-Path $exes[0])) { throw 'expected single test exe' }
  $binary = Join-Path $payload 'victory-gpu.exe'
  Copy-Item $exes[0] $binary
  $test_name = 'pipeline::host::tests::dev66_ready_only_paired'
  $available = & $binary --list
  if ($LASTEXITCODE -ne 0 -or -not ($available -contains "$($test_name): test")) { throw 'missing paired draw test' }
  $env:VICTORY_DEV66_SCREEN = '1'
  $env:VICTORY_DEV66_DXIL_EXPORT = Join-Path $payload 'dxil-fixtures'
  $test_log = Join-Path $payload 'draw-screen.txt'
  & $binary $test_name --exact --ignored --nocapture --test-threads=1 2>&1 | Tee-Object -FilePath $test_log
  if ($LASTEXITCODE -ne 0) { throw 'paired draw screen failed' }
  if (-not (Select-String -Quiet -SimpleMatch 'test result: ok. 1 passed; 0 failed;' $test_log)) { throw 'incomplete paired screen' }
  if (@(Select-String -SimpleMatch 'DEV66_PAIR ' $test_log).Count -ne 48) { throw 'missing paired cells' }
  if (@(Select-String -SimpleMatch 'B9_DIRECT_REPLAY_EXACT ' $test_log).Count -ne 144) { throw 'missing exact readbacks' }
  if (@(Get-ChildItem $env:VICTORY_DEV66_DXIL_EXPORT -File).Count -ne 3) { throw 'missing exact shader fixtures' }
  Write-Output 'DEV66_READY_ONLY_SCREEN_PASS'
} finally { Pop-Location }
@('source=942919c96cb8cff0b38f5b138ce280a536d35694','base=fb940ae57d36031be7447fbb34c1a6cfa7e3c5e4','family=dev66-ready-only-paired-v1','profile=diag-fast-correctness-v1','scope=optimized-nondiagnostics-screen-not-release-qualification') | Set-Content -Encoding ascii (Join-Path $payload 'source.txt')
