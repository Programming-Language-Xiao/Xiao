$archive = (Resolve-Path target/b6c/macos-runtime.a).Path
& llvm-nm --defined-only --extern-only --format=posix $archive 1> target/b6c/macos-symbols-all.stdout.log
if ($LASTEXITCODE -ne 0) { return }
$symbols = @(rg -o '^_xiao_runtime_(regex|compression|fmt)_\w+' target/b6c/macos-symbols-all.stdout.log | Sort-Object -Unique)
$symbols
if ($symbols.Length -ne 12) { $global:LASTEXITCODE = 1; return }
Get-FileHash -Algorithm SHA256 $archive
$member = llvm-ar t $archive | Where-Object { $_ -like 'xiao_runtime*.o' } | Select-Object -First 1
Push-Location target/b6c
try {
    & llvm-ar x $archive $member
    if ($LASTEXITCODE -ne 0) { return }
    & llvm-readobj --file-headers $member
} finally { Pop-Location }
