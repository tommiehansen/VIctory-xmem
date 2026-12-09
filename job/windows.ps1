$ErrorActionPreference = 'Stop'
$PSNativeCommandUseErrorActionPreference = $true
$env:CARGO_INCREMENTAL = '0'
$root = Join-Path $env:RUNNER_TEMP 'hwrt-dxr-source'
$payload = $env:CI_ARTIFACT_DIR
New-Item -ItemType Directory -Force $root,$payload | Out-Null
git init -q $root
git -C $root config core.autocrlf false
rustup toolchain install stable --profile minimal
git -C $root fetch --no-tags --depth=1 https://github.com/tommiehansen/VIctory-xmem.git 9a87002112470ea434f417f37780541673fc6ff2
git -C $root checkout --detach FETCH_HEAD
if ((git -C $root rev-parse HEAD).Trim() -ne '9a87002112470ea434f417f37780541673fc6ff2') { throw 'source mismatch' }
if ((git -C $root hash-object crates/victory-gpu/src/hwrt.rs).Trim() -ne '5a5d9e76b719bc25d88832bdcc3274fde54d2b3a') { throw 'production source mismatch' }
if ((git -C $root hash-object crates/victory-gpu/src/hwrt/packed_index_bench.rs).Trim() -ne '773fadffbd1fb425212c34108a949e7b3b383da0') { throw 'fixture mismatch' }
if ((git -C $root hash-object crates/victory-gpu/src/host.rs).Trim() -ne '2cd36c99685fdd3f4541d76dd20ae40742561db3') { throw 'host fixture mismatch' }
Push-Location $root
try {
    $rows = @(cargo +stable test --locked --release -p victory-gpu --features diagnostics --lib --no-run --message-format=json)
    $targets = @($rows | ForEach-Object { $_ | ConvertFrom-Json } | Where-Object { $_.reason -eq 'compiler-artifact' -and $_.profile.test -and $_.executable } | ForEach-Object { $_.executable })
    if ($targets.Count -ne 1) { throw "expected exactly one test binary: $($targets.Count)" }
    $exe = Join-Path $payload 'packed.exe'
    Copy-Item $targets[0] $exe
    $list = @(& $exe --list)
    if (-not ($list -contains 'hwrt::packed_index_bench::packed_index_physical_screen: test')) { throw 'oracle missing' }
    $list | Set-Content -Encoding utf8 (Join-Path $payload 'packed-tests.txt')
    $env:VICTORY_D3D12_WARP = '1'
    $env:VICTORY_HW_RT_PACKED_INDEX = '0'
    & $exe hwrt:: --test-threads=1
    $hash = (Get-FileHash $exe -Algorithm SHA256).Hash.ToLowerInvariant()
} finally { Pop-Location }
@("reference=2f9ebc5de77c9499e0b852e67ba61fd866a7bd89","source=9a87002112470ea434f417f37780541673fc6ff2","production=404180199df029c0e3dd097471da03c22191658b","fixture=773fadffbd1fb425212c34108a949e7b3b383da0","packed_sha256=$hash") | Set-Content -Encoding utf8 (Join-Path $payload 'source.txt')
