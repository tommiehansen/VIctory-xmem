$ErrorActionPreference = 'Stop'
$PSNativeCommandUseErrorActionPreference = $true
$env:CARGO_INCREMENTAL = '0'
$env:VICTORY_D3D12_WARP = '0'
$source_sha = '47a319ee49c3edb13ae8fc4a253541811a0e50e4'
$root = Join-Path $env:RUNNER_TEMP 'guard-coverage-801'
$payload = $env:CI_ARTIFACT_DIR
New-Item -ItemType Directory -Force $root,$payload | Out-Null
git init -q $root
git -C $root config core.autocrlf false
git -C $root fetch --no-tags --depth=1 https://github.com/tommiehansen/VIctory-xmem.git $source_sha
git -C $root checkout --detach FETCH_HEAD
if ((git -C $root rev-parse HEAD).Trim() -ne $source_sha) { throw 'source mismatch' }
$check = @{
  'crates/victory-gpu/src/watch.rs' = '0e82487b80ce22e5263bb16760396064ae739963'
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
  $tests = @('guard_coverage_word_oracle','guard_coverage_mixed_smoke','a_write_through_another_view_is_reported_at_the_guarded_one','a_view_mapped_beside_a_guarded_one_makes_it_check_again','no_write_through_another_view_is_lost_between_askers','no_write_is_lost_beside_a_submission')
  foreach ($name in $tests) {
    $log = Join-Path $payload ($name + '.log')
    $module = switch ($name) {
      'no_write_through_another_view_is_lost_between_askers' { 'many_askers_tests' }
      'no_write_is_lost_beside_a_submission' { 'port7_tests' }
      default { 'tests' }
    }
    & (Join-Path $payload 'victory-gpu.exe') --exact "watch::${module}::$name" --nocapture --test-threads=1 2>&1 | Tee-Object -FilePath $log
    if ($LASTEXITCODE -ne 0) { throw "test failed: $name" }
    $result = Get-Content $log -Raw
    if ($result -notmatch 'test result: ok\. 1 passed; 0 failed') { throw "test absent: $name" }
    if ($name -eq 'guard_coverage_mixed_smoke') {
      $rows = [regex]::Matches($result, 'GUARD801 blocks=(2|64) shape=\S+ family=\S+ pair=0 leg=\d+ baseline=(?:true|false) rounds=\d+ calls=\d+ dirty=\d+ ns=\d+ exact=true')
      if ($rows.Count -ne 80) { throw ('expected 80 exact rows, got ' + $rows.Count) }
    }
  }
} finally { Pop-Location }
@('source=47a319ee49c3edb13ae8fc4a253541811a0e50e4', 'base=8ee35728a6fb9b13e3bd3e45c0861f0ee15a3451', 'family=guard-coverage-mixed-v1', 'runtime=native-Windows-CPU') | Set-Content -Encoding ascii (Join-Path $payload 'source.txt')
