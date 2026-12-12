$ErrorActionPreference = 'Stop'
$PSNativeCommandUseErrorActionPreference = $true
$env:CARGO_INCREMENTAL = '0'
$source_sha = 'aec04e3d9e9f496050ac7646507a83773b658722'
$root = Join-Path $env:RUNNER_TEMP 'dev-combined-census'
$payload = $env:CI_ARTIFACT_DIR
New-Item -ItemType Directory -Force $root,$payload | Out-Null
git init -q $root
git -C $root config core.autocrlf false
git -C $root fetch --no-tags --depth=1 https://github.com/tommiehansen/VIctory-xmem.git $source_sha
git -C $root checkout --detach FETCH_HEAD
if ((git -C $root rev-parse HEAD).Trim() -ne $source_sha) { throw 'source mismatch' }
if ((git -C $root hash-object 'crates/victory-gpu/src/texture/pass.rs').Trim() -ne 'd91e8e15f41cb4d871217b031f67258fceffd4f5') { throw 'fixture blob mismatch: crates/victory-gpu/src/texture/pass.rs' }
if ((git -C $root hash-object 'crates/victory-gpu/src/host.rs').Trim() -ne '0c5e682e0700503bc82e72f91b99bd9641e0a7fa') { throw 'fixture blob mismatch: crates/victory-gpu/src/host.rs' }
if ((git -C $root hash-object 'crates/victory-gpu/src/resource.rs').Trim() -ne '19da6665ab48db85db9033ca9d54aff3b012609e') { throw 'fixture blob mismatch: crates/victory-gpu/src/resource.rs' }
if ((git -C $root hash-object 'crates/victory-gpu/src/draw.rs').Trim() -ne '1c5815194f7149ff606aab03d5b02b2b5b06688e') { throw 'fixture blob mismatch: crates/victory-gpu/src/draw.rs' }
if ((git -C $root hash-object 'crates/victory-gpu/src/pipeline.rs').Trim() -ne 'b4170c5fcbe7a00fecc04c40c642dedad2fd141e') { throw 'fixture blob mismatch: crates/victory-gpu/src/pipeline.rs' }
if ((git -C $root hash-object 'crates/victory-gpu/src/pipeline/make.rs').Trim() -ne '5e444ea6fab2fe5e071b5fc54477b4d6d35f2cbf') { throw 'fixture blob mismatch: crates/victory-gpu/src/pipeline/make.rs' }
if ((git -C $root hash-object 'crates/victory-gpu/src/descriptor.rs').Trim() -ne '5cfdbc4f5359e288787f8a3ebf721a7d7f6cbec0') { throw 'fixture blob mismatch: crates/victory-gpu/src/descriptor.rs' }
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
  Write-Output 'DEV_COMBINED_DIAGNOSTICS_COMPILE_PASS'
} finally { Pop-Location }
@('source=aec04e3d9e9f496050ac7646507a83773b658722','base=fb940ae57d36031be7447fbb34c1a6cfa7e3c5e4','family=combined-activation-census-v2','scope=compile-only-not-activation-proof') | Set-Content -Encoding ascii (Join-Path $payload 'source.txt')
