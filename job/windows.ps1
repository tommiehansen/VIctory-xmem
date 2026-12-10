$ErrorActionPreference = 'Stop'
$PSNativeCommandUseErrorActionPreference = $true
$env:CARGO_INCREMENTAL = '0'
$root = Join-Path $env:RUNNER_TEMP 'dev2-xor-source'
$payload = $env:CI_ARTIFACT_DIR
New-Item -ItemType Directory -Force $root,$payload | Out-Null
git init -q $root
git -C $root config core.autocrlf false
git -C $root fetch --no-tags --depth=1 https://github.com/tommiehansen/VIctory-xmem.git 6dea8c0acde4552931bf8b59f248e2ec08fe9a8b
git -C $root checkout --detach FETCH_HEAD
if ((git -C $root rev-parse HEAD).Trim() -ne '6dea8c0acde4552931bf8b59f248e2ec08fe9a8b') { throw 'source mismatch' }
if ((git -C $root hash-object crates/victory-shader/src/emit/wave64_tests.rs).Trim() -ne '54315646f3ccf82c50b7ad799a86e71ab5656086') { throw 'fixture mismatch' }
if ((git -C $root hash-object crates/victory-shader/src/emit/bitcode/opt.rs).Trim() -ne '478b8368bffc9e1f19255b4a979a0ea526250b98') { throw 'optimizer mismatch' }
if ((git -C $root hash-object crates/victory-shader/src/emit/lower.rs).Trim() -ne '4d2bf4db12c8ccb67e0525c58fb5f0029e71c747') { throw 'lowering mismatch' }
if ((git -C $root hash-object crates/victory-shader/src/emit/host.rs).Trim() -ne 'f21b44e3d9797691a938897cb2e6bc9ec70fae28') { throw 'host mismatch' }
Push-Location $root
try {
    $rows = @(cargo +stable test --locked --release -p victory-shader --lib --no-run --message-format=json)
    $targets = @($rows | ForEach-Object { $_ | ConvertFrom-Json } | Where-Object { $_.reason -eq 'compiler-artifact' -and $_.profile.test -and $_.executable -and $_.target.name -eq 'victory_shader' } | ForEach-Object { $_.executable })
    if ($targets.Count -ne 1) { throw "expected exactly one test binary: $($targets.Count)" }
    $exe = Join-Path $payload 'xor-timestamp.exe'
    Copy-Item $targets[0] $exe
    $list = @(& $exe --list)
    $name = 'emit::wave64_tests::dev2_bounded_xor_timestamp_screen'
    if (-not ($list -contains "$($name): test")) { throw 'native exact test missing' }
    $list | Set-Content -Encoding utf8 (Join-Path $payload 'tests.txt')
    $env:VICTORY_WARP = '1'
    $env:VICTORY_D3D12_WARP = '1'
    & $exe u32_range --test-threads=1
    & $exe decoded_xor_bound_mask_activation --test-threads=1
    $log = @(& $exe --exact $name --nocapture --test-threads=1)
    $log | Tee-Object -FilePath (Join-Path $payload 'xor.warp.log')
    if (-not ($log -match 'test result: ok\. 1 passed; 0 failed')) { throw 'exact result missing' }
    if (-not ($log -match 'XOR_SCREEN_FOLDS bounded=true') -or -not ($log -match 'XOR_SCREEN_FOLDS bounded=false')) { throw 'activation markers missing' }
    if (-not ($log -match 'XOR_SCREEN_VALIDATION_ONLY variants=2 dispatches=0|XOR_SCREEN_EXACT arms=128 words=2359296')) { throw 'validation marker missing' }
    $hash = (Get-FileHash $exe -Algorithm SHA256).Hash.ToLowerInvariant()
} finally { Pop-Location }
@('reference=a609056df5a82958a713099520e76a1b03898363','source=6dea8c0acde4552931bf8b59f248e2ec08fe9a8b','fixture_blob=54315646f3ccf82c50b7ad799a86e71ab5656086',"exe_sha256=$hash") | Set-Content -Encoding utf8 (Join-Path $payload 'source.txt')
