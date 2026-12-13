# Xiao HTTP Runtime

## 目录职责

工程期 20O-B8。VM 传入冻结的操作、只读参数、能力掩码、时钟和取消通道，取得 Runtime 值或原始中断。LLVM 原生程序经独立 C ABI 获得同一内核的结果。 [HTTP 内核](src/http/README.md)

Rust 入口依赖核心 Runtime 的内部组件接口以及冻结的 intrinsic 和 ABI 声明。B7 核心 Runtime 提供 TLS、值槽、引用计数和运行控制。HTTP 帧由 `httparse` 解析，DNS 由 `c-ares` 驱动。VM 的执行循环、LLVM 降低和打包策略留在各自的 crate。

## 构建原生归档

设置 `XIAO_LLVM_AR`、`XIAO_LLVM_NM` 为 LLVM 工具的路径，使用对应的 Rust 本机目标。以下命令从仓库根目录构建 Windows 归档。

```powershell
python -B -X utf8 tools/gates/b8-runtime-archives.py --target x86_64-pc-windows-msvc --output-dir core/rust/target/runtime-native
```

发布目录根部放核心归档，`http/` 放剔除共享对象后的 HTTP 静态库。CLI 开发树优先发现这套归档。指定 `XIAO_RUNTIME_LIBRARY` 时使用该核心库旁的 `http/`。`--fixture` 使用独立输出目录及 Cargo 目标目录，编入仅供测试的回环证书和监听确认。 [归档制作](../../../../tools/gates/b8-runtime-archives.py)
