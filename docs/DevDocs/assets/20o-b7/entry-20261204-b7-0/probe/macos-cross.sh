#!/usr/bin/env bash
set -euo pipefail

if (( $# != 4 )); then
    echo "usage: $0 <profile> <MacOSX.sdk> <attempt-dir> <isolated-cache-dir>" >&2
    exit 2
fi

probe=$(dirname "$(realpath "$0")")
profile=$1
export SDKROOT
SDKROOT=$(realpath "$2")
attempt=$3
cache=$4
mkdir -p "$cache/bin"
cat > "$cache/bin/apple-clang" <<'SH'
#!/bin/sh
exec clang --target=arm64-apple-macosx -fuse-ld=lld "$@"
SH
chmod +x "$cache/bin/apple-clang"
export CC_aarch64_apple_darwin=clang
export AR_aarch64_apple_darwin=llvm-ar
export CFLAGS_aarch64_apple_darwin="-isysroot $SDKROOT"
export CARGO_TARGET_AARCH64_APPLE_DARWIN_LINKER
CARGO_TARGET_AARCH64_APPLE_DARWIN_LINKER=$(realpath "$cache/bin/apple-clang")

python3 -B "$probe/run.py" "$profile" aarch64-apple-darwin "$attempt" \
    --cargo-home "$cache/cargo" --target-dir "$cache/target" --mode cross
binary="$cache/target/aarch64-apple-darwin/release/b7-probe-$profile"
file "$binary" | tee "$attempt/object-header.stdout"
sha256sum "$binary" | tee "$attempt/object-sha256.stdout"
