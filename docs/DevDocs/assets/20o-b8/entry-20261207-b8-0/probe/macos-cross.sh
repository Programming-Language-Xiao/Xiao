#!/usr/bin/env bash
set -euo pipefail

if (( $# != 4 )); then
    echo "usage: $0 <candidate> <MacOSX.sdk> <scratch> <out>" >&2
    exit 2
fi

probe=$(dirname "$(realpath "$0")")
scratch=$(realpath -m "$3")
mkdir -p "$scratch"
export SDKROOT
SDKROOT=$(realpath "$2")
export MACOSX_DEPLOYMENT_TARGET=12.3

cat > "$scratch/apple-clang" <<'LINKER'
#!/bin/sh
exec clang --target=arm64-apple-macosx -fuse-ld=lld -isysroot "$SDKROOT" "$@"
LINKER
chmod +x "$scratch/apple-clang"
export CARGO_TARGET_AARCH64_APPLE_DARWIN_LINKER="$scratch/apple-clang"

python3 -B "$probe/run.py" "$1" aarch64-apple-darwin "$scratch" "$4" --cross
