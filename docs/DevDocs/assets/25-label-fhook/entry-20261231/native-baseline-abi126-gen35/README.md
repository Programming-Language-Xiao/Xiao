# generator 35 ABI 1.26 原生无标基线

本目录固定 `codex/27-integration` 的提交 `7cf6c12fa441cb5f91a3b77d91bbc4d83708d21d`，捕获 Runtime ABI `1.26`（编码值 `65562`）和 generator `35` 的 Windows 与 WSL Linux 原生输出。每个平台保存 `scalar.ll`、`scalar.identity`、`table.ll`、`table.identity` 四份冻结文件。[manifest.json](manifest.json) 记录文件摘要、固定 Runtime、LLVM、链接器和 Rust 版本。[capture.log](capture.log) 保留命令与输出。[audit.md](audit.md) 记录 ABI、generator、工具链指纹和产物差异。

`label_fhook_native::native_default_off_baseline` 逐字节读取本目录的 LLVM 与 identity 文件。它使用独立临时目录编译对象，执行当前构建，再用固定的 `xiao-native-input.ll` basename 重链冻结 LLVM。对象和可执行文件均使用空白名单的 `compare_artifact_bytes`，标量和表用例分别要求输出 `3\n`、`7\n`，退出码为 `0` 且 stderr 为空。Windows 和 Linux 的严格比较各连续运行两次通过。

## 捕获

捕获 harness 是 [capture.rs](capture.rs)。它只写入临时输出目录，成功后将四份 `.ll` 与 `.identity` 复制到本目录。产品比较测试不读取 `XIAO_25_NATIVE_CAPTURE_DIR`，也没有运行时重捕获开关。

Windows 使用 Rust `1.96.0`、XIAO LLVM `23.1.7` 和 Visual Studio `18` 的 MSVC `14.52.37032.0`。`vcvars64.bat` 初始化 amd64 环境，c-ares 使用 Ninja 生成器。

```text
set CMAKE_GENERATOR=Ninja
set XIAO_CLANG=D:\LLVM23-full\clang+llvm-23.1.7-x86_64-pc-windows-msvc\bin\clang.exe
set XIAO_LLVM_AS=D:\LLVM23-full\clang+llvm-23.1.7-x86_64-pc-windows-msvc\bin\llvm-as.exe
set XIAO_LLC=D:\LLVM23-full\clang+llvm-23.1.7-x86_64-pc-windows-msvc\bin\llc.exe
set CARGO_TARGET_DIR=%CD%\target\w35
cargo build --offline --locked --manifest-path core\rust\Cargo.toml -j 4 -p xiao-runtime --release
set XIAO_RUNTIME_LIBRARY=%CD%\target\w35\release\xiao_runtime.lib
set XIAO_25_NATIVE_CAPTURE_DIR=%CD%\target\w35\capture
cargo test --offline --locked --manifest-path core\rust\Cargo.toml -j 4 -p xiao-driver --test label_fhook_capture -- --exact capture_native_abi126 --nocapture
```

WSL 使用 Ubuntu `26.04.1`、Rust `1.96.0`、LLVM `21.1.8` 和 GNU ld `2.46`。首次运行前 WSL registry 缺少锁定的 `rusqlite` 源码，因此执行了一次 `cargo fetch --locked`。之后的构建和捕获使用锁定依赖完成。

```text
export CMAKE_GENERATOR=Ninja
export XIAO_CLANG=/usr/lib/llvm-21/bin/clang
export XIAO_LLVM_AS=/usr/lib/llvm-21/bin/llvm-as
export XIAO_LLC=/usr/lib/llvm-21/bin/llc
export CARGO_TARGET_DIR=$PWD/target/l35
cargo build --locked --manifest-path core/rust/Cargo.toml -j 4 -p xiao-runtime --release
export XIAO_RUNTIME_LIBRARY=$PWD/target/l35/release/libxiao_runtime.a
export XIAO_25_NATIVE_CAPTURE_DIR=$PWD/target/l35/capture
cargo test --locked --manifest-path core/rust/Cargo.toml -j 4 -p xiao-driver --test label_fhook_capture -- --exact capture_native_abi126 --nocapture
```

旧的 `91fb71a4`、entry-20261216 和 generator 34 原生证据保持原字节。当前测试入口只使用本目录的 generator 35 Windows/Linux 文件。macOS 仍通过 `XIAO_25_MACOS_NATIVE_BASELINE_DIR` 接收实机捕获目录，手动 runner 从固定提交 `7cf6c12f` 解包并执行同一 ABI 1.26 harness。

`.github/workflows/maintenance-regression.yml` 中现有的三个 `--skip native_default_off_baseline` 保留。该 CI 没有冻结本目录使用的 Windows/Linux LLVM、链接器、Rust 探测库列表和 release Runtime 身份，不能在 CI 中声称逐字节 native baseline 已验证。
