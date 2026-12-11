$ErrorActionPreference = 'Stop'
$PSNativeCommandUseErrorActionPreference = $true
$env:CARGO_INCREMENTAL = '0'
$source_sha = '59107cc6abc34d5a830b03a11302ac9f3ad4c9b7'
$root = Join-Path $env:RUNNER_TEMP 'zero-detile-paired'
$payload = $env:CI_ARTIFACT_DIR
New-Item -ItemType Directory -Force $root,$payload | Out-Null
git init -q $root
git -C $root config core.autocrlf false
git -C $root fetch --no-tags --depth=1 https://github.com/tommiehansen/VIctory-xmem.git $source_sha
git -C $root checkout --detach FETCH_HEAD
if ((git -C $root rev-parse HEAD).Trim() -ne $source_sha) { throw 'source mismatch' }
$check = @{
  'crates/victory-formats/src/texture.rs' = '54ac05e662e78ea4a4aa59b15081690a3d8cd0b1'
  'crates/victory-gpu/src/texture.rs' = '7e55888d1ebaacdcbac9576078249677340cafbd'
}
foreach ($item in $check.GetEnumerator()) {
  if ((git -C $root hash-object $item.Key).Trim() -ne $item.Value) { throw ('source blob mismatch: ' + $item.Key) }
}
Push-Location $root
try {
  & rustc +stable -Vv | Set-Content -Encoding ascii (Join-Path $payload 'rustc.txt')
  $log = Join-Path $payload 'formats-build.jsonl'
  & cargo +stable test --locked --release -p victory-formats --lib --no-run --message-format=json-render-diagnostics 1> $log
  if ($LASTEXITCODE -ne 0) { throw 'victory-formats paired compile failed' }
  $exes = @()
  Get-Content $log | ForEach-Object {
    try { $item = $_ | ConvertFrom-Json } catch { $item = $null }
    if ($item -and $item.reason -eq 'compiler-artifact' -and $item.executable -and $item.profile.test -and $item.target.name -eq 'victory_formats') { $exes += $item.executable }
  }
  if ($exes.Count -ne 1 -or -not (Test-Path $exes[0])) { throw 'expected single formats test executable' }
  $binary = Join-Path $payload 'victory-formats.exe'
  Copy-Item $exes[0] $binary
  $test = 'texture::zero_detile_paired_tests::zero_mip_exact_paired_benchmark'
  $log = Join-Path $payload 'zero-detile-paired.log'
  & $binary --exact $test --ignored --nocapture --test-threads=1 2>&1 | Tee-Object -FilePath $log
  if ($LASTEXITCODE -ne 0) { throw 'zero-mip paired WARP/Windows CPU exact failed' }
  $result = Get-Content $log -Raw
  if ($result -notmatch 'test result: ok\. 1 passed; 0 failed') { throw 'zero-mip paired test absent' }
  $rows = [regex]::Matches($result, 'ZERO_MIP_PAIR case=\w+ blank=(?:true|false) block=(?:[0-9]|10|11) family=(?:ab|aa) leg=[0-3] candidate=(?:true|false) ns=\d+ exact=1')
  if ($rows.Count -ne 960) { throw ('expected 960 paired exact rows, got ' + $rows.Count) }
} finally { Pop-Location }
@('source=59107cc6abc34d5a830b03a11302ac9f3ad4c9b7','production=6c93f7b7356132716bd4e2554083fc564bfa62f9','base=8ee35728a6fb9b13e3bd3e45c0861f0ee15a3451','family=zero-detile-paired-v1','adapter=Windows-CPU-software-only') | Set-Content -Encoding ascii (Join-Path $payload 'source.txt')

