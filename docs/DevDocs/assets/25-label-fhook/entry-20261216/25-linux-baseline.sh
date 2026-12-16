set -eu
export PATH=/root/.cargo/bin:$PATH
before=/root/xiao25-native-before
mkdir -p "$before"
tar -xf /mnt/d/project/Xiao/Xiao/.codex-tmp/25-native-before.tar -C "$before"
cp /mnt/d/project/Xiao/Xiao/core/rust/crates/xiao-driver/tests/label_fhook_native.rs "$before/core/rust/crates/xiao-driver/tests/label_fhook_native.rs"
export CARGO_TARGET_DIR=/root/xiao25-native-target
export XIAO_CLANG=/usr/bin/clang XIAO_LLVM_AS=/usr/bin/llvm-as XIAO_LLC=/usr/bin/llc
mkdir -p "$before/docs/DevDocs/assets/20o-b7/entry-20261204-b7-5/fixtures"
cp /mnt/d/project/Xiao/Xiao/docs/DevDocs/assets/20o-b7/entry-20261204-b7-5/fixtures/* "$before/docs/DevDocs/assets/20o-b7/entry-20261204-b7-5/fixtures/"
cd "$before"
cargo build --manifest-path core/rust/Cargo.toml -p xiao-runtime --release -j 2
export XIAO_RUNTIME_LIBRARY="$CARGO_TARGET_DIR/release/libxiao_runtime.a"
export XIAO_25_CAPTURE_NATIVE=1
mkdir -p docs/DevDocs/assets/25-label-fhook/entry-20261216
cargo test --manifest-path core/rust/Cargo.toml -p xiao-driver --test label_fhook_native -j 2 native_default_off_baseline -- --ignored --nocapture
cp -r docs/DevDocs/assets/25-label-fhook/entry-20261216/linux-baseline /mnt/d/project/Xiao/Xiao/docs/DevDocs/assets/25-label-fhook/entry-20261216/
