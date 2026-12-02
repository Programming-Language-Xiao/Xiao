$b5Vcvars = 'C:/Program Files/Microsoft Visual Studio/18/Community/VC/Auxiliary/Build/vcvars64.bat'
$b5Batch = '"' + $b5Vcvars + '" >nul && set'
$b5Vars = & cmd.exe /d /s /c $b5Batch
if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
foreach ($b5Line in $b5Vars) {
    $b5Separator = $b5Line.IndexOf('=')
    if ($b5Separator -gt 0) {
        [Environment]::SetEnvironmentVariable($b5Line.Substring(0,$b5Separator),$b5Line.Substring($b5Separator + 1))
    }
}
$env:PATH = "$env:VCToolsInstallDir/bin/Hostx64/x64;$env:PATH"
$env:XIAO_CLANG = 'D:/msys64/ucrt64/bin/clang.exe'
$env:XIAO_LLVM_AS = 'D:/msys64/ucrt64/bin/llvm-as.exe'
$env:XIAO_LLC = 'D:/msys64/ucrt64/bin/llc.exe'
$env:XIAO_RUNTIME_LIBRARY = 'D:/project/Xiao/Xiao/target/b5c/release-build/release/xiao_runtime.lib'
$env:XIAO_B5C_EVIDENCE = 'D:/project/Xiao/Xiao/target/b5c/evidence'
$env:XIAO_B4C_EVIDENCE = 'D:/project/Xiao/Xiao/target/b5c/b4-regression'
rustc -vV
if ($LASTEXITCODE -ne 0) { return }
& $env:XIAO_CLANG --version
if ($LASTEXITCODE -ne 0) { return }
& $env:XIAO_LLVM_AS --version
if ($LASTEXITCODE -ne 0) { return }
& $env:XIAO_LLC --version
if ($LASTEXITCODE -ne 0) { return }
Get-FileHash -Algorithm SHA256 $env:XIAO_CLANG,$env:XIAO_LLVM_AS,$env:XIAO_LLC,$env:XIAO_RUNTIME_LIBRARY,(Get-Command link.exe).Source | Format-List
