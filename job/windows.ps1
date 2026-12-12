$ErrorActionPreference = 'Stop'
$PSNativeCommandUseErrorActionPreference = $true
$env:CARGO_INCREMENTAL = '0'
$source_sha = 'b2f1333325861443ade81b5185e3a36eac21c85a'
$root = Join-Path $env:RUNNER_TEMP 'dev-combined-census-v3'
$payload = $env:CI_ARTIFACT_DIR
New-Item -ItemType Directory -Force $root,$payload | Out-Null
git init -q $root
git -C $root config core.autocrlf false
git -C $root fetch --no-tags --depth=1 https://github.com/tommiehansen/VIctory-xmem.git $source_sha
git -C $root checkout --detach FETCH_HEAD
if ((git -C $root rev-parse HEAD).Trim() -ne $source_sha) { throw 'source mismatch' }
if ((git -C $root hash-object 'crates/victory-gpu/src/queue/behind.rs').Trim() -ne '08548c5831e100bdafa5c21c6c3ad0dd355f5ca3') { throw 'fixture blob mismatch: crates/victory-gpu/src/queue/behind.rs' }
if ((git -C $root hash-object 'crates/victory-gpu/src/waits.rs').Trim() -ne '9dbc386d33e10f30f4a246f0d0f536dc845df4ed') { throw 'fixture blob mismatch: crates/victory-gpu/src/waits.rs' }
if ((git -C $root hash-object 'crates/victory-gpu/src/records.rs').Trim() -ne '42fecc08782ab0380512fc4e953e7a5f6c8c5bb9') { throw 'fixture blob mismatch: crates/victory-gpu/src/records.rs' }
Push-Location $root
try {
  & rustc +stable -Vv | Set-Content -Encoding ascii (Join-Path $payload 'rustc.txt')
  $build = Join-Path $payload 'gpu-build.jsonl'
  & cargo +stable test --locked --release -p victory-gpu --lib --features diagnostics --no-run --message-format=json-render-diagnostics 1> $build
  if ($LASTEXITCODE -ne 0) { throw 'combined diagnostic compile failed' }
  $exes = @()
  Get-Content $build | ForEach-Object {
    try { $item = $_ | ConvertFrom-Json } catch { $item = $null }
    if ($item -and $item.reason -eq 'compiler-artifact' -and $item.executable -and $item.profile.test -and $item.target.name -eq 'victory_gpu') { $exes += $item.executable }
  }
  if ($exes.Count -ne 1 -or -not (Test-Path $exes[0])) { throw 'expected single test exe' }
  $binary = Join-Path $payload 'victory-gpu.exe'
  Copy-Item $exes[0] $binary
  $tests = & $binary --list
  if ($LASTEXITCODE -ne 0 -or $tests.Count -lt 100) { throw 'test inventory missing' }
  $tests | Set-Content -Encoding ascii (Join-Path $payload 'tests.txt')
  $pair_tests = @($tests | Where-Object { $_ -match 'pair_census_.*: test$' })
  if ($pair_tests.Count -ne 2) { throw 'expected two barrier census tests' }
  & $binary pair_census_ --nocapture | Tee-Object -FilePath (Join-Path $payload 'barrier-pair-tests.txt')
  if ($LASTEXITCODE -ne 0) { throw 'barrier census tests failed' }
  Write-Output 'DEV_COMBINED_DIAGNOSTICS_V3_COMPILE_PASS'
} finally { Pop-Location }
@('source=b2f1333325861443ade81b5185e3a36eac21c85a','base=fb940ae57d36031be7447fbb34c1a6cfa7e3c5e4','family=combined-activation-census-v3','scope=compile-and-pair-tests-not-activation-proof') | Set-Content -Encoding ascii (Join-Path $payload 'source.txt')
