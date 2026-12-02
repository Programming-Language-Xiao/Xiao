#!/usr/bin/env bash
set -euxo pipefail

# The official rust-std archive can be fetched separately or reused from B4-0.
archive=$(realpath "$1")
log=$(realpath -m "$2")
package=rust-std-1.96.0-aarch64-apple-darwin
checksum=439c4f71060b913e00db3a2e01340b2da0aa49978b843e36871f3250267c63f8
probe=$(dirname "$(realpath "$0")")
task=$(mktemp -d -t xiao-b5-0-darwin.XXXXXXXX)
trap 'rm -rf -- "$task"' EXIT
printf '%s  %s\n' "$checksum" "$archive" | sha256sum --check
host_toolchain=$(rustc +1.96.0 --print sysroot)
target_lib="$package/rust-std-aarch64-apple-darwin/lib/rustlib/aarch64-apple-darwin"
tar -xJf "$archive" -C "$task" "$target_lib"
mkdir -p "$task/sysroot/lib/rustlib"
ln -s "$host_toolchain/lib/rustlib/x86_64-unknown-linux-gnu" "$task/sysroot/lib/rustlib/"
ln -s "$task/$target_lib" "$task/sysroot/lib/rustlib/"
python3 -B -X utf8 "$probe/run.py" aarch64-apple-darwin "$log" --check-only --sysroot "$task/sysroot" --offline
