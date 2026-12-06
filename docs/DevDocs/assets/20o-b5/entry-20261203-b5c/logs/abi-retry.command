
cargo test --locked --manifest-path core/rust/Cargo.toml -p xiao-runtime --lib -- abi::abi_data::tests::numeric_abi_borrows_and_preserves_output --exact --nocapture
