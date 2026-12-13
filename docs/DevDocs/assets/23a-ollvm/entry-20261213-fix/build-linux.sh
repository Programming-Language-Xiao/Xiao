#!/usr/bin/env bash
set -euo pipefail
sdk=/root/23fix-sdk/LLVM-23.1.7-Linux-X64
"$sdk/bin/opt" --version
cmake -S /mnt/d/Temp/xiao-23a/xollvm -B /root/23fix-build-final -G Ninja \
  -DLLVM_DIR="$sdk/lib/cmake/llvm" -DCMAKE_C_COMPILER="$sdk/bin/clang" \
  -DCMAKE_CXX_COMPILER="$sdk/bin/clang++" -D_AES_CLANG_EXE="$sdk/bin/clang" \
  -DOBF_ENABLE_RDTSC_STRETCH=OFF -DCMAKE_BUILD_TYPE=Release -DCMAKE_CXX_FLAGS=-fno-rtti
cmake --build /root/23fix-build-final -j 6
ldd /root/23fix-build-final/Obfuscator.so
python3 /mnt/d/project/Xiao/Xiao/docs/DevDocs/assets/23a-ollvm/entry-20261213-fix/matrix.py \
 --opt "$sdk/bin/opt" --clang "$sdk/bin/clang" --objdump "$sdk/bin/llvm-objdump" \
 --plugin /root/23fix-build-final/Obfuscator.so \
 --input sample=/mnt/d/project/Xiao/Xiao/docs/DevDocs/assets/23a-ollvm/entry-20261213/sample.ll \
 --work /root/23fix-matrix --out /mnt/d/project/Xiao/Xiao/docs/DevDocs/assets/23a-ollvm/entry-20261213-fix/linux
