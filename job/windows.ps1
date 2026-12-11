$ErrorActionPreference = 'Stop'
$PSNativeCommandUseErrorActionPreference = $true
$env:CARGO_INCREMENTAL = '0'
$job = (Resolve-Path job).Path
$payload = $env:CI_ARTIFACT_DIR
New-Item -ItemType Directory -Force $payload | Out-Null
rustup toolchain install 1.98.1 --profile minimal
$arms = @(
    @{ name='stencil-baseline'; sha='8ee35728a6fb9b13e3bd3e45c0861f0ee15a3451'; blob='0574633b037da461a3467ca542f13a36755738d0' },
    @{ name='stencil-candidate'; sha='7f443205603df4436405d8b06b9d09fa9e042743'; blob='ce047e52b2e99e9e7e7819aaa4ea40d0c6cea115' }
)
foreach ($arm in $arms) {
    $root = Join-Path $env:RUNNER_TEMP ("stencil-" + $arm.name)
    New-Item -ItemType Directory -Force $root | Out-Null
    git init -q $root
    git -C $root config core.autocrlf false
    git -C $root fetch --no-tags --depth=1 https://github.com/tommiehansen/VIctory-xmem.git $arm.sha
    git -C $root checkout --detach FETCH_HEAD
    if ((git -C $root rev-parse HEAD).Trim() -ne $arm.sha) { throw 'source mismatch' }
    if ((git -C $root rev-parse HEAD:crates/victory-gpu/src/resource.rs).Trim() -ne $arm.blob) { throw 'resource source mismatch' }
    Push-Location $root
    try {
        python (Join-Path $job 'patch.py') $job stencil
        $expected = @('crates/victory-gpu/src/host.rs','crates/victory-gpu/src/resource.rs')
        if ((Compare-Object @($expected | Sort-Object) @(git diff --name-only | Sort-Object))) { throw 'unexpected source change' }
        $rows = @(cargo +1.98.1 test --locked --release -p victory-gpu --lib --no-run --message-format=json-render-diagnostics)
        $targets = @($rows | ForEach-Object { $_ | ConvertFrom-Json } | Where-Object { $_.reason -eq 'compiler-artifact' -and $_.profile.test -and $_.executable } | ForEach-Object { $_.executable })
        if ($targets.Count -ne 1) { throw "expected exactly one test binary: $($targets.Count)" }
        $exe = Join-Path $payload ($arm.name + '.exe')
        Copy-Item $targets[0] $exe
        $list = @(& $exe --list)
        foreach ($test in @('resource::tests::dev3_stencil_roundtrip')) {
            if (-not ($list -contains ($test + ': test'))) { throw "fixture missing: $test" }
        }
        $list | Set-Content -Encoding utf8 (Join-Path $payload ($arm.name + '-tests.txt'))
        $env:VICTORY_D3D12_WARP = '1'
        $log = @(& $exe 'resource::tests::dev3_stencil_roundtrip' --exact --nocapture --test-threads=1)
        if (-not ($log | Select-String 'test result: ok. 1 passed; 0 failed;')) { throw 'Windows control did not pass' }
        if (@($log | Select-String 'DEV3_STENCIL_EXACT').Count -ne 4) { throw 'incomplete stencil readback' }
        $log | Set-Content -Encoding utf8 (Join-Path $payload ($arm.name + '-windows.log'))
        Remove-Item Env:VICTORY_D3D12_WARP
        @("source=$($arm.sha)","blob=$($arm.blob)","sha256=$((Get-FileHash $exe -Algorithm SHA256).Hash.ToLowerInvariant())") | Set-Content -Encoding utf8 (Join-Path $payload ($arm.name + '-source.txt'))
    } finally { Pop-Location }
}
$dxc = Get-ChildItem 'C:\Program Files (x86)\Windows Kits\10\bin' -Directory | Sort-Object Name -Descending | ForEach-Object { Join-Path $_.FullName 'x64\dxc.exe' } | Where-Object { Test-Path $_ } | Select-Object -First 1
if (-not $dxc) { throw 'SDK DXC missing' }
$sdk = Split-Path $dxc
foreach ($name in @('dxc.exe','dxcompiler.dll','dxil.dll')) { Copy-Item (Join-Path $sdk $name) (Join-Path $payload $name) }
