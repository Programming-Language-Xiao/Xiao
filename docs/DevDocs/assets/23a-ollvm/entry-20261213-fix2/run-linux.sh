#!/usr/bin/env bash
set -euo pipefail
export PATH=/root/.cargo/bin:$PATH
export FIX2_SDK=/root/23fix-sdk/LLVM-23.1.7-Linux-X64
export FIX2_PLUGIN=/root/23fix-build-final/Obfuscator.so
export FIX2_TARGET=/root/23fix2-target
export FIX2_WORK=/root/23fix2-work
export FIX2_RECEIPT=/mnt/d/project/Xiao/Xiao/docs/DevDocs/assets/23a-ollvm/entry-20261213-fix2/linux
exec bash /mnt/d/project/Xiao/Xiao/docs/DevDocs/assets/23a-ollvm/entry-20261213-fix2/run-host.sh
