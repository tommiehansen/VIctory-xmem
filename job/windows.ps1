$ErrorActionPreference = 'Stop'
$PSNativeCommandUseErrorActionPreference = $true
$env:CARGO_INCREMENTAL = '0'
$source_sha = '92a45590cafb73abcea1dc29d4f9a14bbbbf9de8'
$root = Join-Path $env:RUNNER_TEMP 'dev46-mesh-rec-order'
$payload = $env:CI_ARTIFACT_DIR
New-Item -ItemType Directory -Force $root,$payload | Out-Null
git init -q $root
git -C $root config core.autocrlf false
git -C $root fetch --no-tags --depth=1 https://github.com/tommiehansen/VIctory-xmem.git $source_sha
git -C $root checkout --detach FETCH_HEAD
if ((git -C $root rev-parse HEAD).Trim() -ne $source_sha) { throw 'source mismatch' }
if ((git -C $root hash-object 'crates/victory-gpu/src/indirect/floor.rs').Trim() -ne '8417afb2674b5ac39e39c9253d5f94006f0288bd') { throw 'fixture blob mismatch' }
Push-Location $root
try {
  & rustc +stable -Vv | Set-Content -Encoding ascii (Join-Path $payload 'rustc.txt')
  $build = Join-Path $payload 'gpu-build.jsonl'
  & cargo +stable test --locked --release -p victory-gpu --lib --features diagnostics --no-run --message-format=json-render-diagnostics 1> $build
  if ($LASTEXITCODE -ne 0) { throw 'mesh fixture compile failed' }
  $exes = @()
  Get-Content $build | ForEach-Object {
    try { $item = $_ | ConvertFrom-Json } catch { $item = $null }
    if ($item -and $item.reason -eq 'compiler-artifact' -and $item.executable -and $item.profile.test -and $item.target.name -eq 'victory_gpu') { $exes += $item.executable }
  }
  if ($exes.Count -ne 1 -or -not (Test-Path $exes[0])) { throw 'expected single test exe' }
  $binary = Join-Path $payload 'victory-gpu.exe'
  Copy-Item $exes[0] $binary
  $tests = & $binary --list
  if ($LASTEXITCODE -ne 0 -or ($tests -notcontains 'indirect::floor::mesh_rec_interface_recording_ab_aa: test')) { throw 'missing mesh fixture' }
  $tests | Set-Content -Encoding ascii (Join-Path $payload 'tests.txt')
  Write-Output 'DEV46_REC_ORDER_COMPILE_PASS hardware execution intentionally deferred'
} finally { Pop-Location }
@('source=92a45590cafb73abcea1dc29d4f9a14bbbbf9de8','base=fb940ae57d36031be7447fbb34c1a6cfa7e3c5e4','family=mesh-rec-interface-recording-paired-v2','adapter=compile-only-hardware-required') | Set-Content -Encoding ascii (Join-Path $payload 'source.txt')
