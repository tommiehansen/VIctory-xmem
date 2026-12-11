$ErrorActionPreference = 'Stop'
$PSNativeCommandUseErrorActionPreference = $true
$env:CARGO_INCREMENTAL = '0'
$env:VICTORY_D3D12_WARP = '1'
$source_sha = '9ddd7966026afe18991911a91eb13f10db9af05a'
$root = Join-Path $env:RUNNER_TEMP 'texture-journal-filter'
$payload = $env:CI_ARTIFACT_DIR
New-Item -ItemType Directory -Force $root,$payload | Out-Null
git init -q $root
git -C $root config core.autocrlf false
git -C $root fetch --no-tags --depth=1 https://github.com/tommiehansen/VIctory-xmem.git $source_sha
git -C $root checkout --detach FETCH_HEAD
if ((git -C $root rev-parse HEAD).Trim() -ne $source_sha) { throw 'source mismatch' }
$check = @{
  'crates/victory-gpu/src/frame.rs' = '8ab71f7c5b8ce5623fe7652e47a149b99fcb59d6'
  'crates/victory-gpu/src/watch.rs' = 'e3eb02bc77531edaf55eb660572c55038680b6d3'
  'crates/victory-gpu/src/texture.rs' = 'daa67d13ede7c55d9a15d94ca53367fd7ec1ff49'
  'crates/victory-gpu/src/texture/watch_journal_fixture.rs' = '1ab8f32a7c85e0df8374897c40e36aca7f48b172'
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
  $tests = @(
    @{ name='watch::texture_journal_filter_tests::texture_journal_range_oracle'; marker='TEX_JOURNAL_RANGE_PASS cases=130'; count=1 },
    @{ name='watch::texture_journal_filter_tests::texture_journal_actual_writes'; marker='TEX_JOURNAL_WRITES_PASS initial=8 dirty=3 ahead=1 concurrent_askers=3'; count=1 },
    @{ name='texture::watch_journal_fixture::texture_journal_refresh_controls'; marker='TEX_JOURNAL_REFRESH_PASS modes=2 mappings=2 mips=4 coming=1 remap=1 zero_epoch=1'; count=1 },
    @{ name='texture::watch_journal_fixture::texture_journal_registered_alias_audit'; marker='TEX_JOURNAL_ALIAS_AUDIT_PASS modes=2 mips=4 alias_writes=8 alias_remaps=2 audits=2'; count=1 },
    @{ name='texture::watch_journal_fixture::texture_journal_smoke'; marker='TEX_JOURNAL_PAIR kind='; count=96 }
  )
  foreach ($test in $tests) {
    $log = Join-Path $payload (($test.name -replace '::','-') + '.log')
    & (Join-Path $payload 'victory-gpu.exe') --exact $test.name --nocapture --test-threads=1 2>&1 | Tee-Object -FilePath $log
    if ($LASTEXITCODE -ne 0) { throw ('test failed: ' + $test.name) }
    $results = Get-Content $log -Raw
    if ($results -notmatch 'test result: ok\. 1 passed; 0 failed') { throw ('test absent: ' + $test.name) }
    if ([regex]::Matches($results, [regex]::Escape($test.marker)).Count -ne $test.count) { throw ('evidence mismatch: ' + $test.name) }
  }
} finally { Pop-Location }
@('source=9ddd7966026afe18991911a91eb13f10db9af05a', 'base=8ee35728a6fb9b13e3bd3e45c0861f0ee15a3451', 'family=texture-journal-filter-v1', 'adapter=WARP-software-only') | Set-Content -Encoding ascii (Join-Path $payload 'source.txt')
