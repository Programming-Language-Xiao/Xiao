cargo test --locked  --manifest-path core/rust/Cargo.toml -p xiao-runtime --lib -- fmt::tests::checkpoints_and_allocation_preserve_atomic_result --exact --nocapture
