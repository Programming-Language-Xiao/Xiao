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
function Get-B5EvidenceRoot($b5Entry) {
    $b5Line = Get-Content -Encoding utf8 "$b5Logs/$b5Entry.stdout.log" | Where-Object { $_ -match '^B5C [A-Z]:\\' } | Select-Object -First 1
    if (-not $b5Line) { throw "缺少 $b5Entry 产物目录" }
    $b5Line.Substring(4)
}
$b5Replay = Get-B5EvidenceRoot 'b5-replay-final'
$b5Native = Get-B5EvidenceRoot 'b5-native-final'
$b5Types = Get-B5EvidenceRoot 'b5-types-final'
$b5Control = Get-B5EvidenceRoot 'b5-control-final'
Copy-Item -LiteralPath core/rust/target/debug/xiao-core.exe -Destination target/b5c/xiao-core-30-final.exe
python -B -X utf8 docs/DevDocs/assets/20o-b5/entry-20261203-b5c/replay-matrix.py --b4-core target/b5c/b4-cargo/debug/xiao-core.exe --b4-runtime target/b5c/b4-cargo/release/xiao_runtime.lib --b4-stdlib target/b5c/b4-source/stdlib --b4-source target/b5c/b4-source/core/rust/crates/xiao-driver/tests/20o_b4_carrier/data.xiao --b5-core target/b5c/xiao-core-30-final.exe --replay $b5Replay --native $b5Native --output target/b5c/matrix-final
