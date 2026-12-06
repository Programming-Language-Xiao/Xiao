$env:XIAO_RUST_DOC_ADAPTER = (Resolve-Path 'core/rust/target/debug/xiao-doc-coverage-rust.exe').Path
bun run check:coverage --public-threshold 100 --total-threshold 90
