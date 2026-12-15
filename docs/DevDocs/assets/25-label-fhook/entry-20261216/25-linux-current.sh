set -eu
export PATH=/root/.cargo/bin:$PATH
current=/root/xiao25-native-current
mkdir -p "$current"
cp -a /root/xiao25-native-before/core "$current/"
cp -a /root/xiao25-native-before/stdlib /root/xiao25-native-before/resources /root/xiao25-native-before/docs "$current/"
cp /mnt/d/project/Xiao/Xiao/core/rust/Cargo.lock "$current/core/rust/Cargo.lock"
for crate in xiao-codegen-llvm xiao-ir; do cp -a /mnt/d/project/Xiao/Xiao/core/rust/crates/$crate/. "$current/core/rust/crates/$crate/"; done
cp /mnt/d/project/Xiao/Xiao/core/rust/crates/xiao-driver/tests/label_fhook_native.rs "$current/core/rust/crates/xiao-driver/tests/"
export CARGO_TARGET_DIR=/root/xiao25-native-target
export XIAO_CLANG=/usr/bin/clang XIAO_LLVM_AS=/usr/bin/llvm-as XIAO_LLC=/usr/bin/llc XIAO_OPT=/usr/bin/opt
export XIAO_RUNTIME_LIBRARY="$CARGO_TARGET_DIR/release/libxiao_runtime.a"
cd "$current"
cargo test --manifest-path core/rust/Cargo.toml -p xiao-driver --test label_fhook_native -j 2 -- --ignored --nocapture --test-threads=1
cp -a docs/DevDocs/assets/25-label-fhook/entry-20261216/. /mnt/d/project/Xiao/Xiao/docs/DevDocs/assets/25-label-fhook/entry-20261216/
