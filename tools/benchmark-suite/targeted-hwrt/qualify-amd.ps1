param(
	[Parameter(Mandatory=$true)][string]$Revision,
	[Parameter(Mandatory=$true)][string]$Output,
	[string]$Dxc="dxc.exe",
	[string]$ShaderCheckout="",
	[string]$ShaderRevision=""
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

# Run the real guest thin/queue path on the same adapter.
$env:PRC_REPLAY_AMD="1"
$env:PRC_REPLAY_THIN="1"
Run-Test "prc_guest_geometry_stream_replay" (Join-Path $Output "guest-thin.txt") "PRC_GUEST_REPLAY backend=amd mode=thin.*oracle=exact" 20
Remove-Item Env:PRC_REPLAY_AMD,Env:PRC_REPLAY_THIN -ErrorAction SilentlyContinue
if ($ShaderCheckout) {
	# An independent clean checkout of the exact PRC shader integration revision.
	Push-Location $ShaderCheckout
	try {
		if (-not $ShaderRevision -or (git rev-parse HEAD).Trim() -ne $ShaderRevision -or (git status --porcelain)) { throw "unexpected shader checkout" }
		$source=(Resolve-Path "crates/victory-shader/src/emit/raw_load_tests.rs").Path
		$original=[IO.File]::ReadAllBytes($source)
		try {
			foreach($fixture in @("abi-factorial.rs","visibility-page-factorial.rs")){
				[IO.File]::AppendAllText($source,[IO.File]::ReadAllText((Resolve-Path "tools/benchmark-suite/targeted-351/$fixture").Path))
			}
			$env:PRC_SHADER_AMD="1"
			$ShaderRevision | Set-Content (Join-Path $Output "shader-revision.txt")
			$log=Join-Path $Output "shader-four-arm.txt"
			foreach($block in 0..7){
				$env:PRC_BLOCK="$block"
				$arms=if($block%2 -eq 0){@("base","abi","shader","both")}else{@("both","shader","abi","base")}
				foreach($pos in 0..3){
					$env:PRC_POS="$pos";$env:PRC_ARM=$arms[$pos]
					foreach($selected in 0..1){
						$env:PRC_CBV_INDEX="$selected"
						& cargo test --locked --release -p victory-shader --lib prc_same_shader_abi_factorial_exact -- --ignored --nocapture --test-threads=1 2>&1 | Tee-Object -Append $log
						if($LASTEXITCODE -ne 0){throw "physical CBV arm failed"}
					}
					& cargo test --locked --release -p victory-shader --lib prc_visibility_page_factorial_exact -- --ignored --nocapture --test-threads=1 2>&1 | Tee-Object -Append $log
					if($LASTEXITCODE -ne 0){throw "physical visibility arm failed"}
				}
			}
			if (@(Select-String -Path $log -Pattern "PRC_ABI_FACTORIAL_EXACT .*physical=true.*oracle=exact").Count -ne 960){throw "incomplete physical CBV evidence"}
			if (@(Select-String -Path $log -Pattern "PRC_VISIBILITY_PAGE_EXACT .*physical=true.*oracle=exact").Count -ne 480){throw "incomplete physical visibility evidence"}
		} finally {
			[IO.File]::WriteAllBytes($source,$original)
			Remove-Item Env:PRC_SHADER_AMD,Env:PRC_BLOCK,Env:PRC_POS,Env:PRC_ARM,Env:PRC_CBV_INDEX -ErrorAction SilentlyContinue
		}
	} finally { Pop-Location }
}
