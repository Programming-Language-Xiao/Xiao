cargo test --locked --manifest-path core/rust/Cargo.toml -p xiao-runtime --lib compression::tests::checkpoints_precede_validation_and_cover_byte_scans -- --exact --nocapture
