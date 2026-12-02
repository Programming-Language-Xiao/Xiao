$env:XIAO_B5C_EVIDENCE = 'D:/project/Xiao/Xiao/target/b5c/evidence'
cargo test --locked --manifest-path core/rust/Cargo.toml -p xiao-driver --test 20o_b5_carrier -- --nocapture
