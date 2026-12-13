#!/usr/bin/env bash
set -euo pipefail
export PATH=/root/.cargo/bin:$PATH
export XIAO_LLVM_AR=/root/23fix-sdk/LLVM-23.1.7-Linux-X64/bin/llvm-ar
export XIAO_LLVM_NM=/root/23fix-sdk/LLVM-23.1.7-Linux-X64/bin/llvm-nm
python3 /mnt/d/project/Xiao/Xiao/tools/gates/b8-runtime-archives.py \
  --target x86_64-unknown-linux-gnu --target-dir /root/23fix2-target --output-dir /root/23fix2-http
