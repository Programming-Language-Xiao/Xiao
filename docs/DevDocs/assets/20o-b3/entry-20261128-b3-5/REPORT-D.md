# B3-5D 日志教程、边界与平台

Windows 本机、Ubuntu WSL 和 macOS CI 各自通过 VM 与原生教程精确入口。Windows 十份必验产物达到产品级 COFF
`Complete`，Ubuntu WSL 的对应 ELF 产物也完成组件验证；macOS 本机无环境，CI `46223012853` attempt 1 的
`native-regression` 作业实际通过，三平台证据已归档。
`b3_5_started=true`、`b3_5_passed=false`，教程与 registry 状态为 `planned`。
[平台清单](logs/d/platforms.json)

## 受测身份与夹具

入口提交为 `be51d819600e97367b7e675a69b619dda54fa848`，Git tree 为
`9d5eb182067315882cdf0bf0efcf98f6bbe1b35b`。执行基线及本批工作区测试、夹具和工作流差异。
产品身份为生成器 28、归档索引 1.1、ABI 1.20、标准库接口 1。两平台均使用 Rust/Cargo 1.96.0 和独立任务目录。
平台运行后补齐模块登记中的教程测试和夹具路径。
[源码与锁文件复核](logs/d/source.json)

| 冻结输入 | 字节 | SHA-256 |
| --- | ---: | --- |
| `tutorial.xiao` | 264 | `d7ec578f5f0177355a04f054831a5d1aac1b7ab0c24757e05f494992eedf5a8b` |
| `tutorial.input.json` | 41 | `30cf24e7a51b3e75a7ccda7f6448818dcbd4acb0b84e939e9e7083eeb019f129` |
| `tutorial.stdout` | 103 | `267d7726181b9bd4d38d57e4edd26f853ba09ed8aa400db46b589b3c73c27146` |
| `stdlib.log` 别名源码 | 267 | `8e8097c106c0719b7cc568e6afc09c40c3dae0facc539a8f596dae6a02f01195` |

前三份从 B3-0E 候选按原字节迁入。两个精确入口各自复算四个摘要并检查 UTF-8、末尾 LF 和无 CR。
合成输入为 `wall_clock_unix_ms=946684800000`、单调钟 0 ns、能力 `0x22`。
[夹具回执](logs/d/fixtures.json) · [冻结表](../entry-20261124-b3-0e/tutorials.json)

| 平台 | 工具链 | Runtime 角色与实际绑定 |
| --- | --- | --- |
| Windows 11，`x86_64-pc-windows-msvc` | MSYS2 UCRT64 LLVM 22.1.2，MSVC link 14.51.36256.0 | B3-5C 的普通 release `0110ac28d86b484ed8a3814878093b49bf7be927ebdf98b32f36e15a57b280d3` 用于权限与运行控制。release 加 `test-failpoints` 的 `8a457d3af4bb25502dfdaa5717c8286d737533b2ff2c5471c44adf6f252115ea` 用于固定墙钟教程与配额。[路径及摘要](logs/d/windows/identity.json) · [Cargo 特性](logs/c/v28/runtime-features.json) |
| Ubuntu 26.04 WSL2，`x86_64-unknown-linux-gnu` | LLVM 21.1.8，GNU ld 2.46 | 从本批受测源码在独立目录构建普通 release 和 `test-failpoints` release。权限与运行控制链接前者，教程与配额链接后者。[路径及摘要](logs/d/ubuntu-wsl/identity.json) · [发布构建](logs/d/ubuntu-wsl/commands/runtime-release.json) · [固定构建](logs/d/ubuntu-wsl/commands/runtime-fixed.json) |
| macOS，`aarch64-apple-darwin` | CI 矩阵 `macos-15`，Rust 1.96.0，Homebrew LLVM 23.1.6 | 本机无 Darwin 运行环境；CI run `46223012853` attempt 1 的 `Native differential regression (macOS)` 实际通过，identity 与三份精确命令见 `logs/d/ci/macos/`。 |

## 精确入口

Cargo 目标为 `20o_b3_log_tutorial`。两端的两个精确入口各为 1 通过、0 失败、0 忽略。
VM 以 release 测试进程运行驱动及受控时钟，复验进程退出 0，stderr 为空。VM 和原生四件均验证
规范模块 `stdlib.log`，程序退出 0，两个导入的 stdout 各与 103 字节黄金逐字一致。
每份原生产物在 `TZ=UTC0` 和 `TZ=JST-9` 两组子进程环境复跑，每个平台八次 stderr 均为空。
Windows 另移除 `XIAO_FIXED_RUNTIME_LIBRARY`，由 `XIAO_RUNTIME_LIBRARY` 指向同一固定时钟档，原生精确入口仍通过。[回退复验](logs/d/windows/fallback/command.json)

