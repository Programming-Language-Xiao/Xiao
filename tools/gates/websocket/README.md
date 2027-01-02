# WebSocket 回环互操作门禁

工程期 27-WS-HARDENING。在仓库根目录构建 Xiao 核心并运行 Bun 夹具。需要缓存中的 Rust 依赖及 PATH 上的 Bun。

```powershell
cargo build --manifest-path core/rust/Cargo.toml --locked --offline -p xiao-driver --bin xiao-core
bun tools/gates/websocket/interop.ts
```

Bun 在 `127.0.0.1` 选择空闲端口，使用真实 Xiao VM 连接。核对双导入、文本和二进制回显、双向 Ping/Pong、分片跨 UTF-8 字符边界，以及两端发起的 Close 码和原因。若构建使用其他产物目录，将 `xiao-core` 路径作为脚本的第一个参数传入。

## WSS 回环

`tls-peer.py` 由 `26_websocket` 启动。需要支持 TLS 1.3 的 Python/OpenSSL，可用 `XIAO_WEBSOCKET_PYTHON` 指定 Python。对端校验 SNI、ALPN、TLS 版本、Upgrade、帧方向和载荷，以 WebSocket Close 与双方 TLS `close_notify` 完成交换。Xiao 的 VM 测试使用 B8 夹具作用域中的固定证书时钟和测试根。

```sh
export RUST_TEST_THREADS=4
cargo test --manifest-path core/rust/Cargo.toml --offline --locked -j 4 -p xiao-driver --test 26_websocket websocket_wss_openssl_vm_golden -- --ignored --exact --nocapture
```

Bun 1.4.5 的 `Bun.serve` TLS 探针连通 TLS 1.3，但在显式提供 `http/1.1` 时未协商 ALPN。WSS 互操作使用上述 OpenSSL 对端。

## Linux 与 Apple Silicon macOS 原生门禁

在仓库根目录运行。需要 Rust 1.96.0、支持 TLS 1.3 的 Python/OpenSSL，以及配套的 LLVM `clang`、`llvm-as`、`llc`、`llvm-ar`、`llvm-nm`。macOS 可使用 `brew install llvm@21` 后将其 `bin` 目录加入 `PATH`。没有依赖缓存时先运行 `cargo fetch --locked --manifest-path core/rust/Cargo.toml`。

```bash
set -euo pipefail
export RUSTUP_TOOLCHAIN=1.96.0 RUST_TEST_THREADS=4 CARGO_BUILD_JOBS=4 CMAKE_BUILD_PARALLEL_LEVEL=4
export XIAO_CLANG="$(command -v clang)" XIAO_LLVM_AS="$(command -v llvm-as)" XIAO_LLC="$(command -v llc)"
export XIAO_LLVM_AR="$(command -v llvm-ar)" XIAO_LLVM_NM="$(command -v llvm-nm)"
target=x86_64-unknown-linux-gnu  # Apple Silicon 使用 aarch64-apple-darwin
mkdir -p "$PWD/target"
out="$(mktemp -d "$PWD/target/ws-evidence.XXXXXX")"
export CARGO_TARGET_DIR="$PWD/target/ws-native-build" TMPDIR="$out/tmp"
mkdir -p "$TMPDIR"
cargo_test=(cargo test --manifest-path core/rust/Cargo.toml --offline --locked -j 4)
archive=(python3 -B tools/gates/b8-runtime-archives.py --target "$target" --offline --target-dir "$CARGO_TARGET_DIR")
"${archive[@]}" --output-dir "$out/release"
"${archive[@]}" --fixture --output-dir "$out/fixture"
export XIAO_RUNTIME_LIBRARY="$out/release/libxiao_runtime.a"
export XIAO_RUNTIME_HTTP_LIBRARY="$out/release/http/libxiao_runtime_http.a"
export XIAO_B8_FIXTURE_LIBRARY="$out/fixture/http/libxiao_runtime_http.a"
python3 -B tools/gates/websocket/release-material.py "$XIAO_RUNTIME_LIBRARY" "$XIAO_RUNTIME_HTTP_LIBRARY"
"${cargo_test[@]}" -p xiao-intrinsics -p xiao-runtime-abi -p xiao-runtime-http --lib
"${cargo_test[@]}" -p xiao-driver --test 26_websocket
"${cargo_test[@]}" -p xiao-driver --test 26_websocket websocket_wss_openssl_vm_golden -- --ignored --exact --nocapture
"${cargo_test[@]}" -p xiao-driver --test 26_websocket websocket_native_golden -- --ignored --exact
"${cargo_test[@]}" -p xiao-driver --test 26_websocket websocket_wss_native_golden -- --ignored --exact --nocapture
cargo build --manifest-path core/rust/Cargo.toml --offline --locked -j 4 -p xiao-driver --bin xiao-core
bun tools/gates/websocket/interop.ts "$CARGO_TARGET_DIR/debug/xiao-core"
```

macOS 可以手动运行 `Xiao 27 WebSocket macOS`。核对宿主和提交 SHA、HTTP/ABI/intrinsics、`26_websocket`、OpenSSL VM 双导入、发布与夹具的 `archives.json`、发布材料检查、双导入原生 O0/O3 的 WS 与 WSS 以及 Bun WS 日志。归档回执须显示 HTTP 组件的 19 个 B8 符号、6 个 WebSocket v1 符号，核心 HTTP 符号和重复 ABI 均为 0。下载上传的日志及回执后再填写证据矩阵。见 [macOS workflow](../../../.github/workflows/websocket-macos.yml)。
