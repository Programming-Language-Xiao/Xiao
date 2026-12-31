# generator 35 ABI 1.26 原生基线差异审计

本审计针对提交 `7cf6c12fa441cb5f91a3b77d91bbc4d83708d21d` 的 generator 35 输出。四份 LLVM 文件在 Windows 和 Linux 使用各自固定 LLVM、同一 Runtime ABI 1.26 和默认 O0 选项重新捕获。文件长度和 SHA-256 写入 [manifest.json](manifest.json)。

## LLVM 与 identity

相对 entry-20261216 的 ABI 1.25 文件，四份新 LLVM 文件长度不变，每份只有 ABI 检查参数的一个字节从 `0x35` 变为 `0x36`。相对上一批 generator 34、ABI 1.26 的只读回拨结果，四份 LLVM 文件逐字节相同。generator 35 的必要变化只出现在 identity 的 generator 指纹和工具链指纹。

| 平台与文件 | 字节数 | ABI 1.25 → 新基线 | generator 34 ABI 1.26 → 新基线 |
| --- | ---: | --- | --- |
| Windows `scalar.ll` | 15,899 | 偏移 7,928，`25 → 26` | 字节相同 |
| Windows `table.ll` | 20,586 | 偏移 8,524，`25 → 26` | 字节相同 |
| Linux `scalar.ll` | 14,780 | 偏移 7,289，`25 → 26` | 字节相同 |
| Linux `table.ll` | 19,239 | 偏移 7,858，`25 → 26` | 字节相同 |

Windows 两个 identity 文件相同，生成器指纹从 `xiao-codegen-34-9906522771776a99` 变为 `xiao-codegen-35-1bec1111cb866038`，工具链指纹从 `xiao-fnv1a64-156ff0c8b8b72b5f` 变为 `xiao-fnv1a64-5ceb8aa480683540`。Linux 两个 identity 文件相同，生成器指纹从 `xiao-codegen-34-2f7a932abfe050e3` 变为 `xiao-codegen-35-5f1b521f6eaa56d4`，工具链指纹从 `xiao-fnv1a64-388ede4cfc607cbb` 变为 `xiao-fnv1a64-2a8b41bd2dd3129c`。第二行 native metadata 仍为 `None`。

## 固定工具链与 Runtime

| 平台 | 编译器与链接器 | Runtime 静态库 |
| --- | --- | --- |
| Windows | Rust 1.96.0，LLVM 23.1.7，MSVC 14.52.37032.0，Windows SDK 10.0.28000.0，CMake Ninja | `xiao_runtime.lib`，46,489,918 字节，SHA-256 `8a4d5890fc463c01a2612ad25d3ad76c29a2e934abc817dd7465d93b8de4fc3d` |
| Linux / WSL | Rust 1.96.0，LLVM 21.1.8，GNU ld 2.46，CMake Ninja，Ubuntu 26.04.1 LTS | `libxiao_runtime.a`，53,962,346 字节，SHA-256 `52485e911844f74cd4e27d4ccd5d03e4245570349a0b4d0082377c07cb314500` |

Runtime 由同一平台的 release 构建产生，捕获和比较分别固定使用该文件。Windows 首次使用 Visual Studio 默认 CMake 生成器时 c-ares 的 FileTracker 因路径过长失败，随后改用 Ninja 并将 target 缩短到 worktree 内的 `target/w35`，捕获成功。WSL 初次离线解析因 registry 缺少 `rusqlite` 失败，执行锁定的 `cargo fetch` 后继续，`Cargo.lock` 未改变。

## 产物回放

`native_default_off_baseline` 使用空白名单调用 `compare_artifact_bytes`。Windows 和 Linux 各两次回放均得到对象与可执行文件 `identical: true`，无 `unexpected_differences`。Windows 仅记录 COFF/PE 时间戳和固定临时路径归一化字段。Linux 没有归一化字段。两个用例每次都以退出码 `0` 运行，标量 stdout 为 `3\n`，表 stdout 为 `7\n`，stderr 为空。

四份冻结文件按清单校验 SHA-256，并保持 LF。旧 entry-20261215、entry-20261216 和 generator 34 证据未被写入或重生成。本目录中的捕获 harness 是新增文件，macOS 实机尚未在本 worktree 验证。
