$ErrorActionPreference = 'Stop'
$PSNativeCommandUseErrorActionPreference = $true
$env:CARGO_INCREMENTAL = '0'
$payload = $env:CI_ARTIFACT_DIR
New-Item -ItemType Directory -Force $payload | Out-Null
$specs = @(
    @{ name='baseline'; source='34eab43e7e3d1da599a9542e719b20b663ccf287'; path='crates/victory-gpu/src/host.rs'; blob='03298e1123b2d16acdaea04ccbc104df79fa8ac2'; fn='dr15_precision_replay_exact'; end='let host=host()'; test='host::dr15_precision_replay_exact' },
    @{ name='semantic'; source='d2ac48f225d6eb3572d2ebac02d678fa51ef9322'; path='crates/victory-gpu/src/host.rs'; blob='19da562daffc7b2d79b395988bf6e42d383e6fa0'; fn='dr15_precision_replay_exact'; end='let host=host()'; test='host::dr15_precision_replay_exact' }
)
foreach ($spec in $specs) {
    $root = Join-Path $env:RUNNER_TEMP "dr15-$($spec.name)"
    New-Item -ItemType Directory -Force $root | Out-Null
    git init -q $root
    git -C $root config core.autocrlf false
    git -C $root fetch --no-tags --depth=1 https://github.com/tommiehansen/VIctory-xmem.git $spec.source
    git -C $root checkout --detach FETCH_HEAD
    if ((git -C $root rev-parse HEAD).Trim() -ne $spec.source) { throw 'source mismatch' }
    if ((git -C $root hash-object $spec.path).Trim() -ne $spec.blob) { throw 'fixture mismatch' }
    $send = if ($spec.name -eq 'semantic') {'8a42a800659e245029bc65ff05f56ccf9cae5884'} else {'3a4f6c49bde93615095c0a96726cf0cf35ec5741'}
    if ((git -C $root hash-object crates/victory-gpu/src/host/send.rs).Trim() -ne $send) { throw 'staging source mismatch' }
    if ((git -C $root hash-object crates/victory-gpu/src/shadow.rs).Trim() -ne '035505b7ec7109538b230521a461c49cd2be9e42') { throw 'shadow mismatch' }
    if (@(git -C $root diff --name-only).Count -ne 0) { throw 'unexpected source edit' }
    # The shared fixture accepts an explicitly selected WARP or physical device.
    # No adapter patch or second executable build is needed.
    Push-Location $root
    try {
        $PSNativeCommandUseErrorActionPreference = $false
        $rows = @(cargo test --locked --profile diag -p victory-gpu --features diagnostics --lib --no-run --message-format=json)
        $code = $LASTEXITCODE
        $PSNativeCommandUseErrorActionPreference = $true
        foreach ($row in $rows) {
            try { $parsed = $row | ConvertFrom-Json } catch { Write-Host $row; continue }
            if ($parsed.reason -eq 'compiler-message') { Write-Host $parsed.message.rendered }
        }
        if ($code -ne 0) { throw "build failed: $code" }
        $targets = @($rows | ForEach-Object { $_ | ConvertFrom-Json } | Where-Object { $_.reason -eq 'compiler-artifact' -and $_.profile.test -and $_.executable } | ForEach-Object { $_.executable })
        if ($targets.Count -ne 1) { throw 'test executable count' }
        $exe = Join-Path $payload "$($spec.name).exe"
        Copy-Item $targets[0] $exe
        $listed = @(& $exe --list)
        if (-not ($listed -contains "$($spec.test): test")) { throw 'test missing' }
        if (-not ($listed -contains 'host::dr15_precision_large_screen_exact: test')) { throw 'large screen fixture missing' }
        if ($spec.name -eq 'semantic') {
            if (-not ($listed -contains 'host::send::dr15_encoded_layout_exact: test')) { throw 'layout missing' }
            if (-not ($listed -contains 'host::send::dr15_encoded_snapshot_exact: test')) { throw 'snapshot missing' }
        }
        $hash = (Get-FileHash $exe -Algorithm SHA256).Hash.ToLowerInvariant()
        @("source=$($spec.source)","fixture=$($spec.blob)","sha256=$hash") | Set-Content -Encoding utf8 (Join-Path $payload "$($spec.name)-source.txt")
        if ($spec.name -eq 'semantic') {
            if ((git hash-object validation/dr15-replay-assess.py).Trim() -ne 'eb38af9e453fefd7ad858c21ff74edd5d39f15ec') { throw 'assessor mismatch' }
            Copy-Item validation/dr15-replay-assess.py (Join-Path $payload 'dr15-replay-assess.py')
        }
    } finally { Pop-Location }
}
    # Use the pinned public, redistributable upstream DXC release.
    $zip = Join-Path $env:RUNNER_TEMP 'sgm-dxc.zip'
    Invoke-WebRequest 'https://github.com/microsoft/DirectXShaderCompiler/releases/download/v1.10.2611/dxc_2026_11_26.zip' -OutFile $zip
    if ((Get-FileHash $zip -Algorithm SHA256).Hash.ToLowerInvariant() -ne 'c3a3a2ae487b80907671eb2b141749a875fe316f50de228d1bf20eb96374f113') { throw 'DXC checksum mismatch' }
    $unpack = Join-Path $env:RUNNER_TEMP 'sgm-dxc'
    Expand-Archive $zip $unpack
    $dxc = Get-ChildItem $unpack -Recurse -Filter dxc.exe | Where-Object { $_.Directory.Name -eq 'x64' } | Select-Object -First 1
    if (-not $dxc) { throw 'public DXC x64 missing' }
    $sdk = $dxc.Directory.FullName
    foreach ($name in @('dxc.exe','dxcompiler.dll','dxil.dll')) { Copy-Item (Join-Path $sdk $name) (Join-Path $payload $name) }
    $licenses = @(Get-ChildItem $unpack -Recurse -File | Where-Object { $_.Name -match '^(LICENSE|LICENCE|ThirdPartyNotices|NOTICE)' })
    if ($licenses.Count -eq 0) { throw 'public DXC license missing' }
    for ($i=0; $i -lt $licenses.Count; $i++) { Copy-Item $licenses[$i].FullName (Join-Path $payload "dxc-license-$i.txt") }

