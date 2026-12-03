cargo test --locked --manifest-path core/rust/Cargo.toml -p xiao-runtime --lib compression::tests::empty_and_binary_arrays_have_independent_ownership -- --exact --nocapture
