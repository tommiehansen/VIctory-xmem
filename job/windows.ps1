$ErrorActionPreference = 'Stop'
$PSNativeCommandUseErrorActionPreference = $true
$env:CARGO_INCREMENTAL = '0'
$env:VICTORY_D3D12_WARP = '1'
$source_sha = '3073209f741a71d19719627650b50f90b4c2d54a'
$root = Join-Path $env:RUNNER_TEMP 'dev36-rider-lifecycle'
$payload = $env:CI_ARTIFACT_DIR
New-Item -ItemType Directory -Force $root,$payload | Out-Null
git init -q $root
git -C $root config core.autocrlf false
git -C $root fetch --no-tags --depth=1 https://github.com/tommiehansen/VIctory-xmem.git $source_sha
git -C $root checkout --detach FETCH_HEAD
if ((git -C $root rev-parse HEAD).Trim() -ne $source_sha) { throw 'source mismatch' }
if ((git -C $root hash-object 'crates/victory-gpu/src/texture/pass.rs').Trim() -ne '76c117cdd257e894b136c2754e2868e10b453052') { throw 'pass blob mismatch' }
if ((git -C $root hash-object 'crates/victory-gpu/src/host.rs').Trim() -ne '8637c5c062d7b76c5d16b557cfdb1a114e9b12cd') { throw 'host blob mismatch' }
if ((git -C $root hash-object 'crates/victory-gpu/src/list.rs').Trim() -ne '9dd5fafe791ced859b7a9bdcdd4d34ee52274a10') { throw 'list blob mismatch' }
Push-Location $root
try {
  & rustc +stable -Vv | Set-Content -Encoding ascii (Join-Path $payload 'rustc.txt')
  $build = Join-Path $payload 'gpu-build.jsonl'
  & cargo +stable test --locked --release -p victory-gpu --lib --features diagnostics --no-run --message-format=json-render-diagnostics 1> $build
  if ($LASTEXITCODE -ne 0) { throw 'victory-gpu paired compile failed' }
  $exes = @()
  Get-Content $build | ForEach-Object {
    try { $item = $_ | ConvertFrom-Json } catch { $item = $null }
    if ($item -and $item.reason -eq 'compiler-artifact' -and $item.executable -and $item.profile.test -and $item.target.name -eq 'victory_gpu') { $exes += $item.executable }
  }
  if ($exes.Count -ne 1 -or -not (Test-Path $exes[0])) { throw 'expected single test exe' }
  $binary = Join-Path $payload 'victory-gpu.exe'
  Copy-Item $exes[0] $binary
  $log = Join-Path $payload 'rider-lifecycle-win.log'
  & $binary --exact texture::pass::rider_lifecycle_tests::full_pool_relay_texture_order_and_reuse --ignored --nocapture --test-threads=1 2>&1 | Tee-Object -FilePath $log
  if ($LASTEXITCODE -ne 0) { throw 'real rider relay lifecycle failed' }
  $result = Get-Content $log -Raw
  if ($result -notmatch 'test result: ok\. 1 passed; 0 failed') { throw 'lifecycle test not completed' }
  $rows = [regex]::Matches($result, 'RIDER_RELAY_LIFECYCLE round=([01]) riders=12 exact_bytes=3072 full_wait=1')
  if ($rows.Count -ne 2 -or $rows[0].Groups[1].Value -ne '0' -or $rows[1].Groups[1].Value -ne '1') { throw 'expected both exact full-pool lifecycle rows' }
  & cargo +stable check --locked --release -p victory-gpu
  if ($LASTEXITCODE -ne 0) { throw 'ordinary release check failed' }
} finally { Pop-Location }
@('source=3073209f741a71d19719627650b50f90b4c2d54a','production=1df3cbc6d56d14796e6a5d587288b287cf0d71c0','base=fb940ae57d36031be7447fbb34c1a6cfa7e3c5e4','family=rider-relay-lifecycle-v1','adapter=Windows-WARP-rider-lifecycle') | Set-Content -Encoding ascii (Join-Path $payload 'source.txt')
