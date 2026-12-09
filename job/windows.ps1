$ErrorActionPreference = 'Stop'
$PSNativeCommandUseErrorActionPreference = $true
$env:CARGO_INCREMENTAL = '0'
$root = Join-Path $env:RUNNER_TEMP 'hwrt-dxr-source'
$payload = $env:CI_ARTIFACT_DIR
New-Item -ItemType Directory -Force $root,$payload | Out-Null
git init -q $root
git -C $root config core.autocrlf false
rustup toolchain install stable --profile minimal
git -C $root fetch --no-tags --depth=1 https://github.com/tommiehansen/VIctory-xmem.git de6f50ff381b5bfc55046c0e08e7864ea29cea33
git -C $root checkout --detach FETCH_HEAD
if ((git -C $root rev-parse HEAD).Trim() -ne 'de6f50ff381b5bfc55046c0e08e7864ea29cea33') { throw 'source mismatch' }
if ((git -C $root hash-object crates/victory-gpu/src/hwrt.rs).Trim() -ne 'e4a10607fb8d4f7fec8ef82b07908649b83d1c69') { throw 'production source mismatch' }
Push-Location $root
try {
    $rows = @(cargo +stable test --locked --release -p victory-gpu --features diagnostics --lib --no-run --message-format=json)
    $targets = @($rows | ForEach-Object { $_ | ConvertFrom-Json } | Where-Object { $_.reason -eq 'compiler-artifact' -and $_.profile.test -and $_.executable } | ForEach-Object { $_.executable })
    if ($targets.Count -ne 1) { throw "expected exactly one test binary: $($targets.Count)" }
    $exe = Join-Path $payload 'hwrt-title-size.exe'
    Copy-Item $targets[0] $exe
    $list = @(& $exe --list)
    if (-not ($list | Where-Object { $_ -match '^hwrt::.*a_builds_size_is_keyed_by_its_shape_not_its_addresses: test$' })) { throw 'exact key oracle missing' }
    $list | Set-Content -Encoding utf8 (Join-Path $payload 'tests.txt')
    $env:VICTORY_D3D12_WARP = '1'
    & $exe hwrt:: --test-threads=1
    $hash = (Get-FileHash $exe -Algorithm SHA256).Hash.ToLowerInvariant()
} finally { Pop-Location }
@("reference=64d0bc0f8c03a323324a4f3c797db76876644156","source=de6f50ff381b5bfc55046c0e08e7864ea29cea33","production_blob=e4a10607fb8d4f7fec8ef82b07908649b83d1c69","exe_sha256=$hash") | Set-Content -Encoding utf8 (Join-Path $payload 'source.txt')
