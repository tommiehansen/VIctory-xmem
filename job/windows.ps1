$ErrorActionPreference = 'Stop'
$PSNativeCommandUseErrorActionPreference = $true
$env:CARGO_INCREMENTAL = '0'
$env:VICTORY_D3D12_WARP = '1'
Remove-Item Env:DEV_CLEAR_AMD -ErrorAction SilentlyContinue
$source_sha = '5ccd1a7ee035e3aec42010f47fa8ea815e86f00f'
$root = Join-Path $env:RUNNER_TEMP 'array-depth-clear-retest'
$payload = $env:CI_ARTIFACT_DIR
New-Item -ItemType Directory -Force $root,$payload | Out-Null
git init -q $root
git -C $root config core.autocrlf false
git -C $root fetch --no-tags --depth=1 https://github.com/tommiehansen/VIctory-xmem.git $source_sha
git -C $root checkout --detach FETCH_HEAD
if ((git -C $root rev-parse HEAD).Trim() -ne $source_sha) { throw 'source mismatch' }
$check = @{
  'crates/victory-gpu/src/host.rs' = 'd1d855276b0a4988543771a5d9195cd8f7a8570f'
  'crates/victory-gpu/src/list.rs' = '923dfa5c8d9ea85c3011022d16601fd91f468e0b'
  'crates/victory-gpu/src/resource.rs' = '8fc4a438f9b90e253e5fcdef615d5afe4794e17d'
  'crates/victory-gpu/src/host/stamps.rs' = 'a7360526d1b7f96f09541001d1e0d6030bd39e9e'
}
foreach ($item in $check.GetEnumerator()) {
  if ((git -C $root hash-object $item.Key).Trim() -ne $item.Value) { throw ('source blob mismatch: ' + $item.Key) }
}
Push-Location $root
try {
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
  & (Join-Path $payload 'victory-gpu.exe') dev838_same_binary_array_clear --nocapture --test-threads=1 2>&1 | Tee-Object -FilePath (Join-Path $payload 'windows-exact.log')
  if ($LASTEXITCODE -ne 0) { throw 'WARP exact test failed' }
  $results = Get-Content (Join-Path $payload 'windows-exact.log') -Raw
  if ($results -notmatch 'test result: ok\. 1 passed; 0 failed') { throw 'expected one exact fixture' }
  if ([regex]::Matches($results, 'ARRAY_SAME_EXACT pair=').Count -ne 512) { throw 'expected 512 exact readbacks' }
  if ([regex]::Matches($results, 'ARRAY_SAME_PRIOR pair=').Count -ne 128) { throw 'expected 128 prior reads' }
  if ($results -notmatch 'ARRAY_ADAPTER .*physical=false' -or $results -match 'ARRAY_SAME_GPU pair=') { throw 'WARP scope mismatch' }
} finally { Pop-Location }
@('source=5ccd1a7ee035e3aec42010f47fa8ea815e86f00f', 'base=fd3fb8f369c5a43ed9776654340a38454c40a28b', 'family=838-full-array-current-main-ab-v1') | Set-Content -Encoding ascii (Join-Path $payload 'source.txt')
