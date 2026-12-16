#!/usr/bin/env bash
set -eu
export PATH="/root/.cargo/bin:$PATH"
src=/mnt/d/project/Xiao/Xiao
dst=/root/xiao25-native-current
# 复用 25-1B-2 隔离目录/Runtime；同步当前产品与测试源码，不访问其他分支。
rsync -a "$src/core/rust/crates/" "$dst/core/rust/crates/"
cp "$src/core/rust/Cargo.toml" "$src/core/rust/Cargo.lock" "$dst/core/rust/"
rsync -a "$src/docs/DevDocs/assets/25-label-fhook/entry-20261216/examples/" "$dst/docs/DevDocs/assets/25-label-fhook/entry-20261216/examples/"
mkdir -p "$dst/docs/UseDocs/language/functions"
cp "$src/docs/UseDocs/language/functions/labels.md" "$dst/docs/UseDocs/language/functions/labels.md"
cd "$dst"
export CARGO_TARGET_DIR=/root/xiao25-native-target
export XIAO_CLANG=/usr/bin/clang XIAO_LLVM_AS=/usr/bin/llvm-as
export XIAO_LLC=/usr/bin/llc XIAO_OPT=/usr/bin/opt
export XIAO_RUNTIME_LIBRARY=/root/xiao25-native-target/release/libxiao_runtime.a
cargo test --manifest-path core/rust/Cargo.toml -p xiao-driver --test label_fhook_native -j 2 -- --ignored --nocapture --test-threads=1
cargo test --manifest-path core/rust/Cargo.toml -p xiao-driver --test label_fhook_vm -j 2 -- --nocapture
