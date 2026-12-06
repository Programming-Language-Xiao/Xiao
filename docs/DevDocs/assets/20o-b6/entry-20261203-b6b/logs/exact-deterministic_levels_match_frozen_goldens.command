cargo test --locked --manifest-path core/rust/Cargo.toml -p xiao-runtime --lib compression::tests::deterministic_levels_match_frozen_goldens -- --exact --nocapture
