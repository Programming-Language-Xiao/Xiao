#!/usr/bin/env bash
set -euo pipefail
: "${FIX2_SDK:?matching SDK}"
: "${FIX2_PLUGIN:?matching plugin}"
: "${FIX2_TARGET:?Cargo target directory}"
: "${FIX2_WORK:?external work directory}"
: "${FIX2_RECEIPT:?receipt directory}"
recipe=$(cd "$(dirname "$0")" && pwd)
export PATH="$FIX2_SDK/bin:$PATH"
mkdir -p "$FIX2_RECEIPT" "$FIX2_WORK"
python3 "$recipe/host-identity.py"
python3 "$recipe/generate.py" --core "$FIX2_TARGET/debug/xiao-core" \
  --runtime "$FIX2_TARGET/release/libxiao_runtime.a" --llvm "$FIX2_SDK/bin" \
  --work "$FIX2_WORK/real" --out "$FIX2_RECEIPT/real"
python3 "$recipe/native-libs.py" "$FIX2_WORK" "$FIX2_RECEIPT"
linkargs=(--link-arg "$FIX2_TARGET/release/libxiao_runtime.a")
while IFS= read -r lib; do linkargs+=(--link-arg="$lib"); done < "$FIX2_RECEIPT/native-libs.args.txt"
matrix="$recipe/../entry-20261213-fix/matrix.py"
common=(--opt "$FIX2_SDK/bin/opt" --plugin "$FIX2_PLUGIN" --clang "$FIX2_SDK/bin/clang" --objdump "$FIX2_SDK/bin/llvm-objdump")
python3 "$matrix" "${common[@]}" --work "$FIX2_WORK/real-matrix" --out "$FIX2_RECEIPT/real-matrix" \
  --input "control=$FIX2_WORK/real/control.ll" --input "denied=$FIX2_WORK/real/denied.ll" \
  --input "error=$FIX2_WORK/real/error.ll" "${linkargs[@]}"
python3 "$matrix" "${common[@]}" --work "$FIX2_WORK/minimal" --out "$FIX2_RECEIPT/minimal" \
  --input "sample=$recipe/../entry-20261213/sample.ll"
python3 "$matrix" "${common[@]}" --work "$FIX2_WORK/effect" --out "$FIX2_RECEIPT/effect" \
  --input "effect=$recipe/effectiveness.ll"
python3 "$recipe/effectiveness.py" --work "$FIX2_WORK/effect" --receipt "$FIX2_RECEIPT/effect" \
  --clang "$FIX2_SDK/bin/clang" --objdump "$FIX2_SDK/bin/llvm-objdump"
python3 "$recipe/finalize.py" "$FIX2_RECEIPT"