| 平台 | `log_tutorial_matches_vm_golden` | `log_tutorial_matches_native_golden` |
| --- | --- | --- |
| Windows | [精确命令](logs/d/windows/exact-vm/command.json) · [VM 进程](logs/d/windows/vm-process/tutorial.json) | [精确命令](logs/d/windows/exact-native/command.json) · [实际链接](logs/d/windows/exact-native/clang.log) |
| Ubuntu WSL | [精确命令](logs/d/ubuntu-wsl/exact-vm/command.json) · [VM 进程](logs/d/ubuntu-wsl/vm-process/tutorial.json) | [精确命令](logs/d/ubuntu-wsl/exact-native/command.json) · [实际链接](logs/d/ubuntu-wsl/exact-native/clang.log) |
| macOS | [CI 精确命令](logs/d/ci/macos/log_tutorial_matches_vm_golden/command.json) · [VM 进程](logs/d/ci/macos/log_tutorial_matches_vm_golden/stdout.log) | [CI 精确命令](logs/d/ci/macos/log_tutorial_matches_native_golden/command.json) · [实际链接](logs/d/ci/macos/log_tutorial_matches_native_golden/clang.log) |

## Windows COFF 与 Linux ELF

原生用例经 `FrontendNativeDriver::build` 进入产品验证。本批归档逐件绑定真实二进制、LLVM IR、
实际 Clang 与链接器参数及 `verification.json`。Windows 的 map 由同一次 MSVC 链接生成，产品校验将
其摘要和 PE 摘要绑定。每件的声明组件与观察组件均为 `env, log, rc, value, weak`，未分类 Runtime
符号为空，并观察到 `xiao_runtime_log_write`。归档完成后逐件重读摘要。
[Windows 矩阵](logs/d/windows/matrix.json) · [Windows 原件](logs/d/windows/native-artifacts.tar.gz) ·
[Linux 矩阵](logs/d/ubuntu-wsl/matrix.json) · [Linux 原件](logs/d/ubuntu-wsl/native-artifacts.tar.gz)

| Windows 必验产物 | 掩码 | O0 | O3 | 进程结果 |
| --- | --- | --- | --- | --- |
| `std.log` 教程 | `0x22` | [回执](logs/d/windows/cases/std-o0/verification.json) | [回执](logs/d/windows/cases/std-o3/verification.json) | 退出 0，stdout 103 字节，stderr 为空 |
| `stdlib.log` 教程 | `0x22` | [回执](logs/d/windows/cases/stdlib-o0/verification.json) | [回执](logs/d/windows/cases/stdlib-o3/verification.json) | 退出 0，stdout 103 字节，stderr 为空 |
| 缺 `stdout` | `0x02` | [回执](logs/d/windows/cases/missing-2-o0/verification.json) | [回执](logs/d/windows/cases/missing-2-o3/verification.json) | 退出 3，`X06-RUNTIME-026`，stdout 为空 |
| 缺 `clock` | `0x20` | [回执](logs/d/windows/cases/missing-32-o0/verification.json) | [回执](logs/d/windows/cases/missing-32-o3/verification.json) | 退出 3，`X06-RUNTIME-026`，stdout 为空 |

双缺位 O0/O3 也随两个平台矩阵归档，均退出 3。两份 COFF 补充产物同样为 `Complete`。
Windows 的十份二进制及十份 map 的 SHA-256 分别互异。三平台 CI 产物另见 `logs/d/ci/`。
[Windows 权限入口](logs/d/windows/exact-capabilities/command.json) · [Linux 权限入口](logs/d/ubuntu-wsl/exact-capabilities/command.json)

## 边界覆盖

