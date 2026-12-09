$ErrorActionPreference = 'Stop'
$PSNativeCommandUseErrorActionPreference = $true
$env:CARGO_INCREMENTAL = '0'
$payload = $env:CI_ARTIFACT_DIR
New-Item -ItemType Directory -Force $payload | Out-Null
$specs = @(
    @{ name='baseline'; source='5dc1d7dc2b649f7b6bfaf490f551afb4c4bd14dd'; path='crates/victory-gpu/src/host.rs'; blob='b859a8a499169e26d7965635dce1a40dc5c09570'; fn='dr15_precision_replay_exact'; end='let host=host()'; test='host::dr15_precision_replay_exact' },
    @{ name='semantic'; source='073a47a0b791cd6268601b480c9d7cfebf4fe60e'; path='crates/victory-gpu/src/host.rs'; blob='84dad01f314f82a22da09028665d6380d9b65347'; fn='dr15_precision_replay_exact'; end='let host=host()'; test='host::dr15_precision_replay_exact' }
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
    $send = if ($spec.name -eq 'semantic') {'5b4ee887d0e55b960cbf608f5da9a312066ec892'} else {'3ab73d637a0a35bbe493851241d1476c959dc819'}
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
        if (-not ($listed -contains 'host::dr15_precision_phase_exact: test')) { throw 'phase fixture missing' }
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

