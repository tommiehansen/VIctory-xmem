$ErrorActionPreference = 'Stop'
$PSNativeCommandUseErrorActionPreference = $true
$env:CARGO_INCREMENTAL = '0'
$env:VICTORY_D3D12_WARP = '1'
$source_sha = '6c93f7b7356132716bd4e2554083fc564bfa62f9'
$root = Join-Path $env:RUNNER_TEMP 'zero-detile-exact-screen'
$payload = $env:CI_ARTIFACT_DIR
New-Item -ItemType Directory -Force $root,$payload | Out-Null
git init -q $root
git -C $root config core.autocrlf false
git -C $root fetch --no-tags --depth=1 https://github.com/tommiehansen/VIctory-xmem.git $source_sha
git -C $root checkout --detach FETCH_HEAD
if ((git -C $root rev-parse HEAD).Trim() -ne $source_sha) { throw 'source mismatch' }
$check = @{
  'crates/victory-gpu/src/texture.rs' = '7e55888d1ebaacdcbac9576078249677340cafbd'
  'crates/victory-formats/src/texture.rs' = '91ca53ca4988edb89ef88b84f193c6388479be44'
}
foreach ($item in $check.GetEnumerator()) {
  if ((git -C $root hash-object $item.Key).Trim() -ne $item.Value) { throw ('source blob mismatch: ' + $item.Key) }
}
Push-Location $root
try {
  & rustc +stable -Vv | Set-Content -Encoding ascii (Join-Path $payload 'rustc.txt')
  $log1 = Join-Path $payload 'formats-build.jsonl'
  & cargo +stable test --locked --release -p victory-formats --lib --no-run --message-format=json-render-diagnostics 1> $log1
  if ($LASTEXITCODE -ne 0) { throw 'victory-formats test compile failed' }
  $log2 = Join-Path $payload 'gpu-build.jsonl'
  & cargo +stable test --locked --release -p victory-gpu --lib --features diagnostics --no-run --message-format=json-render-diagnostics 1> $log2
  if ($LASTEXITCODE -ne 0) { throw 'victory-gpu test compile failed' }
  $test_cases = @(
    @{ log=$log1; crate='victory_formats'; exe='victory-formats.exe'; cases=@('texture::zero_detile_exact_tests::zero_mips_match_tiled_detile_including_padding_and_tail','texture::zero_detile_exact_tests::zero_mips_preserve_invalid_bounds_failures') },
    @{ log=$log2; crate='victory_gpu'; exe='victory-gpu.exe'; cases=@('texture::allocation_costs::refresh_levels_ignores_recycled_read_buffer_and_tracks_valid_first') }
  )
  $count = 0
  foreach ($target in $test_cases) {
    $exes = @()
    Get-Content $target.log | ForEach-Object {
      try { $item = $_ | ConvertFrom-Json } catch { $item = $null }
      if ($item -and $item.reason -eq 'compiler-artifact' -and $item.executable -and $item.profile.test -and $item.target.name -eq $target.crate) { $exes += $item.executable }
    }
    if ($exes.Count -ne 1 -or -not (Test-Path $exes[0])) { throw ('expected single test exe ' + $target.crate) }
    $binary = Join-Path $payload $target.exe
    Copy-Item $exes[0] $binary
    foreach ($test in $target.cases) {
      $test_log = Join-Path $payload ('zero-detile-' + $count + '.log')
      & $binary --exact $test --nocapture --test-threads=1 2>&1 | Tee-Object -FilePath $test_log
      if ($LASTEXITCODE -ne 0) { throw ('zero-detile exact failed ' + $test) }
      if ((Get-Content $test_log -Raw) -notmatch 'test result: ok\. 1 passed; 0 failed') { throw ('missing exact test ' + $test) }
      $count++
    }
  }
  if ($count -ne 3) { throw 'expected 3/3 tests' }
} finally { Pop-Location }
@('source=6c93f7b7356132716bd4e2554083fc564bfa62f9','base=8ee35728a6fb9b13e3bd3e45c0861f0ee15a3451','family=zero-detile-exact-screen-v1','adapter=WARP-software-only') | Set-Content -Encoding ascii (Join-Path $payload 'source.txt')

