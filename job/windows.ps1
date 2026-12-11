$ErrorActionPreference = 'Stop'
$PSNativeCommandUseErrorActionPreference = $true
$env:CARGO_INCREMENTAL = '0'
$env:VICTORY_D3D12_WARP = '1'
$source_sha = '124271617230095819bf4c088a102b676cfe6b48'
$root = Join-Path $env:RUNNER_TEMP 'ordinary-ia-readback'
$payload = $env:CI_ARTIFACT_DIR
New-Item -ItemType Directory -Force $root,$payload | Out-Null
git init -q $root
git -C $root config core.autocrlf false
git -C $root fetch --no-tags --depth=1 https://github.com/tommiehansen/VIctory-xmem.git $source_sha
git -C $root checkout --detach FETCH_HEAD
if ((git -C $root rev-parse HEAD).Trim() -ne $source_sha) { throw 'source mismatch' }
$check = @{
  'crates/victory-gpu/src/host.rs' = '273457e6c572c8bd078a4210b1668ce70e0c2b83'
  'crates/victory-gpu/src/draw.rs' = '4cce63059b779b0a46743d130efd1438c74b3293'
  'crates/victory-gpu/src/draw/geometry_pair.rs' = '4c8cbc330ad6e06723869fe8d8aa08380f600b6f'
  'crates/victory-gpu/src/shadow.rs' = 'de57615bf827e0d8094d406eb41eedb15f0cb14f'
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
  & (Join-Path $payload 'victory-gpu.exe') --exact draw::geometry_pair::paired_ordinary_geometry_exact_smoke --nocapture --test-threads=1 2>&1 | Tee-Object -FilePath (Join-Path $payload 'windows-exact.log')
  if ($LASTEXITCODE -ne 0) { throw 'WARP paired exact smoke failed' }
  $results = Get-Content (Join-Path $payload 'windows-exact.log') -Raw
  if ($results -notmatch 'test result: ok\. 1 passed; 0 failed') { throw 'expected one exact fixture' }
  $rows = [regex]::Matches($results, 'IA_PAIR count=1024 phase=\S+ family=\S+ pair=\d+ leg=\d+ backing=two-sided-(?:device-local|host-visible) exact=16384 bytes=\d+')
  if ($rows.Count -ne 44) { throw ('expected 44 exact samples, got ' + $rows.Count) }
} finally { Pop-Location }
@('source=124271617230095819bf4c088a102b676cfe6b48', 'base=8ee35728a6fb9b13e3bd3e45c0861f0ee15a3451', 'family=ordinary-ia-paired-timeline-v1', 'adapter=WARP-software-only') | Set-Content -Encoding ascii (Join-Path $payload 'source.txt')
