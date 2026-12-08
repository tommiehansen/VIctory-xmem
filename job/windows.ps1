$ErrorActionPreference = 'Stop'
$PSNativeCommandUseErrorActionPreference = $true
$env:CARGO_INCREMENTAL = '0'
$payload = $env:CI_ARTIFACT_DIR
New-Item -ItemType Directory -Force $payload | Out-Null
$specs = @(
    @{ name='baseline'; source='87b44a58beefbb273277cf87ab2192a7126f0d55'; path='crates/victory-gpu/src/host.rs'; blob='40da9d08a7762f6c599d8185c340bca546ecfa93'; fn='dr15_independent_upstream_exact'; end='let host=host()'; test='host::dr15_independent_upstream_exact' },
    @{ name='semantic'; source='b50935d52966b126334dd6f355c9d7ba853d563c'; path='crates/victory-gpu/src/host.rs'; blob='a5b4edb96125c3cf6f4f45b0ccb397a53ec92661'; fn='dr15_title_native_replay_exact'; end='let host=host()'; test='host::dr15_title_native_replay_exact' }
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
    $full = Join-Path $root $spec.path
    $src = [IO.File]::ReadAllText($full)
    $start = $src.IndexOf("fn $($spec.fn)(")
    if ($start -lt 0) { throw 'test boundary missing' }
    $end = $src.IndexOf($spec.end,$start)
    if ($end -le $start) { throw 'host boundary missing' }
    $old = 'assert_eq!(std::env::var("VICTORY_D3D12_WARP").as_deref(),Ok("1"));'
    $new = 'assert_eq!(std::env::var("VICTORY_D3D12_WARP").as_deref(),Ok("0")); assert_eq!(std::env::var("VICTORY_D3D12_ADAPTER").as_deref(),Ok("RX 9060 XT"));'
    $section = $src.Substring($start,$end-$start)
    if ([regex]::Matches($section,[regex]::Escape($old)).Count -ne 1) { throw 'adapter assertion mismatch' }
    $src = $src.Substring(0,$start)+$section.Replace($old,$new)+$src.Substring($end)
    [IO.File]::WriteAllText($full,$src,[Text.UTF8Encoding]::new($false))
    $changed = @(git -C $root diff --name-only)
    if ($changed.Count -ne 1 -or $changed[0] -ne $spec.path) { throw 'unexpected source change' }
    git -C $root diff -- $spec.path | Set-Content -Encoding utf8 (Join-Path $payload "$($spec.name)-adapter-only.patch")
    if ($spec.name -eq 'semantic') {
        if ((git -C $root hash-object crates/victory-gpu/src/host/send/native_event.rs).Trim() -ne '58467d11b288b3ecd529baebc6e6ff12b91cebc4') { throw 'native staging mismatch' }
        if ((git -C $root hash-object crates/victory-gpu/src/semantic_title.rs).Trim() -ne '055dbd0df00958eb679ca1611900ff531e3c44de') { throw 'title proof mismatch' }
        if ((git -C $root hash-object crates/victory-gpu/src/shadow.rs).Trim() -ne 'cee8f9abbb9ee9372980b72f8e6571f7df8b77aa') { throw 'shadow mismatch' }
    }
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
        if ($spec.name -eq 'semantic') {
            if (-not ($listed -contains 'host::dr15_title_native_fallback_and_flight_exact: test')) { throw 'actual fallback and async control missing' }
            if (-not ($listed -contains 'host::send::native_event::dr15_native_cardplan_exact: test')) { throw 'historical cut and ordered control missing' }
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

