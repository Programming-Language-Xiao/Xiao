# B8-3C HTTP Runtime 拆分回执

实施基线为 `dd8648d0`。Rust 的 `core/rust/Cargo.lock` 与 benchmark 锁文件记录了依赖归属迁移，外部包版本保持原锁定值。原生 ABI 为 1.25，生成器为 33，标准库接口和 TAC ABI 均为 1。 [冻结契约](../../../20o-b8-0-freeze.md) · [B8-3B 回执](../entry-20261208-b8-3b/README.md)

## 结构与符号

- `xiao-runtime` 持有核心值、引用计数、原生错误槽和请求上下文。它保留四个既有值标签，以通用的载荷协议和线程局部检查回调管理组件资源。B7 TLS 继续由核心提供。
- `xiao-runtime-http` 持有客户端、服务端、收帧与边界、c-ares DNS、VM 适配和 19 个 HTTP C ABI 入口。VM 通过 Rust crate 调用同一内核。
- Cargo 的中间 `staticlib` 包含 Rust 传递依赖。制作脚本以一次锁定发布构建为输入，从 HTTP 归档剔除共享对象和第二份 Rust 分配器。成品核心归档在输出目录根部，第二份归档位于 `http/`。校验覆盖归档成员交集、C ABI 定义次数、核心中的 HTTP 及 c-ares 符号引用，以及产品和夹具的独立构建身份。 [核心组件接口](../../../../../core/rust/crates/xiao-runtime/src/component_support.rs) · [HTTP 实现](../../../../../core/rust/crates/xiao-runtime-http/README.md) · [制作脚本](../../../../../tools/gates/b8-runtime-archives.py)

## 产品链接

| 可达调用 | 链接归档 | 条件系统库及证据 |
| --- | --- | --- |
| 纯静态标量 | 无 | LLVM 沿既有静态路径 |
| 核心值、B3 非 HTTP 宿主调用、B7 密码与 TLS | 核心 | Windows 的 Rust 系统库和既有 BCrypt/Advapi32 参数。普通产品的导入表排除 `WS2_32.dll` 和 `IPHLPAPI.dll` |
| 导入 HTTP 或存在未调用的 HTTP 函数 | 核心 | 未进入的 HTTP 调用在链接输入中消除，LLVM 降低文本仍保留原调用。核心链接在 HTTP 归档路径缺失时通过 |
| 可达的 HTTP 本地操作 | HTTP → 核心 | `client_open` 需要 HTTP 组件，原生元数据能力掩码为 0 |
| 可达的明文、HTTPS 或服务端操作 | HTTP → 核心 | Windows 追加 IP Helper 和 UCRT 链接参数，导入 WinSock 与 IP Helper。Darwin 追加 `-lresolv`。Linux 沿 Rust 系统库清单 |

Windows COFF 校验把最终映像与同一次链接的 map 摘要绑定，并核对 ABI 符号由对应组件对象提供。带 HTTP 的产物指纹额外绑定 HTTP 归档内容。便携载体沿既有依赖字段绑定分拆后的锁文件和清单，明文、TLS 及纯本地操作沿原能力闭包。 [链接参数](../../../../../core/rust/crates/xiao-codegen-llvm/src/toolchain.rs) · [COFF 校验](../../../../../core/rust/crates/xiao-codegen-llvm/src/artifact/coff_link.rs)

## 夹具与复跑

维护矩阵在 Windows MSVC x64、Linux GNU x64、macOS ARM64 分别制作两对归档。产品使用默认发布构建。夹具在独立 Cargo 目标目录打开 `b8-evidence`，核心启用配套测试 TLS 接口。`XIAO_RUNTIME_LIBRARY` 指向产品核心，`XIAO_B8_FIXTURE_LIBRARY` 指向夹具目录下的 HTTP 归档。TLS 客户端和服务端教程执行夹具映像，三例都检查产品映像。普通 HTTP 客户端与 C 探针直接执行产品映像。 [维护工作流](../../../../../.github/workflows/maintenance-regression.yml) · [原生门禁](../../../../../tools/gates/b8-native.py)

从仓库根目录使用同一宿主的 Cargo、Clang 和 LLVM 工具。为脚本提供 `XIAO_LLVM_AR`、`XIAO_LLVM_NM`、`XIAO_CLANG`、`XIAO_LLVM_AS` 和 `XIAO_LLC` 的路径。先运行 `b8-runtime-archives.py --target <target> --output-dir <product>`，再用新输出目录和 `--fixture` 制作夹具。调用 `b8-native.py` 时传入两目录内的 `cargo.stdout.log`，并使用新的 `--output-dir` 保存验证记录。

