$ErrorActionPreference = 'Stop'
$PSNativeCommandUseErrorActionPreference = $true
$env:CARGO_INCREMENTAL = '0'
$env:VICTORY_D3D12_WARP = '1'
$source_sha = 'bd0952766ec55e9e2e9888b3d7c4e1ea7e8c0d5a'
$root = Join-Path $env:RUNNER_TEMP 'zero-mip-phase'
$payload = $env:CI_ARTIFACT_DIR
New-Item -ItemType Directory -Force $root,$payload | Out-Null
git init -q $root
git -C $root config core.autocrlf false
git -C $root fetch --no-tags --depth=1 https://github.com/tommiehansen/VIctory-xmem.git $source_sha
git -C $root checkout --detach FETCH_HEAD
if ((git -C $root rev-parse HEAD).Trim() -ne $source_sha) { throw 'source mismatch' }
$check = @{
  'crates/victory-gpu/src/texture.rs' = '10c105be2b07bec590f63867b21cd2b93d1579c8'
  'crates/victory-formats/src/texture.rs' = '91ca53ca4988edb89ef88b84f193c6388479be44'
}
foreach ($item in $check.GetEnumerator()) {
  if ((git -C $root hash-object $item.Key).Trim() -ne $item.Value) { throw ('source blob mismatch: ' + $item.Key) }
}
Push-Location $root
try {
  & rustc +stable -Vv | Set-Content -Encoding ascii (Join-Path $payload 'rustc.txt')
  $log = Join-Path $payload 'gpu-build.jsonl'
  & cargo +stable test --locked --release -p victory-gpu --lib --features diagnostics --no-run --message-format=json-render-diagnostics 1> $log
  if ($LASTEXITCODE -ne 0) { throw 'victory-gpu phase compile failed' }
  $exes = @()
  Get-Content $log | ForEach-Object {
    try { $item = $_ | ConvertFrom-Json } catch { $item = $null }
    if ($item -and $item.reason -eq 'compiler-artifact' -and $item.executable -and $item.profile.test -and $item.target.name -eq 'victory_gpu') { $exes += $item.executable }
  }
  if ($exes.Count -ne 1 -or -not (Test-Path $exes[0])) { throw 'expected single GPU test executable' }
  $binary = Join-Path $payload 'victory-gpu.exe'
  Copy-Item $exes[0] $binary
  $test = 'texture::zero_mip_refresh_phase_tests::zero_mip_full_refresh_paired'
  $log = Join-Path $payload 'zero-mip-phase.log'
  & $binary --exact $test --ignored --nocapture --test-threads=1 2>&1 | Tee-Object -FilePath $log
  if ($LASTEXITCODE -ne 0) { throw 'full refresh phase exact failed' }
  $result = Get-Content $log -Raw
  if ($result -notmatch 'test result: ok\. 1 passed; 0 failed') { throw 'full refresh test absent' }
  $rows = [regex]::Matches($result, 'ZERO_MIP_PHASE_PAIR case=\w+ blank=(?:true|false) block=(?:[0-9]|10|11) family=(?:ab|aa) leg=[0-3] candidate=(?:true|false) ns=\d+ copies=1 detiles=1 exact=1')
  if ($rows.Count -ne 960) { throw ('expected 960 full phase exact rows, got ' + $rows.Count) }
} finally { Pop-Location }
@('source=bd0952766ec55e9e2e9888b3d7c4e1ea7e8c0d5a','production=6c93f7b7356132716bd4e2554083fc564bfa62f9','base=8ee35728a6fb9b13e3bd3e45c0861f0ee15a3451','family=zero-mip-full-refresh-phase-v1','adapter=Windows-CPU-software-only') | Set-Content -Encoding ascii (Join-Path $payload 'source.txt')

