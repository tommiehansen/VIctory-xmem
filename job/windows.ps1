$ErrorActionPreference = 'Stop'
$PSNativeCommandUseErrorActionPreference = $true
$env:CARGO_INCREMENTAL = '0'
$env:VICTORY_D3D12_WARP = '1'
$source_sha = 'b4c625e5b270d65642e40293599cd3bb2ea8a570'
$root = Join-Path $env:RUNNER_TEMP 'dev32-dstorage-paired'
$payload = $env:CI_ARTIFACT_DIR
New-Item -ItemType Directory -Force $root,$payload | Out-Null
git init -q $root
git -C $root config core.autocrlf false
git -C $root fetch --no-tags --depth=1 https://github.com/tommiehansen/VIctory-xmem.git $source_sha
git -C $root checkout --detach FETCH_HEAD
if ((git -C $root rev-parse HEAD).Trim() -ne $source_sha) { throw 'source mismatch' }
if ((git -C $root hash-object 'crates/victory-hle/src/modules/dstorage.rs').Trim() -ne 'cbed0e8ca31205d18422fadf792a780e2925a82a') { throw 'test/production source blob mismatch' }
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
  $unitlog = Join-Path $payload 'dstorage-tests-win.log'
  & $binary 'modules::dstorage::tests::' --nocapture --test-threads=1 2>&1 | Tee-Object -FilePath $unitlog
  if ($LASTEXITCODE -ne 0) { throw 'DirectStorage correctness tests failed' }
  if ((Get-Content $unitlog -Raw) -notmatch 'test result: ok\. 23 passed; 0 failed; 1 ignored') { throw 'expected 23 DirectStorage tests and one ignored benchmark' }
  $test = 'modules::dstorage::tests::scheduler_single_pass_actual_ab_aa'
  $log = Join-Path $payload 'dstorage-paired-win.log'
  & $binary --exact $test --ignored --nocapture --test-threads=1 2>&1 | Tee-Object -FilePath $log
  if ($LASTEXITCODE -ne 0) { throw 'paired scheduler test failed' }
  $result = Get-Content $log -Raw
  if ($result -notmatch 'test result: ok\. 1 passed; 0 failed') { throw 'paired test not completed' }
  $rows = [regex]::Matches($result, 'DSTORAGE_PAIR mode=(?:fair|oldest) lanes=(?:1|2|4|16|32|64) workers=(?:1|8) seed=[01] block=\d+ family=(?:ab|aa) leg=[0-3] candidate=(?:true|false) ns=\d+ exact=1')
  if ($rows.Count -ne 2496) { throw ('expected 2496 exact rows, got ' + $rows.Count) }
  & cargo +stable check --locked --release -p victory-hle
  if ($LASTEXITCODE -ne 0) { throw 'ordinary release check failed' }
} finally { Pop-Location }
@('source=b4c625e5b270d65642e40293599cd3bb2ea8a570','production=b4c625e5b270d65642e40293599cd3bb2ea8a570','base=c230027a2bc6a28285e20057757ea875e34681f3','family=dstorage-single-pass-paired-v1','adapter=Windows-WARP-cpu-scheduler') | Set-Content -Encoding ascii (Join-Path $payload 'source.txt')
