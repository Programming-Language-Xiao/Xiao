rustc -vV
cargo --version
& $env:XIAO_CLANG --version
& $env:XIAO_LLVM_AS --version
& $env:XIAO_LLC --version
Get-FileHash -Algorithm SHA256 -LiteralPath $env:XIAO_RUNTIME_LIBRARY,'target/b6c/baseline-build/release/xiao_runtime.lib','core/rust/Cargo.lock','tests/benchmarks/Cargo.lock'
$global:LASTEXITCODE = 0
