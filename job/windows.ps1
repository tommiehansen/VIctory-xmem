$ErrorActionPreference = 'Stop'
$PSNativeCommandUseErrorActionPreference = $true
$env:CARGO_INCREMENTAL = '0'
$env:VICTORY_D3D12_WARP = '1'
$source_sha = 'c5fad32a5c1f8e786cac84c86a5ee4b6eeafb982'
$root = Join-Path $env:RUNNER_TEMP 'dev37-decode-reuse'
$payload = $env:CI_ARTIFACT_DIR
New-Item -ItemType Directory -Force $root,$payload | Out-Null
git init -q $root
git -C $root config core.autocrlf false
git -C $root fetch --no-tags --depth=1 https://github.com/tommiehansen/VIctory-xmem.git $source_sha
git -C $root checkout --detach FETCH_HEAD
if ((git -C $root rev-parse HEAD).Trim() -ne $source_sha) { throw 'source mismatch' }
if ((git -C $root hash-object 'crates/victory-hle/src/modules/dstorage.rs').Trim() -ne '725d707fdbd2d1bd9fd6d55f21d4a6546ba30c5e') { throw 'source blob mismatch' }
Push-Location $root
try {
  & rustc +stable -Vv | Set-Content -Encoding ascii (Join-Path $payload 'rustc.txt')
  $build = Join-Path $payload 'hle-build.jsonl'
  & cargo +stable test --locked --release -p victory-hle --lib --features diagnostics --no-run --message-format=json-render-diagnostics 1> $build
  if ($LASTEXITCODE -ne 0) { throw 'victory-hle paired compile failed' }
  $exes = @()
  Get-Content $build | ForEach-Object {
    try { $item = $_ | ConvertFrom-Json } catch { $item = $null }
    if ($item -and $item.reason -eq 'compiler-artifact' -and $item.executable -and $item.profile.test -and $item.target.name -eq 'victory_hle') { $exes += $item.executable }
  }
  if ($exes.Count -ne 1 -or -not (Test-Path $exes[0])) { throw 'expected single test exe' }
  $binary = Join-Path $payload 'victory-hle.exe'
  Copy-Item $exes[0] $binary
  $unitlog = Join-Path $payload 'decode-tests-win.log'
  & $binary 'modules::dstorage::tests::' --nocapture --test-threads=1 2>&1 | Tee-Object -FilePath $unitlog
  if ($LASTEXITCODE -ne 0 -or (Get-Content $unitlog -Raw) -notmatch 'test result: ok\. 25 passed; 0 failed; 1 ignored;') { throw 'dstorage correctness failed' }
  $log = Join-Path $payload 'decode-paired-win.log'
  & $binary --exact modules::dstorage::tests::decoded_file_actual_ab_aa --ignored --nocapture --test-threads=1 2>&1 | Tee-Object -FilePath $log
  if ($LASTEXITCODE -ne 0) { throw 'paired decode test failed' }
  $result = Get-Content $log -Raw
  if ($result -notmatch 'test result: ok\. 1 passed; 0 failed') { throw 'paired decode test not completed' }
  $rows = [regex]::Matches($result, 'DECODE_PAIR threads=(?:1|4) duplicate=(?:0|50|95) warm=(?:true|false) seed=[01] block=\d+ family=(?:ab|aa) leg=[0-3] candidate=(?:true|false) ns=\d+ worker_ns=\d+ p99=\d+ retained=\d+ exact=1')
  if ($rows.Count -ne 1248) { throw ('expected 1248 exact rows, got ' + $rows.Count) }
  & cargo +stable check --locked --release -p victory-hle
  if ($LASTEXITCODE -ne 0) { throw 'ordinary release check failed' }
} finally { Pop-Location }
@('source=c5fad32a5c1f8e786cac84c86a5ee4b6eeafb982','production=8bbbfa3f8236ab7025038650bc061281937ab2af','base=fb940ae57d36031be7447fbb34c1a6cfa7e3c5e4','family=dstorage-decode-reuse-paired-v1','adapter=Windows-WARP-cpu-decode') | Set-Content -Encoding ascii (Join-Path $payload 'source.txt')
