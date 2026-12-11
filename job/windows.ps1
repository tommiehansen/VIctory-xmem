$ErrorActionPreference = 'Stop'
$PSNativeCommandUseErrorActionPreference = $true
$env:CARGO_INCREMENTAL = '0'
$env:VICTORY_D3D12_WARP = '1'
$source_sha = '3d3717cadc587159183a1bdd50bd6ef7d530c25a'
$root = Join-Path $env:RUNNER_TEMP 'texture-prerefresh-live'
$payload = $env:CI_ARTIFACT_DIR
New-Item -ItemType Directory -Force $root,$payload | Out-Null
git init -q $root
git -C $root config core.autocrlf false
git -C $root fetch --no-tags --depth=1 https://github.com/tommiehansen/VIctory-xmem.git $source_sha
git -C $root checkout --detach FETCH_HEAD
if ((git -C $root rev-parse HEAD).Trim() -ne $source_sha) { throw 'source mismatch' }
$check = @{
  'crates/victory-gpu/src/host.rs' = '3d8c86dd4361a2646ebdac0243d6ad5373cf8b9b'
  'crates/victory-gpu/src/texture.rs' = '12dd0f7547478ca91fd08cc7f0d87d2529864667'
}
foreach ($item in $check.GetEnumerator()) {
  if ((git -C $root hash-object $item.Key).Trim() -ne $item.Value) { throw ('source blob mismatch: ' + $item.Key) }
}
Push-Location $root
try {
  & rustc +stable -Vv | Set-Content -Encoding ascii (Join-Path $payload 'rustc.txt')
  $build_log = Join-Path $payload 'build.jsonl'
  & cargo +stable test --locked --release -p victory-gpu --lib --features diagnostics --no-run --message-format=json-render-diagnostics 1> $build_log
  if ($LASTEXITCODE -ne 0) { throw 'victory-gpu test compile failed' }
  $exes = @()
  Get-Content $build_log | ForEach-Object {
    try { $item = $_ | ConvertFrom-Json } catch { $item = $null }
    if ($item -and $item.reason -eq 'compiler-artifact' -and $item.executable -and $item.profile.test -and $item.target.name -eq 'victory_gpu') { $exes += $item.executable }
  }
  if ($exes.Count -ne 1 -or -not (Test-Path $exes[0])) { throw 'expected single test exe' }
  $binary = Join-Path $payload 'victory-gpu.exe'
  Copy-Item $exes[0] $binary
  $test = 'texture::pre_refresh_live_tests::pre_refresh_actual_staging_paired'
  $log = Join-Path $payload 'prerefresh-live-paired.log'
  & $binary --exact $test --ignored --nocapture --test-threads=1 2>&1 | Tee-Object -FilePath $log
  if ($LASTEXITCODE -ne 0) { throw 'actual D3D12 staging fixture failed' }
  $result = Get-Content $log -Raw
  if ($result -notmatch 'test result: ok\. 1 passed; 0 failed') { throw 'actual staging test absent' }
  $rows = [regex]::Matches($result, 'PRE_REFRESH_PAIR n=(?:1|2|4|8) unchanged=(?:true|false) block=[0-7] family=(?:ab|aa) leg=[0-3] grouped=(?:true|false) ns=\d+ exact=1')
  if ($rows.Count -ne 512) { throw ('expected 512 exact rows, got ' + $rows.Count) }
} finally { Pop-Location }
@('source=3d3717cadc587159183a1bdd50bd6ef7d530c25a','production=bd271fe0bee6c0cc0d8277d023b68eae124666bd','base=8ee35728a6fb9b13e3bd3e45c0861f0ee15a3451','family=texture-prerefresh-live-v1','adapter=WARP-software-only') | Set-Content -Encoding ascii (Join-Path $payload 'source.txt')

