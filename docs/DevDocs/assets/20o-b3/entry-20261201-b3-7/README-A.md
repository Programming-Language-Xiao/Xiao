# B3-7A 六模块教程回执

六份 UseDocs 草稿仍为 `planned`。每页的完整 Xiao 代码块和输出块均与 B3-0E 冻结夹具逐字节一致，使用 UTF-8、LF 和末尾换行。测试从页面提取源码执行，第二条导入只替换第一条模块导入，并对照冻结摘要。两条路径均核对 `stdlib.<module>` 身份、退出 0 和完整 stdout。VM 核对无未处理诊断，原生核对 stderr 为空。工作树基于 `f634e819b0b18f92fe9451b227ad2e70a0cd5138`，基线 tree 为 `9d9b160fcdc9bff9561207b524c8a05dd47f75f7`。产品身份为 ABI 1.20、生成器 28、归档索引 1.1、标准库接口 1。[受测身份](source.json) · [规划](../../../20o-b3-7-closeout-plan.md) · [冻结清单](../entry-20261124-b3-0e/tutorials.json)

## 教程矩阵

| 草稿 | 黄金字节 | 能力 | Windows 本机 | Ubuntu WSL2 | macOS |
| --- | ---: | --- | --- | --- | --- |
| [time](../../../../UseDocs/library/time.md) | 80 | `0x22` | VM 2，COFF 4 | VM 2，ELF 4 | CI 见下 |
| [args](../../../../UseDocs/library/args.md) | 54 | `0x24` | VM 2，COFF 4 | VM 2，ELF 4 | CI 见下 |
| [cli](../../../../UseDocs/library/cli.md) | 58 | `0x20` | VM 2，COFF 4 | VM 2，ELF 4 | CI 见下 |
| [fs](../../../../UseDocs/library/fs.md) | 32 | `0x21` | VM 2，COFF 4 | VM 2，ELF 4 | CI 见下 |
| [env](../../../../UseDocs/library/env.md) | 55 | `0xA0` | VM 2，COFF 4 | VM 2，ELF 4 | CI 见下 |
| [log](../../../../UseDocs/library/log.md) | 103 | `0x22` | VM 2，COFF 4 | VM 2，ELF 4 | CI 见下 |

Windows `x86_64-pc-windows-msvc` 和 Ubuntu WSL2 `x86_64-unknown-linux-gnu` 各执行六条 VM 和六条原生 Cargo 命令。每条命令恰好命中一项，结果为 1 passed、0 failed、0 ignored。每模块的两次 VM 执行覆盖两种导入，四份原生产物覆盖两种导入 × O0/O3。`time` 额外运行两份时钟和权限边界产物，`log` 每份产物额外在 `TZ=JST-9` 下运行一次。上述附加执行单独计数。[逐模块入口及计数](tutorials.json)

- `args` 原生从启动命令的程序路径预先派生 `program=` 首行。其余字节和 VM 的完整输出使用同一冻结黄金。逐条保存启动路径、预期 stdout 和实测 stdout。
- `fs` 为两种后端独立准备空 `demo`，退出后复查目录为空。`env` 通过受控快照入口注入冻结环境，归档原生 stdin。
- `time` 与 `log` 链接启用 `test-failpoints` 的固定时钟 Runtime，其余教程链接普通 release Runtime。`time` 与 `log` 的 `X06-RUNTIME-012`、`fs` 的 `FS_EXISTS` 经示例捕获并打印，由两种后端逐字核对。
- 两个平台复跑旧的 `both_import_paths_match_the_vm_tutorials`、`native::args_cli_matches_native_goldens_and_boundaries`、`native::fs_tutorial_matches_native_golden`，各入口均通过一项。旧 args/cli 和 fs 原生入口分别读取历史生成器 23 和 24 原件，来源及摘要保存在日志包。`time`、`env`、`log` 继续使用原有精确名。新 fs 原生顶层测试和旧嵌套测试各自保留。[原始日志](logs.zip)

## 三平台 CI 与产物

维护回归已给 Linux 默认作业接入 VM 入口，给 Windows、Linux、macOS 三个原生作业接入 VM 与受控原生入口。上传名包含运行号和尝试号，部分失败的证据也会上传。该候选提交后由维护回归 `46505535099` 取证；首次运行被并发取消，`46510958596` attempt 2 六作业全部成功，macOS 的 VM 与受控原生入口随该 attempt 回执。Windows 和 Linux 数据分别来自本机与 WSL2。macOS `aarch64-apple-darwin` 的六条 VM、六条原生精确入口及 Mach-O 原件待运行，记录中保留空值。历史 Mach-O 回执绑定其原作业。[工作流](../../../../../.github/workflows/maintenance-regression.yml) · [CI 身份与缺项](ci.json) · [B3-6 历史回执](../entry-20261130-b3-6/README-E.md)

