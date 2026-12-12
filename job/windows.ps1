$ErrorActionPreference = 'Stop'
$PSNativeCommandUseErrorActionPreference = $true
$env:CARGO_INCREMENTAL = '0'
$source_sha = '6afc79b03bc8aa982f437e07cb1a993f640d1061'
$root = Join-Path $env:RUNNER_TEMP 'dev46-depth-immediate'
$payload = $env:CI_ARTIFACT_DIR
New-Item -ItemType Directory -Force $root,$payload | Out-Null
git init -q $root
git -C $root config core.autocrlf false
git -C $root fetch --no-tags --depth=1 https://github.com/tommiehansen/VIctory-xmem.git $source_sha
git -C $root checkout --detach FETCH_HEAD
if ((git -C $root rev-parse HEAD).Trim() -ne $source_sha) { throw 'source mismatch' }
if ((git -C $root hash-object 'crates/victory-gpu/src/indirect/floor.rs').Trim() -ne 'd18807b934196156fafc2e44ba77f5aaf690340f') { throw 'fixture blob mismatch' }
Push-Location $root
try {
  & rustc +stable -Vv | Set-Content -Encoding ascii (Join-Path $payload 'rustc.txt')
  $build = Join-Path $payload 'gpu-build.jsonl'
  & cargo +stable test --locked --release -p victory-gpu --lib --features diagnostics --no-run --message-format=json-render-diagnostics 1> $build
  if ($LASTEXITCODE -ne 0) { throw 'Dev46 source compile failed' }
  $exes = @()
  Get-Content $build | ForEach-Object {
    try { $item = $_ | ConvertFrom-Json } catch { $item = $null }
    if ($item -and $item.reason -eq 'compiler-artifact' -and $item.executable -and $item.profile.test -and $item.target.name -eq 'victory_gpu') { $exes += $item.executable }
  }
  if ($exes.Count -ne 1 -or -not (Test-Path $exes[0])) { throw 'expected single test exe' }
  $binary = Join-Path $payload 'victory-gpu.exe'
  Copy-Item $exes[0] $binary
  $tests = & $binary --list
  if ($LASTEXITCODE -ne 0 -or ($tests -notcontains 'indirect::floor::rec_depth_immediate_interface_recording_ab_aa: test')) { throw 'missing depth immediate fixture' }
  $tests | Set-Content -Encoding ascii (Join-Path $payload 'tests.txt')
  Write-Output 'DEV46_DEPTH_IMMEDIATE_COMPILE_PASS physical execution required'
} finally { Pop-Location }
@('source=6afc79b03bc8aa982f437e07cb1a993f640d1061','base=fb940ae57d36031be7447fbb34c1a6cfa7e3c5e4','family=dev46-depth-immediate-recording-v1','profile=release','adapter=compile-only-hardware-required') | Set-Content -Encoding ascii (Join-Path $payload 'source.txt')
