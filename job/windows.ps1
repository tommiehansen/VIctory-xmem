$ErrorActionPreference = 'Stop'
$PSNativeCommandUseErrorActionPreference = $true
$env:CARGO_INCREMENTAL = '0'
$env:VICTORY_D3D12_WARP = '1'
Remove-Item Env:DEV_CLEAR_AMD -ErrorAction SilentlyContinue
$source_sha = '9caab5061f4b89b045ebea88990547606e4ab653'
$root = Join-Path $env:RUNNER_TEMP 'array-depth-clear-retest'
$payload = $env:CI_ARTIFACT_DIR
New-Item -ItemType Directory -Force $root,$payload | Out-Null
git init -q $root
git -C $root config core.autocrlf false
git -C $root fetch --no-tags --depth=1 https://github.com/tommiehansen/VIctory-xmem.git $source_sha
git -C $root checkout --detach FETCH_HEAD
if ((git -C $root rev-parse HEAD).Trim() -ne $source_sha) { throw 'source mismatch' }
$check = @{
  'crates/victory-gpu/src/host.rs' = '96319aa7ef79ba68c179d902191cd463f1beb4bc'
  'crates/victory-gpu/src/list.rs' = 'da50a73a56d60091a4461662a8ff72cb7d3bbe8c'
  'crates/victory-gpu/src/resource.rs' = '496475d6881db4c1dbbb7e3faf2db53328747aae'
  'crates/victory-gpu/src/host/stamps.rs' = 'a7360526d1b7f96f09541001d1e0d6030bd39e9e'
}
foreach ($item in $check.GetEnumerator()) {
  if ((git -C $root hash-object $item.Key).Trim() -ne $item.Value) { throw ('source blob mismatch: ' + $item.Key) }
}
Push-Location $root
try {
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
  & (Join-Path $payload 'victory-gpu.exe') dev838_same_binary_array_clear --nocapture --test-threads=1 2>&1 | Tee-Object -FilePath (Join-Path $payload 'windows-exact.log')
  if ($LASTEXITCODE -ne 0) { throw 'WARP exact test failed' }
  $results = Get-Content (Join-Path $payload 'windows-exact.log') -Raw
  if ($results -notmatch 'test result: ok\. 1 passed; 0 failed') { throw 'expected one exact fixture' }
  $exact = @{}
  $prior = @{}
  $rows = [regex]::Matches($results, 'ARRAY_SAME_(EXACT|PRIOR) pair=(\d+) arm=(\d+) case=(\d+) rep=(\d+) candidate=(true|false)([^\r\n]*)')
  foreach ($m in $rows) {
    $kind = $m.Groups[1].Value
    $p = [int]$m.Groups[2].Value
    $a = [int]$m.Groups[3].Value
    $c = [int]$m.Groups[4].Value
    $r = [int]$m.Groups[5].Value
    $candidate = $m.Groups[6].Value
    if ($p -ge 16 -or $a -ge 4 -or $c -ge 10 -or $r -ge $(if ($c -eq 1) { 1 } else { 4 })) { throw 'sample outside matrix' }
    $ab = ([int][math]::Floor($p / 2) % 2 -eq 0)
    $reverse = ([int][math]::Floor($p / 4) % 2 -ne 0)
    $inner = ($a -eq 1 -or $a -eq 2)
    $expected = $ab -and ($inner -xor $reverse)
    if ($candidate -ne $expected.ToString().ToLowerInvariant()) { throw 'candidate order mismatch' }
    $key = "$p/$a/$c/$r"
    $size = if ($c -eq 1) { 67108864 } elseif ($c -eq 6 -or $c -eq 7) { 524288 } else { 2097152 }
    $tail = $m.Groups[7].Value
    if ($kind -eq 'EXACT') {
      if ($exact.ContainsKey($key) -or $tail -notmatch ('^ ns=[1-9]\d* bytes=' + $size + '$')) { throw ('invalid exact row: ' + $key) }
      $exact[$key] = $true
    } else {
      if ($c -notin @(3,5) -or $prior.ContainsKey($key) -or $tail -ne (' bytes=' + $size)) { throw ('invalid prior row: ' + $key) }
      $prior[$key] = $true
    }
  }
  if ($exact.Count -ne 2368 -or $prior.Count -ne 512) { throw 'incomplete exact sample matrix' }
  if ([regex]::Matches($results, 'ARRAY_SAME_(EXACT|PRIOR) pair=').Count -ne $rows.Count) { throw 'malformed sample row' }
  if ($results -notmatch 'ARRAY_ADAPTER .*physical=false' -or $results -match 'ARRAY_SAME_(GPU|RAW) pair=') { throw 'WARP scope mismatch' }
} finally { Pop-Location }
@('source=9caab5061f4b89b045ebea88990547606e4ab653', 'base=6d35379e9622b490ffcd1ff6b77da212c4554aa5', 'family=838-full-array-narrow-ab-v2') | Set-Content -Encoding ascii (Join-Path $payload 'source.txt')
