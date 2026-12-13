#!/usr/bin/env bash
# Manual CI recipe, not installed into product workflows. Linux/macOS only.
set -euo pipefail
: "${XIAO_FIX_SDK:?absolute LLVM 23.1.7 SDK root}"
: "${XIAO_FIX_SOURCE:?fixed xollvm checkout}"
: "${XIAO_FIX_WORK:?external artifact directory}"
test "$(git -C "$XIAO_FIX_SOURCE" rev-parse HEAD)" = fd20aaf2f8a14097b16552c0f8d7422cbe6105f1
export PATH="$XIAO_FIX_SDK/bin:$PATH"
llvm-config --version | grep -x '23.1.7'
uname -a
if test "$(uname)" = Darwin; then
  test "$(uname -m)" = arm64
  xcodebuild -version
  xcrun --show-sdk-path
  sw_vers
fi
cmake -S "$XIAO_FIX_SOURCE" -B "$XIAO_FIX_WORK/build" -G Ninja \
  -DLLVM_DIR="$XIAO_FIX_SDK/lib/cmake/llvm" \
  -DCMAKE_C_COMPILER="$XIAO_FIX_SDK/bin/clang" \
  -DCMAKE_CXX_COMPILER="$XIAO_FIX_SDK/bin/clang++" \
  -DOBF_ENABLE_RDTSC_STRETCH=OFF -DCMAKE_BUILD_TYPE=Release
cmake --build "$XIAO_FIX_WORK/build" -j 4
plugin=$(find "$XIAO_FIX_WORK/build" -maxdepth 2 \( -name Obfuscator.so -o -name Obfuscator.dylib \) -print -quit)
test -n "$plugin"
if test "$(uname)" = Darwin; then
  otool -L "$plugin"
  codesign -dv --verbose=4 "$plugin" 2>&1 || true # diagnostic only, not signing approval
  xattr -l "$plugin"
fi
recipe=$(cd "$(dirname "$0")" && pwd)
python3 "$recipe/matrix.py" --opt "$XIAO_FIX_SDK/bin/opt" \
  --clang "$XIAO_FIX_SDK/bin/clang" --objdump "$XIAO_FIX_SDK/bin/llvm-objdump" \
  --plugin "$plugin" --input "sample=$recipe/../entry-20261213/sample.ll" \
  --work "$XIAO_FIX_WORK/matrix" --out "$XIAO_FIX_WORK/receipt"
# Real Xiao coverage requires HOST-generated IR and matching HOST Runtime, then:
# matrix.py ... --input control=<host-control.ll> --input denied=<host-denied.ll>
#   --input error=<host-error.ll> --link-arg <host-runtime.a> --link-arg=-lpthread ...
# Do not retarget Windows IR or substitute fake Runtime stubs.
