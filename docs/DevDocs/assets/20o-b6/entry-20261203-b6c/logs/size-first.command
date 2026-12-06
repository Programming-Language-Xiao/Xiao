cargo test --locked --manifest-path core/rust/Cargo.toml -p xiao-driver --test artifact_size_regression -- deterministic_artifacts_do_not_grow_past_committed_baseline --exact --nocapture
