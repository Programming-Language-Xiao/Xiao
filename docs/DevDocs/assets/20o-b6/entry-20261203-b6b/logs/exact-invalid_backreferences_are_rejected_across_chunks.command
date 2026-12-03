cargo test --locked --manifest-path core/rust/Cargo.toml -p xiao-runtime --lib compression::tests::invalid_backreferences_are_rejected_across_chunks -- --exact --nocapture
