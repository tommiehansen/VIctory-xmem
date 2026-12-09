$ErrorActionPreference = 'Stop'
$PSNativeCommandUseErrorActionPreference = $true
$env:CARGO_INCREMENTAL = '0'
$root = Join-Path $env:RUNNER_TEMP 'hwrt-dxr-source'
$payload = $env:CI_ARTIFACT_DIR
New-Item -ItemType Directory -Force $root,$payload | Out-Null
git init -q $root
git -C $root config core.autocrlf false
rustup toolchain install stable --profile minimal
git -C $root fetch --no-tags --depth=1 https://github.com/tommiehansen/VIctory-xmem.git 81a71084ac2abb319fa7dd39e0ca8e5be25f7ec7
git -C $root checkout --detach FETCH_HEAD
if ((git -C $root rev-parse HEAD).Trim() -ne '81a71084ac2abb319fa7dd39e0ca8e5be25f7ec7') { throw 'source mismatch' }
if ((git -C $root hash-object crates/victory-gpu/src/hwrt.rs).Trim() -ne '8146dc7b4fba908c7721f833a7188914c86992eb') { throw 'production source mismatch' }
if ((git -C $root hash-object crates/victory-gpu/src/hwrt/packed_index_bench.rs).Trim() -ne 'fefed62edcefd10e77fe1d80de74a39bac88ad42') { throw 'fixture mismatch' }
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
@("reference=2f9ebc5de77c9499e0b852e67ba61fd866a7bd89","source=81a71084ac2abb319fa7dd39e0ca8e5be25f7ec7","production=8de9a468f96b6930a2ccdd1ef017854814295967","fixture=fefed62edcefd10e77fe1d80de74a39bac88ad42","packed_sha256=$hash") | Set-Content -Encoding utf8 (Join-Path $payload 'source.txt')
