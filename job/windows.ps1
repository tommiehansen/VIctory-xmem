$ErrorActionPreference = 'Stop'
$PSNativeCommandUseErrorActionPreference = $true
$source_sha = 'f716fd1c0b393bcd277a932659f9c088062f9197'
$root = Join-Path $env:RUNNER_TEMP 'dev68-descriptor-test'
$payload = $env:CI_ARTIFACT_DIR
New-Item -ItemType Directory -Force $root,$payload | Out-Null
git init -q $root
git -C $root config core.autocrlf false
git -C $root fetch --no-tags --depth=1 https://github.com/tommiehansen/VIctory-xmem.git $source_sha
git -C $root checkout --detach FETCH_HEAD
if ((git -C $root rev-parse HEAD).Trim() -ne $source_sha) { throw 'source mismatch' }
if ((git -C $root hash-object crates/victory-gpu/src/descriptor.rs).Trim() -ne '3426cc1f6be2bf9284daac338abc717a83ccefbb') { throw 'descriptor blob mismatch' }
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
  $available = & $binary --list
  if ($LASTEXITCODE -ne 0) { throw 'test discovery failed' }
  $tests = @(
    'descriptor::tests::take_waiting_for_dedups_and_batches_removals',
    'descriptor::tests::waiting_slot_index_preserves_unique_order_and_eager_boundary',
    'descriptor::tests::waiting_slot_drain_detaches_index_and_preserves_new_announcements'
  )
  foreach ($test_name in $tests) {
    if (-not ($available -contains "$($test_name): test")) { throw "missing exact test $test_name" }
    $test_log = Join-Path $payload "$($test_name.Split('::')[-1]).txt"
    & $binary $test_name --exact --nocapture --test-threads=1 | Tee-Object -FilePath $test_log
    if ($LASTEXITCODE -ne 0) { throw "failed $test_name" }
    if (-not (Select-String -Quiet -SimpleMatch 'test result: ok. 1 passed; 0 failed;' $test_log)) { throw "incomplete $test_name" }
  }
  Write-Output 'DEV68_WAITING_DESCRIPTOR_EXACT_PASS tests=3'
} finally { Pop-Location }
@('source=f716fd1c0b393bcd277a932659f9c088062f9197','base=fb940ae57d36031be7447fbb34c1a6cfa7e3c5e4','family=dev68-waiting-descriptor-correctness-v1','profile=diag-fast-correctness-v1','scope=correctness-only') | Set-Content -Encoding ascii (Join-Path $payload 'source.txt')
