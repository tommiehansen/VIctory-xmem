$ErrorActionPreference = 'Stop'
$PSNativeCommandUseErrorActionPreference = $true
$env:CARGO_INCREMENTAL = '0'
$root = Join-Path $env:RUNNER_TEMP 'hwrt-cache-source'
$payload = $env:CI_ARTIFACT_DIR
New-Item -ItemType Directory -Force $root,$payload | Out-Null
git init -q $root
git -C $root config core.autocrlf false
git -C $root fetch --no-tags --depth=1 https://github.com/tommiehansen/VIctory-xmem.git fd5a06a5b466d76e8cba577a68242ea03efee292
git -C $root checkout --detach FETCH_HEAD
if ((git -C $root rev-parse HEAD).Trim() -ne 'fd5a06a5b466d76e8cba577a68242ea03efee292') { throw 'source mismatch' }
if ((git -C $root hash-object crates/victory-gpu/src/hwrt.rs).Trim() -ne 'a47d91692fa7acfd8af8eab7c929dc371b90ce8b') { throw 'source blob mismatch' }
if ((git -C $root hash-object crates/victory-gpu/src/hwrt/decoded_cache.rs).Trim() -ne '4010f3278872b906ab8e3920c716d0eeff8c4cc7') { throw 'cache blob mismatch' }
if ((git -C $root hash-object crates/victory-gpu/src/hwrt/decoded_cache_bench.rs).Trim() -ne 'ec651aa9bd2b5593abccf39d744abb4692fef915') { throw 'fixture mismatch' }
rustup toolchain install stable --profile minimal
Push-Location $root
try {
    $rows = @(cargo +stable test --locked --release -p victory-gpu --features diagnostics --lib --no-run --message-format=json-render-diagnostics)
    $targets = @($rows | ForEach-Object { $_ | ConvertFrom-Json } | Where-Object { $_.reason -eq 'compiler-artifact' -and $_.profile.test -and $_.executable } | ForEach-Object { $_.executable })
    if ($targets.Count -ne 1) { throw "expected exactly one test binary: $($targets.Count)" }
    $exe = Join-Path $payload 'gpu-tests.exe'
    Copy-Item $targets[0] $exe
    $list = @(& $exe --list)
    if (-not ($list -contains 'hwrt::decoded_cache_bench::evicted_uploads_remain_gpu_readable: test')) { throw 'fixture missing' }
    $list | Set-Content -Encoding utf8 (Join-Path $payload 'tests.txt')
    & $exe hwrt::decoded_cache::tests:: --test-threads=1
    $env:VICTORY_D3D12_WARP = '1'
    & $exe hwrt::decoded_cache_bench::evicted_uploads_remain_gpu_readable --ignored --nocapture --test-threads=1
    & $exe hwrt:: --test-threads=1
    cargo +stable test --locked --release -p victory-hle --lib xboxbvh -- --test-threads=1
    $hash = (Get-FileHash $exe -Algorithm SHA256).Hash.ToLowerInvariant()
    @("source=fd5a06a5b466d76e8cba577a68242ea03efee292","production=084ff29f986fbc36993db14c333df2532e5be341","fixture=ec651aa9bd2b5593abccf39d744abb4692fef915","sha256=$hash") | Set-Content -Encoding utf8 (Join-Path $payload 'source.txt')
} finally { Pop-Location }
