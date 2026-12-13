#!/usr/bin/env bash
set -euo pipefail
export PATH=/root/.cargo/bin:$PATH
export FIX2_SDK=/root/23fix-sdk/LLVM-23.1.7-Linux-X64
export FIX2_PLUGIN=/root/23fix-build-final/Obfuscator.so
export FIX2_RECEIPT=/mnt/d/project/Xiao/Xiao/docs/DevDocs/assets/23a-ollvm/entry-20261213-fix2/linux
python3 /mnt/d/project/Xiao/Xiao/docs/DevDocs/assets/23a-ollvm/entry-20261213-fix2/host-identity.py
cp /root/23fix2-cargo.log "$FIX2_RECEIPT/core-build.log"
cp /root/23fix2-runtime-release.log "$FIX2_RECEIPT/runtime-build.log"
cp /root/23fix-build-final/CMakeCache.txt "$FIX2_RECEIPT/plugin-CMakeCache.txt"
