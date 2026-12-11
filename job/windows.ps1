$ErrorActionPreference = 'Stop'
$PSNativeCommandUseErrorActionPreference = $true
$env:CARGO_INCREMENTAL = '0'
$env:VICTORY_D3D12_WARP = '1'
$base = '2d84d2940a569cf722685e3535db204ad115b73a'
$out = $env:CI_ARTIFACT_DIR
$root = Join-Path $env:RUNNER_TEMP 'dev2-root-offset-current'
New-Item -ItemType Directory -Force $root,$out | Out-Null
git init -q $root
git -C $root config core.autocrlf false
git -C $root fetch --no-tags --depth=1 https://github.com/tommiehansen/VIctory-xmem.git $base
git -C $root checkout --detach FETCH_HEAD
if ((git -C $root rev-parse HEAD).Trim() -ne $base) { throw 'source mismatch' }
$expected = @{
 'crates/victory-gpu/src/draw.rs' = 'b15388c41a4226e7cc2c21ca5cc9f89e0ac95a8e'
 'crates/victory-gpu/src/descriptor/host.rs' = 'b451fdf6659bbcb4f773dc96cfff40c97d837e3e'
 'crates/victory-gpu/src/shadow.rs' = 'cdcd0769bf3a79033a71718d8b2e14629040e0e4'
}
foreach ($file in $expected.Keys) {
 if ((git -C $root rev-parse "HEAD:$file").Trim() -ne $expected[$file]) { throw "fixture mismatch: $file" }
}
Push-Location $root
try {
 rustc +stable -Vv | Set-Content -Encoding ascii (Join-Path $out 'rustc.txt')
 foreach ($mode in @('normal','diagnostics')) {
  $build_args = @('test','--locked','--release','-p','victory-gpu','--lib','--no-run','--message-format=json-render-diagnostics')
  if ($mode -eq 'diagnostics') { $build_args += @('--features','diagnostics') }
  $log = Join-Path $env:RUNNER_TEMP "root-offset-$mode.jsonl"
  & cargo +stable @build_args 1> $log
  if ($LASTEXITCODE -ne 0) { throw "build failed $mode" }
  $exes = @()
  Get-Content $log | ForEach-Object {
   try { $entry = $_ | ConvertFrom-Json } catch { $entry = $null }
   if ($entry -and $entry.reason -eq 'compiler-artifact' -and $entry.profile.test -and $entry.executable -and $entry.target.name -eq 'victory_gpu') { $exes += $entry.executable }
  }
  if ($exes.Count -ne 1 -or -not (Test-Path $exes[0])) { throw "binary mismatch $mode" }
  $exe = Join-Path $out "victory-gpu-$mode.exe"
  Copy-Item $exes[0] $exe
  & $exe 'descriptor::host::dr17_root_offset_heap_identity' --exact --nocapture --test-threads=1 2>&1 | Tee-Object -FilePath (Join-Path $out "heap-$mode.log")
  $text = Get-Content (Join-Path $out "heap-$mode.log") -Raw
  if ($LASTEXITCODE -ne 0 -or $text -notmatch 'test result: ok\. 1 passed; 0 failed;' -or [regex]::Matches($text,'DR17_HEAP_IDENTITY exact').Count -ne 1) { throw "heap identity failed $mode" }
  & $exe 'draw::dr17_root_offset_actual_binding' --exact --ignored --nocapture --test-threads=1 2>&1 | Tee-Object -FilePath (Join-Path $out "warp-$mode.log")
  $text = Get-Content (Join-Path $out "warp-$mode.log") -Raw
  if ($LASTEXITCODE -ne 0 -or $text -notmatch 'test result: ok\. 1 passed; 0 failed;' -or [regex]::Matches($text,'DR17_ROOT_EXECUTED exact').Count -ne 20 -or [regex]::Matches($text,'DR17_ROOT_FALLBACK exact').Count -ne 20 -or [regex]::Matches($text,'DR17_ROOT_BLOCK placed=').Count -ne 72 -or [regex]::Matches($text,'DR17_ROOT_EXACT cases=20 fallback=20').Count -ne 1) { throw "incomplete WARP matrix $mode" }
  (Get-FileHash $exe -Algorithm SHA256).Hash.ToLowerInvariant() | Set-Content -Encoding ascii (Join-Path $out "binary-$mode-sha256.txt")
 }
} finally { Pop-Location }
@("source=$base","family=root-offset-current-v1") | Set-Content -Encoding ascii (Join-Path $out 'source.txt')
