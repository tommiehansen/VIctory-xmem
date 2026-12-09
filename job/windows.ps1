$ErrorActionPreference = 'Stop'
$PSNativeCommandUseErrorActionPreference = $true
$env:CARGO_INCREMENTAL = '0'
$job = (Resolve-Path job).Path
$payload = $env:CI_ARTIFACT_DIR
New-Item -ItemType Directory -Force $payload | Out-Null
rustup toolchain install 1.98.1 --profile minimal
$arms = @(
    @{ name='remap-baseline'; sha='f31bd1a5dbca386a3a3bb755f040b56abc4d49ac'; kind='remap'; crate='victory-hle'; test='modules::xmem::tests::batch9_native_remap_exact' },
    @{ name='remap-candidate'; sha='db5321dd4ffdb12a17e9bdc41eae800a9832173f'; kind='remap'; crate='victory-hle'; test='modules::xmem::tests::batch9_native_remap_exact' },
    @{ name='guard-candidate'; sha='2700917efb9a32dd7a313b57f0a5b04ab747a923'; kind='guard'; crate='victory-gpu'; test='watch::tests::batch9_guard_gpu_exact' }
)
foreach ($arm in $arms) {
    $root = Join-Path $env:RUNNER_TEMP ("batch9-" + $arm.name)
    New-Item -ItemType Directory -Force $root | Out-Null
    git init -q $root
    git -C $root config core.autocrlf false
    git -C $root fetch --no-tags --depth=1 https://github.com/lobomfz/VIctory-xmem.git $arm.sha
    git -C $root checkout --detach FETCH_HEAD
    if ((git -C $root rev-parse HEAD).Trim() -ne $arm.sha) { throw 'source mismatch' }
    Push-Location $root
    try {
        python (Join-Path $job 'patch.py') $job $arm.kind
        $expected = if ($arm.kind -eq 'guard') { @('crates/victory-gpu/src/watch.rs') } else { @('crates/victory-gpu/src/um.rs','crates/victory-hle/src/modules/xmem.rs') }
        $changed = @(git diff --name-only)
        if ((Compare-Object @($expected | Sort-Object) @($changed | Sort-Object))) { throw "unexpected source change: $changed" }
        $rows = @(cargo +1.98.1 test --locked --release -p $arm.crate --lib --no-run --message-format=json-render-diagnostics)
        $targets = @($rows | ForEach-Object { $_ | ConvertFrom-Json } | Where-Object { $_.reason -eq 'compiler-artifact' -and $_.profile.test -and $_.executable } | ForEach-Object { $_.executable })
        if ($targets.Count -ne 1) { throw "expected exactly one test binary: $($targets.Count)" }
        $exe = Join-Path $payload ($arm.name + '.exe')
        Copy-Item $targets[0] $exe
        $list = @(& $exe --list)
        if (-not ($list -contains ($arm.test + ': test'))) { throw "fixture missing: $($arm.test)" }
        $list | Set-Content -Encoding utf8 (Join-Path $payload ($arm.name + '-tests.txt'))
        if ($arm.kind -eq 'guard') {
            $env:VICTORY_D3D12_WARP = '1'
            $log = @(& $exe $arm.test --exact --nocapture --test-threads=1)
            $log | Set-Content -Encoding utf8 (Join-Path $payload 'guard-warp.log')
            if (@($log | Select-String 'BATCH9_GUARD_GPU_EXACT').Count -ne 30) { throw 'incomplete WARP guard evidence' }
            Remove-Item Env:VICTORY_D3D12_WARP
        }
        @("source=$($arm.sha)","test=$($arm.test)","sha256=$((Get-FileHash $exe -Algorithm SHA256).Hash.ToLowerInvariant())") | Set-Content -Encoding utf8 (Join-Path $payload ($arm.name + '-source.txt'))
    } finally { Pop-Location }
}
$dxc = Get-ChildItem 'C:\Program Files (x86)\Windows Kits\10\bin' -Directory | Sort-Object Name -Descending | ForEach-Object { Join-Path $_.FullName 'x64\dxc.exe' } | Where-Object { Test-Path $_ } | Select-Object -First 1
if (-not $dxc) { throw 'SDK DXC missing' }
$sdk = Split-Path $dxc
foreach ($name in @('dxc.exe','dxcompiler.dll','dxil.dll')) { Copy-Item (Join-Path $sdk $name) (Join-Path $payload $name) }
