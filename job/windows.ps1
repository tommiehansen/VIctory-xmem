$ErrorActionPreference = 'Stop'
$PSNativeCommandUseErrorActionPreference = $true
$env:CARGO_INCREMENTAL = '0'
$env:VICTORY_D3D12_WARP = '1'
$source_sha = 'bd271fe0bee6c0cc0d8277d023b68eae124666bd'
$root = Join-Path $env:RUNNER_TEMP 'texture-prerefresh-screen'
$payload = $env:CI_ARTIFACT_DIR
New-Item -ItemType Directory -Force $root,$payload | Out-Null
git init -q $root
git -C $root config core.autocrlf false
git -C $root fetch --no-tags --depth=1 https://github.com/tommiehansen/VIctory-xmem.git $source_sha
git -C $root checkout --detach FETCH_HEAD
if ((git -C $root rev-parse HEAD).Trim() -ne $source_sha) { throw 'source mismatch' }
$check = @{
  'crates/victory-gpu/src/host.rs' = '3d8c86dd4361a2646ebdac0243d6ad5373cf8b9b'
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
  $tests = @(
    'host::pre_refresh_parallel_tests::pre_refresh_dedup_keeps_first_identity_and_order',
    'host::pre_refresh_parallel_tests::pre_refresh_parallel_requires_disjoint_spans'
  )
  $count = 0
  foreach ($test in $tests) {
    $log = Join-Path $payload ("prerefresh-exact-" + $count + ".log")
    & (Join-Path $payload 'victory-gpu.exe') --exact $test --nocapture --test-threads=1 2>&1 | Tee-Object -FilePath $log
    if ($LASTEXITCODE -ne 0) { throw ('pre-refresh exact test failed ' + $test) }
    if ((Get-Content $log -Raw) -notmatch 'test result: ok\. 1 passed; 0 failed') { throw ('missing exact test ' + $test) }
    $count++
  }
  if ($count -ne 2) { throw 'expected 2/2 tests' }
} finally { Pop-Location }
@('source=bd271fe0bee6c0cc0d8277d023b68eae124666bd','base=8ee35728a6fb9b13e3bd3e45c0861f0ee15a3451','family=texture-prerefresh-two-worker-screen-v1','adapter=WARP-software-only') | Set-Content -Encoding ascii (Join-Path $payload 'source.txt')

