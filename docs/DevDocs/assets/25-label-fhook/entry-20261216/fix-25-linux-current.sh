#!/usr/bin/env bash
set -eu
export PATH=/root/.cargo/bin:$PATH
current=/root/xiao25-native-current
cp /mnt/d/project/Xiao/Xiao/core/rust/crates/xiao-codegen-llvm/src/toolchain.rs "$current/core/rust/crates/xiao-codegen-llvm/src/toolchain.rs"
cp /mnt/d/project/Xiao/Xiao/core/rust/crates/xiao-codegen-llvm/src/lib.rs "$current/core/rust/crates/xiao-codegen-llvm/src/lib.rs"
cp /mnt/d/project/Xiao/Xiao/core/rust/crates/xiao-codegen-llvm/src/dynamic.rs "$current/core/rust/crates/xiao-codegen-llvm/src/dynamic.rs"
cp /mnt/d/project/Xiao/Xiao/core/rust/crates/xiao-driver/tests/label_fhook_native.rs "$current/core/rust/crates/xiao-driver/tests/label_fhook_native.rs"
export CARGO_TARGET_DIR=/root/xiao25-native-target XIAO_CLANG=/usr/bin/clang XIAO_LLVM_AS=/usr/bin/llvm-as XIAO_LLC=/usr/bin/llc XIAO_OPT=/usr/bin/opt XIAO_RUNTIME_LIBRARY=/root/xiao25-native-target/release/libxiao_runtime.a
cd "$current"
cargo test --manifest-path core/rust/Cargo.toml -p xiao-driver --test label_fhook_native -j 2 -- --ignored --nocapture --test-threads=1
