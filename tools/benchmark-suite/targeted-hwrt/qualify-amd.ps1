param(
	[Parameter(Mandatory=$true)][string]$Revision,
	[Parameter(Mandatory=$true)][string]$Output,
	[string]$Dxc="dxc.exe"
)
$ErrorActionPreference="Stop"
$actual=(git rev-parse HEAD).Trim()
if ($actual -ne $Revision) { throw "unexpected checkout $actual" }
if (git status --porcelain) { throw "use a clean checkout" }
$Output=[IO.Path]::GetFullPath($Output)
$root=(git rev-parse --show-toplevel).Trim()
if ($Output.StartsWith($root,[StringComparison]::OrdinalIgnoreCase)) { throw "store logs outside checkout" }
New-Item -ItemType Directory -Force $Output | Out-Null
Remove-Item Env:VICTORY_D3D12_WARP -ErrorAction SilentlyContinue
Remove-Item Env:VICTORY_WARP -ErrorAction SilentlyContinue
$env:PRC_RAY_QUERY_DXIL=Join-Path $Output "ray-hit.dxil"
$Revision | Set-Content (Join-Path $Output "revision.txt")
& $Dxc --version 2>&1 | Tee-Object (Join-Path $Output "compiler.txt")
if ($LASTEXITCODE -ne 0) { throw "DXC version failed" }
& $Dxc -T cs_6_6 -E main -O3 -Fo $env:PRC_RAY_QUERY_DXIL tools/benchmark-suite/targeted-hwrt/ray-hit.hlsl
if ($LASTEXITCODE -ne 0) { throw "DXC compilation failed" }
Get-FileHash -Algorithm SHA256 $env:PRC_RAY_QUERY_DXIL | Out-File (Join-Path $Output "shader-sha256.txt")
function Run-Test($Name,$Log,$Marker,$Rows) {
	& cargo test --locked --release -p victory-gpu --lib $Name -- --ignored --nocapture --test-threads=1 2>&1 | Tee-Object $Log
	if ($LASTEXITCODE -ne 0) { throw "test failed: $Name" }
	$count=@(Select-String -Path $Log -Pattern $Marker).Count
	if ($count -ne $Rows) { throw "incomplete evidence: $Name $count/$Rows" }
}
Run-Test "prc_hwrt_remap_indirect_lifecycle" (Join-Path $Output "remap.txt") "HWRT_REMAP_LIFECYCLE mode=indirect.*oracle=exact" 32
foreach ($n in @(2,256,1024)) {
	$env:PRC_RAY_INSTANCES="$n"
	Run-Test "prc_hwrt_remap_ray_hit_equivalence" (Join-Path $Output "ray-chain-$n.txt") "HWRT_RAY_CHAIN .*instances=$n .*oracle=exact" 48
}
Remove-Item Env:PRC_RAY_INSTANCES -ErrorAction SilentlyContinue