## 验收结果

| 检查 | Windows MSVC x64 | Linux GNU x64 |
| --- | --- | --- |
| 发布归档 | 核心 279 个 C ABI 符号，HTTP 归档 19 个，重复 0 | 核心 279 个 C ABI 符号，HTTP 归档 19 个，重复 0 |
| 组件选择 | 核心、未调用 HTTP、零能力 HTTP 三例通过。前两例的 PE 导入表均无 WinSock 和 IP Helper | 同三例通过，带 HTTP 的 ELF 符号来自第二归档 |
| B7 教程 | 5 份教程在 VM 及原生通过，20 个原生组合均无 HTTP 系统库 | 5 份教程在 VM 及原生通过，共 20 个原生组合 |
| B8 教程 | 12 个原生组合通过，产品映像均为 COFF `Complete` | 12 个原生组合通过，产品映像均为 ELF `Complete` |
| C ABI 探针 | 双库依次链接，客户端、服务端及缺授权用例退出 0，取消用例返回 ABI 状态 8 并退出 2 | 同 Windows |
| 工作区 | 本机复跑退出 101，唯一失败目标为 `20o_b3_carrier`；本轮未重跑 | 通过（CI 运行 48222380758 的 Linux 工作区默认测试作业） |

Windows `n0_a` 的 7 项显式原生测试通过。静态溢出样本只导入 `KERNEL32.dll`、`api-ms-win-core-synch-l1-2-0.dll` 和 `ntdll.dll`。`llvm-readobj --coff-imports` 同时核对了核心样本与 HTTP 产品的实际导入表。HTTP 产品映射将 `xiao_runtime_http_client_open` 指向 HTTP 对象，将 `xiao_runtime_env_run_native` 指向核心对象。

Clippy、fmt、docs、UseDocs、layout、文档覆盖率、benchmark 锁定编译、TypeScript 检查、CLI 工具链测试、工作流语法及 `git diff --check` 均通过。文档覆盖率为总体 90.59%、公共 API 100%。 [归档摘要、组件、产物和退出码](verification.json)

## 失败与重试

- Windows 首轮在 MSVC 环境中从 PATH 选到 MSYS2 CMake，进程报 `0xc0000139`。为复跑指定 Visual Studio 随附的 CMake，发布和夹具归档构建通过。
- Windows O0 的未调用 HTTP 用例先报 `1120`。最小 LLVM 复现确认 MSVC 会在裁剪前解析不可达的引用。链接输入消除该引用后，组件选择仍以入口可达性为准。
- 布局门禁要求在 A0 政策的 workspace 成员和源码所有者路径中登记新 crate。迁移后的文档链接和新 Rust 导出说明也已补齐，原门禁阈值随复跑继续生效。
- Windows 首轮两项 cmath 回放遇到临时目录同名。改用新临时目录后，两项均通过。
- `carrier_capabilities_and_run_control` 在 Windows 和 Linux 的两秒期限用例返回 `X09-DRIVER-002` 时，夹具目录中只有 `seed.txt`。Windows 单项复跑及 Linux 原生文件系统复跑仍缺少 `control.txt`。运行截止守卫随后放宽到 10 秒（`22b09558`），Linux 工作区默认测试于 CI 运行 48222380758 通过；Windows 本轮未重跑。 [B3 控制用例](../../../../../core/rust/crates/xiao-driver/tests/20o_b3_carrier/control_boundaries.rs)
- 拆分后测试二进制只剩三个用例，`b8_1_http_client` 收尾的进程额度快照与未持锁的 `b8_3b_http_abi` 并发：后者打开 client 与监听器的瞬间会被读到，Linux 工作区出现 `[1,0,0,0,1,3224]`，`b8_2_http_server` 随后因互斥锁中毒连带失败。尺寸探针确认 `3224` 正是服务端 `Shared` 的内存预留，根因是测试隔离而非产品泄漏。把锁提升到 crate 根，三个共用进程额度的测试统一串行，断言未放宽；WSL 带 `b8-evidence` 连跑 8 次与全量用例均通过（`2030c0c0`）。

## 未覆盖

macOS ARM64 由维护矩阵接线，三平台原生差分于 CI 运行 48222380758 通过；本机仍无执行记录。已有便携件若绑定拆分前的依赖摘要，仍按现有一致性校验处理。本次验证覆盖重新构建的归档、删源回放和能力预检。
