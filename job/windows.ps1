$ErrorActionPreference = 'Stop'
$PSNativeCommandUseErrorActionPreference = $true
$env:CARGO_INCREMENTAL = '0'
$source_sha = '65c3590ceca7d6a93ffa045ddbeded9166a24ad4'
$root = Join-Path $env:RUNNER_TEMP 'ambient-volume-source'
$payload = $env:CI_ARTIFACT_DIR
New-Item -ItemType Directory -Force $root,$payload | Out-Null
git init -q $root
git -C $root config core.autocrlf false
git -C $root fetch --no-tags --depth=1 https://github.com/tommiehansen/VIctory-xmem.git $source_sha
git -C $root checkout --detach FETCH_HEAD
if ((git -C $root rev-parse HEAD).Trim() -ne $source_sha) { throw 'source mismatch' }
if ((git -C $root hash-object crates/victory-gpu/src/ambient.rs).Trim() -ne '051001914c2d736e7552719bf9a8e9dccf3318fc') { throw 'ambient source mismatch' }
Add-Type -TypeDefinition @'
using System;
using System.Runtime.InteropServices;
using System.Text;
public static class AmbientCompiler {
    [DllImport("d3dcompiler_47.dll", CallingConvention=CallingConvention.StdCall, CharSet=CharSet.Ansi)]
    static extern int D3DCompile(byte[] src, UIntPtr len, string name, IntPtr defines, IntPtr include, string entry, string target, uint flags1, uint flags2, out IntPtr code, out IntPtr errors);
    public static void Compile(string source,string entry) {
        byte[] bytes=Encoding.UTF8.GetBytes(source);
        IntPtr code, errors;
        int hr=D3DCompile(bytes,(UIntPtr)bytes.Length,"ambient",IntPtr.Zero,IntPtr.Zero,entry,"cs_5_1",0,0,out code,out errors);
        try {
            if(hr<0 || code==IntPtr.Zero) throw new Exception(entry+" D3DCompile HRESULT 0x"+hr.ToString("X8"));
        } finally {
            if(code!=IntPtr.Zero) Marshal.Release(code);
            if(errors!=IntPtr.Zero) Marshal.Release(errors);
        }
    }
}
'@
$ambient = Get-Content (Join-Path $root 'crates/victory-gpu/src/ambient.rs') -Raw
$match = [regex]::Match($ambient,'const SOURCE: &str = r#"(.*?)"#;',[System.Text.RegularExpressions.RegexOptions]::Singleline)
if (!$match.Success) { throw 'HLSL extraction failed' }
$entries = [ordered]@{ 'KEEP:keep'='keep'; 'KEEP:mean'='mean'; 'PLACE:place'='place'; 'GATHER:gather'='gather'; 'RAISE:raise'='raise'; 'AIR:clear_air'='clear_air'; 'HOLD:hold'='hold'; 'HOLDF:hold_f'='hold_f'; 'REFLECT:reflect_light'='reflect_light' }
foreach ($blue in 0,1) {
    foreach ($item in $entries.GetEnumerator()) {
        $part = $item.Key.Split(':')[0]
        $shader = "#define $part`n#define FILTER_BLUE $blue`n" + $match.Groups[1].Value
        [AmbientCompiler]::Compile($shader,$item.Value)
        "D3DCOMPILE PASS $part $($item.Value) FILTER_BLUE=$blue" | Tee-Object -FilePath (Join-Path $payload 'hlsl-compile.log') -Append
    }
}
Push-Location $root
try {
    rustc +stable --version | Tee-Object -FilePath (Join-Path $payload 'rustc.txt')
    $log = Join-Path $payload 'ambient-tests.log'
    cargo +stable test --locked --release -p victory-gpu --lib ambient::tests:: -- --test-threads=1 2>&1 | Tee-Object -FilePath $log
    if ($LASTEXITCODE -ne 0) { throw 'Ambient tests failed' }
    if ((Get-Content $log -Raw) -notmatch '(?m)test .*volume_far_setting \.\.\. ok') { throw 'missing settings test' }
    cargo +stable check --locked --release -p victory-gpu --features diagnostics 2>&1 | Tee-Object -FilePath (Join-Path $payload 'diagnostics-check.log')
    if ($LASTEXITCODE -ne 0) { throw 'Diagnostics build failed' }
} finally { Pop-Location }
@('source=' + $source_sha,'test_family=ambient-volume-cap','correctness=passed','performance=not_requested') | Set-Content -Encoding utf8 (Join-Path $payload 'source.txt')
