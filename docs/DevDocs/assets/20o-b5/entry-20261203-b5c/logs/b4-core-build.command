
& "$env:SystemRoot/System32/tar.exe" -xf target/b5c/b4-source.tar -C target/b5c/b4-source
if ($LASTEXITCODE -ne 0) { return }
cargo build --locked --manifest-path target/b5c/b4-source/core/rust/Cargo.toml --target-dir target/b5c/b4-cargo -p xiao-driver --bin xiao-core
