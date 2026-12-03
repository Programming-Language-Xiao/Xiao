cargo test --locked --manifest-path core/rust/Cargo.toml -p xiao-runtime --lib compression::tests::output_trailer_headroom_and_private_capacity_are_charged_before_reserve -- --exact --nocapture
