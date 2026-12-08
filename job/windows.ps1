$ErrorActionPreference = 'Stop'
$PSNativeCommandUseErrorActionPreference = $true
$env:CARGO_INCREMENTAL = '0'
$root = Join-Path $env:RUNNER_TEMP 'dr15-source'
$payload = $env:CI_ARTIFACT_DIR
New-Item -ItemType Directory -Force $root,$payload | Out-Null
git init -q $root
git -C $root config core.autocrlf false
git -C $root fetch --no-tags --depth=1 https://github.com/tommiehansen/VIctory-xmem.git a780658b4a042c07bb85a69579a02cd1a2a4d0d5
git -C $root checkout --detach FETCH_HEAD
if ((git -C $root rev-parse HEAD).Trim() -ne 'a780658b4a042c07bb85a69579a02cd1a2a4d0d5') { throw 'source mismatch' }
$path = 'crates/victory-gpu/src/host/semantic_feed.rs'
if ((git -C $root hash-object $path).Trim() -ne '6830005dbdfabd42e0247abaf37ddc57925d1bb3') { throw 'fixture mismatch' }
$full = Join-Path $root $path
$src = [IO.File]::ReadAllText($full)
$functions = @('dr15_submission_replay_exact','dr15_async_replay_exact','dr15_graphics_replica_warp_exact','dr15_same_resource_concurrent_remap_warp_exact')
foreach ($fn in $functions) {
$start = $src.IndexOf("fn $fn(")
if ($start -lt 0) { throw "fixture boundary missing: $fn" }
$end = $src.IndexOf('let host=super::host()', $start)
if ($end -le $start) { throw "fixture host missing: $fn" }
$old = 'assert_eq!(std::env::var("VICTORY_D3D12_WARP").as_deref(),Ok("1"));'
$new = 'assert_eq!(std::env::var("VICTORY_D3D12_WARP").as_deref(),Ok("0")); assert_eq!(std::env::var("VICTORY_D3D12_ADAPTER").as_deref(),Ok("RX 9060 XT"));'
$section = $src.Substring($start,$end-$start)
if ([regex]::Matches($section,[regex]::Escape($old)).Count -ne 1) { throw 'adapter assertion mismatch' }
$src = $src.Substring(0,$start) + $section.Replace($old,$new) + $src.Substring($end)
}
[IO.File]::WriteAllText($full,$src,[Text.UTF8Encoding]::new($false))
$changed = @(git -C $root diff --name-only)
if ($changed.Count -ne 1 -or $changed[0] -ne $path) { throw 'unexpected source change' }
git -C $root diff -- $path | Set-Content -Encoding utf8 (Join-Path $payload 'adapter-only.patch')
$adapted = (git -C $root hash-object $path).Trim()
Push-Location $root
try {
    rustup show
    $PSNativeCommandUseErrorActionPreference = $false
    $rows = @(cargo test --locked --profile diag -p victory-gpu --features diagnostics --lib --no-run --message-format=json)
    $cargo_exit = $LASTEXITCODE
    $PSNativeCommandUseErrorActionPreference = $true
    foreach ($row in $rows) {
        try { $parsed = $row | ConvertFrom-Json } catch { Write-Host $row; continue }
        if ($parsed.reason -eq 'compiler-message') { Write-Host $parsed.message.rendered }
    }
    if ($cargo_exit -ne 0) { throw "cargo build failed: $cargo_exit" }
    $targets = @($rows | ForEach-Object { $_ | ConvertFrom-Json } | Where-Object { $_.reason -eq 'compiler-artifact' -and $_.profile.test -and $_.executable } | ForEach-Object { $_.executable })
    if ($targets.Count -ne 1) { throw "expected exactly one test binary: $($targets.Count)" }
    Copy-Item $targets[0] (Join-Path $payload 'gpu-tests.exe')
    $list = @(& (Join-Path $payload 'gpu-tests.exe') --list)
    foreach ($fn in ($functions + @('dr15_heap_dedup_warp_exact','dr15_heap_journal_warp_exact'))) {
        if (-not ($list -contains "host::semantic_feed::${fn}: test")) { throw "missing oracle: $fn" }
    }
    if ((git hash-object validation/dr15-replay-assess.py).Trim() -ne 'eb38af9e453fefd7ad858c21ff74edd5d39f15ec') { throw 'assessor mismatch' }
    Copy-Item validation/dr15-replay-assess.py (Join-Path $payload 'dr15-replay-assess.py')
    if ((git hash-object validation/dr15-journal-assess.py).Trim() -ne 'e51670d213ea43bc743c8ef1fb3adcbaab020cb6') { throw 'journal assessor mismatch' }
    Copy-Item validation/dr15-journal-assess.py (Join-Path $payload 'dr15-journal-assess.py')
    if ((git hash-object crates/victory-gpu/src/semantic_heap.rs).Trim() -ne 'e0631f39c9b8a6acc1eee78fe1a3cde843bda84f') { throw 'heap source mismatch' }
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
    $hash = (Get-FileHash (Join-Path $payload 'gpu-tests.exe') -Algorithm SHA256).Hash.ToLowerInvariant()
    @("source=a780658b4a042c07bb85a69579a02cd1a2a4d0d5","fixture=6830005dbdfabd42e0247abaf37ddc57925d1bb3","adapter_fixture=$adapted","sha256=$hash","dxc=v1.10.2611") | Set-Content -Encoding utf8 (Join-Path $payload 'source.txt')
} finally { Pop-Location }
