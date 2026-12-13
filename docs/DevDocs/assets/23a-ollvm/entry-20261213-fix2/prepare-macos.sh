#!/usr/bin/env bash
set -euo pipefail
test "$(uname -m)" = arm64
recipe=$(cd "$(dirname "$0")" && pwd)
mkdir -p "$FIX2_WORK" "$FIX2_RECEIPT"
exec > >(tee "$FIX2_RECEIPT/prepare.log") 2>&1
uname -a
sw_vers
xcodebuild -version
xcrun --show-sdk-path
df -h "$FIX2_WORK"
brew install llvm cmake ninja
sdk=$(brew --prefix llvm)
test "$("$sdk/bin/llvm-config" --version)" = 23.1.7
# Rolling brew is accepted only if exact version matches; no silent upgrade.
brew info --json=v2 llvm > "$FIX2_RECEIPT/brew-llvm.json"
python3 - "$FIX2_RECEIPT/brew-llvm.json" <<'PY'
import json,sys
f=json.load(open(sys.argv[1]))['formulae'][0]
assert f['versions']['stable']=='23.1.7' and f['revision']==1
assert f['urls']['stable']['checksum']=='dad1251bcc0b96000c6dc68097b571b7de9794cb77c30c0adbd35d297de6923c'
PY
brew list --versions > "$FIX2_RECEIPT/brew-dependencies.txt"
src="$FIX2_WORK/xollvm"
git init "$src"
git -C "$src" remote add origin https://github.com/und3ath/xollvm.git
git -C "$src" fetch --depth=1 origin fd20aaf2f8a14097b16552c0f8d7422cbe6105f1
git -C "$src" checkout --detach FETCH_HEAD
python3 "$recipe/source-audit.py" --source "$src" --out "$FIX2_RECEIPT/source"
git -C "$src" apply "$recipe/xollvm-cmake.patch"
git -C "$src" diff --binary > "$FIX2_RECEIPT/source/applied.patch"
rtti_flag=''
if [[ $("$sdk/bin/llvm-config" --has-rtti) == NO ]]; then rtti_flag=-DCMAKE_CXX_FLAGS=-fno-rtti; fi
export PATH="$sdk/bin:$PATH"
cmake -S "$src" -B "$FIX2_WORK/build" -G Ninja \
  -DLLVM_DIR="$sdk/lib/cmake/llvm" -DCMAKE_C_COMPILER="$sdk/bin/clang" \
  -DCMAKE_CXX_COMPILER="$sdk/bin/clang++" -D_AES_CLANG_EXE="$sdk/bin/clang" \
  -DOBF_ENABLE_RDTSC_STRETCH=OFF -DCMAKE_BUILD_TYPE=Release ${rtti_flag:+"$rtti_flag"}
cmake --build "$FIX2_WORK/build" -j 3
plugin=$(find "$FIX2_WORK/build" -maxdepth 2 \( -name Obfuscator.so -o -name Obfuscator.dylib \) -print -quit)
test -n "$plugin"
otool -L "$plugin"
codesign -dv --verbose=4 "$plugin" 2>&1 || true
xattr -l "$plugin"
"$sdk/bin/llvm-config" --version --host-target --cxxflags --shared-mode
cp "$FIX2_WORK/build/CMakeCache.txt" "$FIX2_RECEIPT/CMakeCache.txt"
printf 'FIX2_SDK=%s\nFIX2_PLUGIN=%s\n' "$sdk" "$plugin" >> "$GITHUB_ENV"
