$ErrorActionPreference = 'Stop'
$PSNativeCommandUseErrorActionPreference = $true
$env:CARGO_INCREMENTAL = '0'
$root = Join-Path $env:RUNNER_TEMP 'dev2-xor-source'
$payload = $env:CI_ARTIFACT_DIR
New-Item -ItemType Directory -Force $root,$payload | Out-Null
git init -q $root
git -C $root config core.autocrlf false
git -C $root fetch --no-tags --depth=1 https://github.com/tommiehansen/VIctory-xmem.git d756e4e6af7bc8fde7fca390b72c0d771cef3cb5
git -C $root checkout --detach FETCH_HEAD
if ((git -C $root rev-parse HEAD).Trim() -ne 'd756e4e6af7bc8fde7fca390b72c0d771cef3cb5') { throw 'source mismatch' }
if ((git -C $root hash-object crates/victory-shader/src/emit/wave64_tests.rs).Trim() -ne '23adfab5486f8f1887956df9403c8ec4cf6e0f25') { throw 'fixture mismatch' }
if ((git -C $root hash-object crates/victory-shader/src/emit/bitcode/opt.rs).Trim() -ne '478b8368bffc9e1f19255b4a979a0ea526250b98') { throw 'optimizer mismatch' }
if ((git -C $root hash-object crates/victory-shader/src/emit/lower.rs).Trim() -ne '4d2bf4db12c8ccb67e0525c58fb5f0029e71c747') { throw 'lowering mismatch' }
Push-Location $root
try {
    $rows = @(cargo +stable test --locked --release -p victory-shader --lib --no-run --message-format=json)
    $targets = @($rows | ForEach-Object { $_ | ConvertFrom-Json } | Where-Object { $_.reason -eq 'compiler-artifact' -and $_.profile.test -and $_.executable -and $_.target.name -eq 'victory_shader' } | ForEach-Object { $_.executable })
    if ($targets.Count -ne 1) { throw "expected exactly one test binary: $($targets.Count)" }
    $exe = Join-Path $payload 'xor-native.exe'
    Copy-Item $targets[0] $exe
    $list = @(& $exe --list)
    $name = 'emit::wave64_tests::dev2_bounded_xor_native_exact'
    if (-not ($list -contains "$($name): test")) { throw 'native exact test missing' }
    $list | Set-Content -Encoding utf8 (Join-Path $payload 'tests.txt')
    $env:VICTORY_WARP = '1'
    $env:VICTORY_D3D12_WARP = '1'
    & $exe u32_range --test-threads=1
    & $exe decoded_xor_bound_mask_activation --test-threads=1
    $log = @(& $exe --exact $name --nocapture --test-threads=1)
    $log | Tee-Object -FilePath (Join-Path $payload 'xor.warp.log')
    if (-not ($log -match 'test result: ok\. 1 passed; 0 failed')) { throw 'exact result missing' }
    if (-not ($log -match 'XOR_NATIVE_ACTIVATION bounded=true') -or -not ($log -match 'XOR_NATIVE_ACTIVATION bounded=false')) { throw 'activation markers missing' }
    if (-not ($log -match 'XOR_NATIVE_VALIDATION_ONLY variants=2 dispatches=0|XOR_NATIVE_EXACT variants=2 dispatches=20 words=2560')) { throw 'validation marker missing' }
    $hash = (Get-FileHash $exe -Algorithm SHA256).Hash.ToLowerInvariant()
} finally { Pop-Location }
@('reference=65e719adc5d11434bcd6c565d7292d7e9a2c87b3','source=d756e4e6af7bc8fde7fca390b72c0d771cef3cb5','fixture_blob=23adfab5486f8f1887956df9403c8ec4cf6e0f25',"exe_sha256=$hash") | Set-Content -Encoding utf8 (Join-Path $payload 'source.txt')
