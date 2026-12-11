$ErrorActionPreference = 'Stop'
$PSNativeCommandUseErrorActionPreference = $true
$env:CARGO_INCREMENTAL = '0'
$env:VICTORY_D3D12_WARP = '1'
$source_sha = 'c96d21c169fabe38788ef1920eded641281ab3fe'
$root = Join-Path $env:RUNNER_TEMP 'dev-card-room-profile'
$payload = $env:CI_ARTIFACT_DIR
New-Item -ItemType Directory -Force $root,$payload | Out-Null
git init -q $root
git -C $root config core.autocrlf false
git -C $root fetch --no-tags --depth=1 https://github.com/tommiehansen/VIctory-xmem.git $source_sha
git -C $root checkout --detach FETCH_HEAD
if ((git -C $root rev-parse HEAD).Trim() -ne $source_sha) { throw 'source mismatch' }
if ((git -C $root hash-object 'crates/victory-gpu/src/card_pool.rs').Trim() -ne '7b325786e7deb81e0f2dec6143090b54f61598ae') { throw 'card_pool source blob mismatch' }
Push-Location $root
try {
  & rustc +stable -Vv | Set-Content -Encoding ascii (Join-Path $payload 'rustc.txt')
  $build = Join-Path $payload 'gpu-build.jsonl'
  & cargo +stable test --locked --release -p victory-gpu --lib --features diagnostics --no-run --message-format=json-render-diagnostics 1> $build
  if ($LASTEXITCODE -ne 0) { throw 'victory-gpu card room compile failed' }
  $exes = @()
  Get-Content $build | ForEach-Object {
    try { $item = $_ | ConvertFrom-Json } catch { $item = $null }
    if ($item -and $item.reason -eq 'compiler-artifact' -and $item.executable -and $item.profile.test -and $item.target.name -eq 'victory_gpu') { $exes += $item.executable }
  }
  if ($exes.Count -ne 1 -or -not (Test-Path $exes[0])) { throw 'expected single test exe' }
  $binary = Join-Path $payload 'victory-gpu.exe'
  Copy-Item $exes[0] $binary
  $test = 'card_pool::room_profile_tests::room_selection_physical_profile'
  $log = Join-Path $payload 'card-room-profile.log'
  & $binary --exact $test --ignored --nocapture --test-threads=1 2>&1 | Tee-Object -FilePath $log
  if ($LASTEXITCODE -ne 0) { throw 'real room profile failed' }
  $result = Get-Content $log -Raw
  if ($result -notmatch 'test result: ok\. 1 passed; 0 failed') { throw 'profile test absent' }
  $rows = [regex]::Matches($result, 'CARD_ROOM_PROFILE scenario=(?:empty|fragmented|dense_one|full) blocks=(?:1|2|4|8|16|32) slots=[1-4] calls=16384 ns_per_call=\d+ exact=1')
  if ($rows.Count -ne 96) { throw ('expected 96 real room profiles, got ' + $rows.Count) }
  $controls = @(
    'card_pool::tests::masks_cover_the_slots_asked',
    'card_pool::tests::room_finds_runs_of_free_slots',
    'card_pool::tests::a_slot_is_taken_again_only_when_nothing_holds_its_buffer',
    'card_pool::tests::room_prefers_fullest_block_and_trim_empty_remaps_live_blocks'
  )
  foreach ($test in $controls) {
    $log = Join-Path $payload (($test.Split('::')[-1]) + '.log')
    & $binary --exact $test --nocapture --test-threads=1 2>&1 | Tee-Object -FilePath $log
    if ($LASTEXITCODE -ne 0) { throw ('pool control failed: ' + $test) }
    if ((Get-Content $log -Raw) -notmatch 'test result: ok\. 1 passed; 0 failed') { throw ('pool control absent: ' + $test) }
  }
} finally { Pop-Location }
@('source=c96d21c169fabe38788ef1920eded641281ab3fe','production=6d35379e9622b490ffcd1ff6b77da212c4554aa5','base=6d35379e9622b490ffcd1ff6b77da212c4554aa5','family=card-pool-room-profile-v1','adapter=Windows-WARP-real-device') | Set-Content -Encoding ascii (Join-Path $payload 'source.txt')
