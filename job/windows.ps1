$ErrorActionPreference = 'Stop'
$PSNativeCommandUseErrorActionPreference = $true
$env:CARGO_INCREMENTAL = '0'
$env:VICTORY_D3D12_WARP = '0'
$source_sha = 'a6b15f6c0bfd876b29675d76a4c0a02d17538470'
$root = Join-Path $env:RUNNER_TEMP 'placeholder-guard-walk'
$payload = $env:CI_ARTIFACT_DIR
New-Item -ItemType Directory -Force $root,$payload | Out-Null
git init -q $root
git -C $root config core.autocrlf false
git -C $root fetch --no-tags --depth=1 https://github.com/tommiehansen/VIctory-xmem.git $source_sha
git -C $root checkout --detach FETCH_HEAD
if ((git -C $root rev-parse HEAD).Trim() -ne $source_sha) { throw 'source mismatch' }
$check = @{
  'crates/victory-gpu/src/watch.rs' = '39a81009a1760bf3b6e8316a5468a0e180f4998d'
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
  & (Join-Path $payload 'victory-gpu.exe') placeholder_run_only_caches_class_wide_failures --nocapture --test-threads=1 2>&1 | Tee-Object -FilePath (Join-Path $payload 'classifier.log')
  if ($LASTEXITCODE -ne 0) { throw 'classifier test failed' }
  if ((Get-Content (Join-Path $payload 'classifier.log') -Raw) -notmatch 'test result: ok\. 1 passed; 0 failed') { throw 'classifier test absent' }
  & (Join-Path $payload 'victory-gpu.exe') placeholder_wine_protect_walk_exact --nocapture --test-threads=1 2>&1 | Tee-Object -FilePath (Join-Path $payload 'windows-exact.log')
  if ($LASTEXITCODE -ne 0) { throw 'guard walk failed' }
  $results = Get-Content (Join-Path $payload 'windows-exact.log') -Raw
  if ($results -notmatch 'test result: ok\. 1 passed; 0 failed' -or $results -notmatch 'PLACEHOLDER_WALK exact=672') { throw 'guard test absent' }
  $rows = [regex]::Matches($results, 'PLACEHOLDER_WALK case=(\d+) pair=(\d+) arm=(\d+) candidate=(true|false) status=(0x[0-9a-f]+) queries=(\d+) ns=(\d+)')
  if ($rows.Count -ne 672) { throw 'incorrect sample count' }
  $seen = @{}
  foreach ($m in $rows) {
    $g = $m.Groups
    $c=[int]$g[1].Value; $p=[int]$g[2].Value; $a=[int]$g[3].Value
    $candidate = ($p % 2 -eq 0) -and (($a -in @(1,2)) -ne ([math]::Floor($p/2) % 2 -ne 0))
    $key="$c/$p/$a"
    if ($c -gt 6 -or $p -gt 23 -or $a -gt 3 -or $seen.ContainsKey($key) -or $g[4].Value -ne $candidate.ToString().ToLowerInvariant()) { throw "bad sample identity $key" }
    $seen[$key]=$true
    if ([long]$g[7].Value -le 0) { throw "nonpositive timing $key" }
  }
} finally { Pop-Location }
@('source=a6b15f6c0bfd876b29675d76a4c0a02d17538470', 'base=6d35379e9622b490ffcd1ff6b77da212c4554aa5', 'family=placeholder-wine-guard-v1', 'runtime=native-Windows-CPU') | Set-Content -Encoding ascii (Join-Path $payload 'source.txt')
