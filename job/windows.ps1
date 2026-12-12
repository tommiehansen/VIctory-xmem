$ErrorActionPreference = 'Stop'
$PSNativeCommandUseErrorActionPreference = $true
$source_sha = '1f554ffbc79823148abe803a605b1f115437412d'
$root = Join-Path $env:RUNNER_TEMP 'dev58-window-control'
$payload = $env:CI_ARTIFACT_DIR
New-Item -ItemType Directory -Force $root,$payload | Out-Null
git init -q $root
git -C $root config core.autocrlf false
git -C $root fetch --no-tags --depth=1 https://github.com/tommiehansen/VIctory-xmem.git $source_sha
git -C $root checkout --detach FETCH_HEAD
if ((git -C $root rev-parse HEAD).Trim() -ne $source_sha) { throw 'source mismatch' }
if ((git -C $root hash-object crates/victory-gpu/src/draw.rs).Trim() -ne 'ee853084ce87820be168ea17809f6427832bf558') { throw 'draw blob mismatch' }
if ((git -C $root hash-object crates/victory-gpu/src/pipeline/host.rs).Trim() -ne '78201df0e118f220476602720e069ae6389bbcda') { throw 'pipeline blob mismatch' }
$env:VICTORY_D3D12_WARP = '1'
Push-Location $root
try {
  & rustc +stable -Vv | Set-Content -Encoding ascii (Join-Path $payload 'rustc.txt')
  $build = Join-Path $payload 'gpu-build.jsonl'
  & cargo +stable test --locked --profile diag -p victory-gpu --lib --features diagnostics --no-run --message-format=json-render-diagnostics 1> $build
  if ($LASTEXITCODE -ne 0) { throw 'diagnostic compile failed' }
  $exes = @()
  Get-Content $build | ForEach-Object {
    try { $item = $_ | ConvertFrom-Json } catch { $item = $null }
    if ($item -and $item.reason -eq 'compiler-artifact' -and $item.executable -and $item.profile.test -and $item.target.name -eq 'victory_gpu') { $exes += $item.executable }
  }
  if ($exes.Count -ne 1 -or -not (Test-Path $exes[0])) { throw 'expected single test exe' }
  $binary = Join-Path $payload 'victory-gpu.exe'
  Copy-Item $exes[0] $binary
  $tests = & $binary --list
  $selected = @($tests | Where-Object { $_ -match '::dev58_masked_window_clamp_control: test$' })
  if ($LASTEXITCODE -ne 0 -or $selected.Count -ne 1) { throw 'missing exact test' }
  $name = $selected[0] -replace ': test$',''
  $log = Join-Path $payload 'dev58-control.txt'
  & $binary $name --exact --ignored --nocapture --test-threads=1 | Tee-Object -FilePath $log
  if ($LASTEXITCODE -ne 0) { throw 'Dev58 correctness failed' }
  if (-not (Select-String -Quiet -SimpleMatch 'DEV58_MASKED_WINDOW_EXACT controls=192 words=12' $log)) { throw 'no activation proof' }
  Write-Output 'DEV58_MASKED_WINDOW_CONTROL_PASS'
} finally { Pop-Location }
@('source=1f554ffbc79823148abe803a605b1f115437412d','base=fb940ae57d36031be7447fbb34c1a6cfa7e3c5e4','family=dev58-masked-window-control-v1','profile=diag-fast-correctness-v1','scope=correctness-only') | Set-Content -Encoding ascii (Join-Path $payload 'source.txt')