| 范围 | 实测与既有回执 |
| --- | --- |
| 级别、参数、目标与时钟 | D 批黄金覆盖位置及命名调用、INFO/ERROR、拒绝含 LF 的 WARN、stdout 与固定 UTC 时间戳。四级、空与多字节消息、无效参数/目标、定宽转换、墙钟回拨与分配失败沿 B 批。两组 `TZ` 设置下原生字节相同。[Runtime 专项](logs/b/runtime-log.log) |
| 权限、释放、归档 | 两端完成三种缺位 × O0/O3，核对 026、调用区间、零 stdout 和释放。VM 旧请求默认值、双缺位优先级、非法 UTF-8、TAC 和容器专项随本批 VM 复跑，仅日志归档以 `0x22` 拒绝单缺位。[Windows VM](logs/d/windows/commands/vm-log-boundaries.stdout.log) · [Linux VM](logs/d/ubuntu-wsl/commands/vm-log-boundaries.stdout.log) |
| 并发、刷新、限额 | 两端原生与 VM 复跑运行内共享限额、重复运行重置。Runtime 交付序、逐条刷新、短写和累计边界沿 B/C 实测。[Windows 原生](logs/d/windows/commands/native-log-boundaries.stdout.log) · [Linux 原生](logs/d/ubuntu-wsl/commands/native-log-boundaries.stdout.log) · [B 回执](REPORT-B.md) |
| 输出失败与 CLI 转发 | Windows、WSL 的独立 C 探针和受控真实管道见 C 批。D 批在 CLI 层回放已捕获 VM 输出形成成功协议结果，注入一次 EIO 时 CLI 以 `X11-CLI-001` 退出 70，EPIPE 对照退出 0。[EIO](logs/d/cli/EIO-retry.json) · [EPIPE](logs/d/cli/EPIPE-retry.json) · [C 回执](REPORT-C.md) |
| 取消、期限与 C ABI | 两端 O0/O3 复跑原生 001/002 和释放，VM 复跑取消优先。独立任务 027、10 秒操作期限、接纳/短写/刷新故障和 C ABI 状态码见 B/C。[VM 专项](logs/b/vm-log-final.log) · [Runtime ABI](logs/c/v28/runtime-special.stdout.log) |

## 失败、重试与工作区验证

- Windows 首轮三个精确命令均退出 0。权限测试编译提示未使用导入，移除后复跑。MSVC `link /?` 版本探测退出 1100，实际链接成功。[首轮提示](logs/d/windows/attempt-1/exact-capabilities/stderr.log) · [版本探测](logs/d/windows/commands/tool-link.json)
- WSL 首轮以非登录 shell 运行，找不到 `rustc`，退出 127。第二轮逐项通过，外层启动退出 1，且源码归档继承 Windows 的 CRLF 导出设置。第三轮显式导出 LF 并用 `exec` 移交给任务 shell，重新构建和执行。Windows 与第三轮 WSL 的两份 Cargo 锁字节一致。[首轮](logs/d/ubuntu-wsl/launches/attempt-1.json) · [第二轮](logs/d/ubuntu-wsl/launches/attempt-2.json) · [第三轮](logs/d/ubuntu-wsl/launches/attempt-3.json)
- CLI 探针首轮的协议握手漏声明 `arguments`，未到达转发阶段。补声明后 EIO/EPIPE 命中预期退出码。[首轮](logs/d/cli/EIO.json) · [复跑](logs/d/cli/EIO-retry.json)
- 文档门禁首轮拒绝回执中的目录链接，布局门禁首轮拒绝未登记的夹具目录。改用具体文件链接，在 `stdlib.log` 补登记测试路径，状态仍为 `planned`。[文档首轮](logs/d/gates/docs.json) · [布局首轮](logs/d/gates/layout.json)

登记更新后的工作区复跑命中 200 组，1,855 项通过、69 项忽略、26 项筛选排除，失败 0。Clippy 与格式检查退出 0。
门禁的原始 stdout、stderr 与命令回执同名保存在 `logs/d/gates/`。
[工作区测试](logs/d/gates/final/workspace-test.json) · [Clippy](logs/d/gates/final/workspace-clippy.json) · [格式](logs/d/gates/final/workspace-fmt.json) · [差异检查](logs/d/gates/git-diff-check-final.json)

文档与布局复跑退出 0。文档覆盖率为 12,515/13,885（90.13%），公共 API 为 6,268/6,268（100%）。
[文档复跑](logs/d/gates/docs-final.json) · [布局复跑](logs/d/gates/layout-final.json) · [覆盖率](logs/d/gates/coverage-final.stdout.log)

## 三平台 CI

- 维护工作流 run `46223012853` attempt 1：六个作业全部成功。
- workspace gates run `46223012802`：成功。
- 三个 `b3-5d-log-*` artifact 已归档到 `logs/d/ci/{windows,linux,macos}/`；
  macOS 的 VM、原生及权限精确入口均为 `exact_pass=true`、退出 0。
- 产物与运行清单：[maintenance run](logs/d/ci/run.json) · [workspace run](logs/d/ci/workspace-run.json)

## B3-5E 前置条件

B3-5D 的维护工作流以 Windows/Linux/macOS 三目标编译和执行 VM、原生教程精确入口及权限专项。
作业分别使用发布与固定 Runtime，上传的 tarball 按平台、run id 和 attempt 标识。
E 批复核上述 CI run/job/attempt 与 macOS 逐项结果，绑定普通 release VM 和 O0/O3 的三平台五批性能，
执行证据只读审计与自反例。性能使用关闭 `test-failpoints` 的发布 Runtime。
[维护工作流](../../../../../.github/workflows/maintenance-regression.yml) · [本地 tarball 检查](logs/d/archive/ci-tar-windows.json) · [B3-5 退出条件](../../../20o-b3-5-log-implementation-plan.md)
