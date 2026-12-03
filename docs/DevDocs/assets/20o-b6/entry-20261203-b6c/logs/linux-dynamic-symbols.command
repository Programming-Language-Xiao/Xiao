$root = (Get-ChildItem -Directory target/b6c/linux-evidence | Select-Object -Last 1).FullName
foreach ($artifact in (Get-ChildItem -LiteralPath $root -Recurse -Filter '*.exe')) {
    Write-Output $artifact.FullName
    llvm-readobj --dyn-symbols --needed-libs $artifact.FullName
    if ($LASTEXITCODE -ne 0) { break }
}
