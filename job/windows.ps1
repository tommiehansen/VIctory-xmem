$ErrorActionPreference = 'Stop'
$PSNativeCommandUseErrorActionPreference = $true
python "$PSScriptRoot/export.py"
if ($LASTEXITCODE -ne 0) { throw 'Windows export failed' }
