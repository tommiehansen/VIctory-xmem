$ErrorActionPreference = 'Stop'
$PSNativeCommandUseErrorActionPreference = $true
$env:CARGO_INCREMENTAL = '0'
$source_sha = '24286c3fe2b3868e1edba2791589d17bea7acfd1'
$root = Join-Path $env:RUNNER_TEMP 'dev-combined-census-v4'
$payload = $env:CI_ARTIFACT_DIR
New-Item -ItemType Directory -Force $root,$payload | Out-Null
git init -q $root
git -C $root config core.autocrlf false
git -C $root fetch --no-tags --depth=1 https://github.com/tommiehansen/VIctory-xmem.git $source_sha
git -C $root checkout --detach FETCH_HEAD
if ((git -C $root rev-parse HEAD).Trim() -ne $source_sha) { throw 'source mismatch' }
if ((git -C $root hash-object 'crates/victory-gpu/src/host.rs').Trim() -ne '077064b3d0a08a737665b43c92893f7c5658334e') { throw 'fixture blob mismatch: host.rs' }
if ((git -C $root hash-object 'crates/victory-gpu/src/list.rs').Trim() -ne 'eb05122288f24370618f86741528ae53a8283779') { throw 'fixture blob mismatch: list.rs' }
if ((git -C $root hash-object 'crates/victory-gpu/src/waits.rs').Trim() -ne 'f5dca2ba397101973f7a9b454d821f023f95b846') { throw 'fixture blob mismatch: waits.rs' }
if ((git -C $root hash-object 'crates/victory-gpu/src/draw.rs').Trim() -ne 'c96352e65f5311b576375153e769aed85f9cb599') { throw 'fixture blob mismatch: draw.rs' }
if ((git -C $root hash-object 'crates/victory-gpu/src/watch.rs').Trim() -ne '6afd671bec6e4e0d4026f3276e0ed40e9708fcf6') { throw 'fixture blob mismatch: watch.rs' }
Push-Location $root
try {
  & rustc +stable -Vv | Set-Content -Encoding ascii (Join-Path $payload 'rustc.txt')
  $build = Join-Path $payload 'gpu-build.jsonl'
  & cargo +stable test --locked --release -p victory-gpu --lib --features diagnostics --no-run --message-format=json-render-diagnostics 1> $build
  if ($LASTEXITCODE -ne 0) { throw 'combined diagnostic compile failed' }
  $exes = @()
  Get-Content $build | ForEach-Object {
    try { $item = $_ | ConvertFrom-Json } catch { $item = $null }
    if ($item -and $item.reason -eq 'compiler-artifact' -and $item.executable -and $item.profile.test -and $item.target.name -eq 'victory_gpu') { $exes += $item.executable }
  }
  if ($exes.Count -ne 1 -or -not (Test-Path $exes[0])) { throw 'expected single test exe' }
  $binary = Join-Path $payload 'victory-gpu.exe'
  Copy-Item $exes[0] $binary
  $tests = & $binary --list
  if ($LASTEXITCODE -ne 0 -or $tests.Count -lt 100) { throw 'test inventory missing' }
  $tests | Set-Content -Encoding ascii (Join-Path $payload 'tests.txt')
  $filters = @('joints_go_before_the_lists_that_begin_parts','a_walked_window_stays_in_its_buffer','host_barrier_retains_alias_and_uav_resources_without_partial_keep','a_write_through_another_view_is_reported_at_the_guarded_one','a_page_of_many_views_is_guarded_one_view_at_a_time')
  foreach ($filter in $filters) {
    $selected = @($tests | Where-Object { $_ -match ('::' + [regex]::Escape($filter) + ': test$') })
    if ($selected.Count -ne 1) { throw "test inventory mismatch: $filter" }
    $name = $selected[0] -replace ': test$',''
    & $binary $name --exact --test-threads=1 --nocapture | Tee-Object -FilePath (Join-Path $payload "$filter.txt")
    if ($LASTEXITCODE -ne 0) { throw "control test failed: $filter" }
  }
  Write-Output 'DEV_COMBINED_DIAGNOSTICS_V4_COMPILE_PASS'
} finally { Pop-Location }
@('source=24286c3fe2b3868e1edba2791589d17bea7acfd1','base=fb940ae57d36031be7447fbb34c1a6cfa7e3c5e4','family=combined-activation-census-v4','scope=compile-and-existing-controls-not-activation-proof') | Set-Content -Encoding ascii (Join-Path $payload 'source.txt')
