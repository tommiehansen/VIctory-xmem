$ErrorActionPreference = 'Stop'
$PSNativeCommandUseErrorActionPreference = $true
$source_sha = '5e1b45b2186ce3d638741702e1ac3a020ecffd67'
$root = Join-Path $env:RUNNER_TEMP 'dev68-descriptor-census'
$payload = $env:CI_ARTIFACT_DIR
New-Item -ItemType Directory -Force $root,$payload | Out-Null
git init -q $root
git -C $root config core.autocrlf false
git -C $root fetch --no-tags --depth=1 https://github.com/tommiehansen/VIctory-xmem.git $source_sha
git -C $root checkout --detach FETCH_HEAD
if ((git -C $root rev-parse HEAD).Trim() -ne $source_sha) { throw 'source mismatch' }
if ((git -C $root hash-object crates/victory-gpu/src/descriptor.rs).Trim() -ne '842a46df3f96c38ac061e93a2685dbad28e9db75') { throw 'descriptor census blob mismatch' }
$env:VICTORY_D3D12_WARP = '1'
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
  if ($LASTEXITCODE -ne 0) { throw 'test discovery failed' }
  $tests = @(
    'descriptor::waiting_census::tests::repeated_many_slot_announcements_are_counted',
    'descriptor::waiting_census::tests::drain_counts_resources_and_handles_without_pooling_them',
    'descriptor::tests::waiting_slot_index_preserves_unique_order_and_eager_boundary'
  )
  foreach ($test_name in $tests) {
    if (-not ($available -contains "$($test_name): test")) { throw "missing exact test $test_name" }
    $test_log = Join-Path $payload "$($test_name.Split('::')[-1]).txt"
    & $binary $test_name --exact --nocapture --test-threads=1 | Tee-Object -FilePath $test_log
    if ($LASTEXITCODE -ne 0) { throw "failed $test_name" }
    if (-not (Select-String -Quiet -SimpleMatch 'test result: ok. 1 passed; 0 failed;' $test_log)) { throw "incomplete $test_name" }
  }
  Write-Output 'DEV68_WAITING_DESCRIPTOR_CENSUS_EXACT_PASS tests=3'
} finally { Pop-Location }
@('source=5e1b45b2186ce3d638741702e1ac3a020ecffd67','base=fb940ae57d36031be7447fbb34c1a6cfa7e3c5e4','family=dev68-waiting-descriptor-census-v1','profile=diag-fast-correctness-v1','scope=diagnostics-only') | Set-Content -Encoding ascii (Join-Path $payload 'source.txt')