Windows 的 24 份教程和 2 份时钟边界产物均由产品构建的 `verify_artifact_with_link_evidence` 返回 COFF `Complete`。每件 PE 及同次链接 map 的 SHA-256 均与产品回执一致。Linux 对应的 26 份 ELF 也为 `Complete`。两端逐件保存映像、LLVM IR、源码、运行输入及输出、实际 Clang 链接命令和产品验证回执。回执记录目标、能力、档位、工具链指纹、Runtime 摘要、声明与观察组件，未分类 Runtime 符号均为空。两个 Runtime 的静态库、Cargo 构建事件和 SHA-256 同时归档。[Windows 原件](windows-native.zip) · [Linux 原件](linux-native.zip) · [构建与执行日志](logs.zip)

## 失败与重试

| 轮次 | 实际结果 |
| --- | --- |
| `first-probe` | Windows 和 WSL 的 Cargo 各退出 101。测试曾从 VM 诊断事件取已捕获错误，`time`、`fs`、`log` 因事件为空失败。复跑从标准输出核对这些由示例打印的错误码。 |
| `exact-attempt-1` | 两端 VM、原生和 Runtime 命令退出 0。日志测试有一条未使用辅助函数的编译提示。 |
| `exact-attempt-2` | 两端各阶段退出 0。日志测试从实际启动的 `Command` 记录参数与环境，并保留该次回执。 |
| `exact-attempt-3` | Windows 六条原生 Cargo 命令均退出 0，采集器退出 1。实际链接命令指向临时 map，产品验证后将同一份 map 保存到映像旁。Linux 各阶段退出 0。 |
| `exact-attempt-4` | 两端各阶段退出 0。逐件核对同次链接命令及 Runtime，Windows 额外记录临时 map 参数和产品验证器绑定的 map 摘要。 |

原始 stdout、stderr、退出码和每次的命令保存在各平台的同名目录内。Windows 实机运行六个页面的 `xiao run` 命令均退出 0，stdout 与预期相符，`log` 使用了实际的 UTC 时间。CLI 会在 stderr 输出运行摘要，`time`、`fs`、`log` 另有生命周期检查提示。首轮额外探针因将 CLI 的摘要计为失败而保留实测记录。[原始日志](logs.zip)

## 工作区门禁

Windows PowerShell 中的完整 Rust 工作区测试退出 0，203 组共 1,863 项通过、0 项失败、70 项忽略、26 项筛选排除。Clippy（含三种受控原生特性）、fmt、docs、layout、UseDocs、coverage、工作流语法、B1 守卫、TypeScript 类型检查、Bun 测试、冻结路径检查与 `git diff --check` 均退出 0。Coverage 保留既有文档覆盖警告。原始日志与每条命令的退出码按尝试归档。[工作区门禁](workspace-gates.zip)

## 复跑

从仓库根执行。Windows 用 PowerShell 并加载 MSVC 开发工具环境，LLVM 工具路径由作业提供。默认 Runtime 构建目录与维护回归一致，独立本机目录可通过 `--release-target-dir` 和 `--fixed-target-dir` 指定。原生测试要求设置 `XIAO_CLANG`、`XIAO_LLVM_AS`、`XIAO_LLC`、`XIAO_RUNTIME_LIBRARY` 和 `XIAO_FIXED_RUNTIME_LIBRARY`。

```powershell
python -B -X utf8 tools/gates/b3-tutorials.py runtime --target <target> --output-dir <new-attempt>/runtime
python -B -X utf8 tools/gates/b3-tutorials.py vm --target <target> --output-dir <new-attempt>/vm
python -B -X utf8 tools/gates/b3-tutorials.py native --target <target> --output-dir <new-attempt>/native
```

## CI 回执

维护回归 `46510958596` attempt 2（提交 `07b6502f`）六个作业全部成功。三平台原生作业各自执行六模块 VM 入口与受控原生入口，Windows 产物继续由产品验证器逐件返回 COFF `Complete`，macOS 的 VM 与原生输出随该 attempt 复核。attempt 1 的 macOS 作业 15 分钟被取消，原始记录保留，重跑未覆盖。
