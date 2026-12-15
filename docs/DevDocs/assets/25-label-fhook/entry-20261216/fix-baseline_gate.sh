#!/usr/bin/env bash
set -eu
cp /mnt/d/project/Xiao/Xiao/.codex-tmp/baseline_gate.rs /root/xiao25-native-before/core/rust/crates/xiao-driver/tests/zz_baseline_gate.rs
export PATH=/root/.cargo/bin:/usr/bin:/bin
export CARGO_TARGET_DIR=/root/xiao25-baseline-target
export XIAO_CLANG=/usr/bin/clang XIAO_LLVM_AS=/usr/bin/llvm-as XIAO_LLC=/usr/bin/llc XIAO_RUNTIME_LIBRARY=/root/xiao25-native-target/release/libxiao_runtime.a
cd /root/xiao25-native-before
cargo test --manifest-path core/rust/Cargo.toml -p xiao-driver --test zz_baseline_gate -j 2 -- --nocapture
