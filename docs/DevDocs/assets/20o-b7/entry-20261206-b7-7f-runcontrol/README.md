# B7-7F 跨平台运行控制与熵等待顺序

本批以 `7b25320dd1ff1352f5dba3c52ed3f9d53c1c3686` 为基线，在本地工作树补验 B7-FINAL-03。Windows 与 WSL2 Linux 的新增证据已通过，macOS 待实跑。工作树文件身份、原始日志摘要和门禁退出码见 [evidence.json](evidence.json)。基线 CI 的三平台结果见 [最终复审](../entry-20261206-b7-final/README.md#运行控制与系统熵等待)。

## B7-FINAL-03 根控制竞争

每行分别用 `FrontendVmDriver::run` 执行真实 Xiao 程序的 `csprng.read(32)` 与 `tls.client("example.com", "", 5000)`。程序运行到密码内核后才呈现根信号。CSPRNG 已预留秘密槽、取熵槽和 32 字节保护预算。TLS 已暂存 ClientHello，并持有会话槽、取熵槽和保护预算。测试时钟由驱动器和 VM 共用，逐次核对信号状态，再恢复同一宿主调用。 [矩阵源码](../../../../../core/rust/crates/xiao-driver/src/b7_run_control_tests.rs)

| 到达顺序 | 第一个信号后的状态（取消、截止） | 恢复检查前 | 两个调用的驱动器结果 |
| --- | --- | --- | --- |
| 仅截止 | `false, true` | `false, true` | `X09-DRIVER-002` |
| 先取消，后截止 | `true, false` | `true, true` | `X09-DRIVER-001` |
| 先截止，后取消 | `false, true` | `true, true` | `X09-DRIVER-001` |

每格均核对 VM 本身已中断、无返回值、用户输出事件和丢弃事件均为 0，Secret 或 TLS 会话发布次数为 0。秘密槽、取熵槽、TLS 会话槽和保护字节在驱动器返回后均为 0。发布观测点在材料移交给句柄后，事件在驱动器覆盖 VM 结果前统计。每个程序的无中断对照各产生一个用户输出和一次句柄发布。 [Windows 矩阵](logs/windows/driver-root-control-matrix.log) · [Linux 矩阵](logs/linux/driver-root-control-matrix.log)

## B7-FINAL-03 同一次取熵调用的等待与返回

用例在宿主调用的前置检查通过后进入系统源门闩。当次 `csprng.read(32)` 持有 1 个秘密槽、1 个取熵槽和 32 字节保护预算。取消线程收到门闩信号后设置根取消，再放行门闩。原调用继续使用 `ring::rand::SystemRandom`，成功填满后立即在后置检查点交付中断。驱动器返回 `X09-DRIVER-001`，Secret 发布和用户输出均为 0，全部额度归零。 [系统源与后置检查观测点](../../../../../core/rust/crates/xiao-runtime/src/csprng/mod.rs) · [等待用例源码](../../../../../core/rust/crates/xiao-driver/src/b7_run_control_tests.rs)

| 平台 | 门闩等待（纳秒） | 系统源返回至后置检查记录（纳秒） | 日志 |
| --- | ---: | ---: | --- |
| Windows | 289,700 | 26,000 | [同一次调用](logs/windows/csprng-entropy-wait.log) |
| Linux（WSL2） | 380,740 | 64,762 | [同一次调用](logs/linux/csprng-entropy-wait.log) |

计时来自本机单调钟，包含测试记录开销。原始日志分别记录等待开始、取消已设置、门闩放行、系统源成功返回和后置检查中断。门闩和观测编入 `b7-evidence` 测试构建。正式构建使用宿主单调钟与原系统源，实际发布构建报告的 Runtime、VM、Driver 和 `xiao-core` 特性列表均为空。 [发布特性图及构建记录](logs/validation.log)

## 三平台回执

| 平台与目标 | 新增矩阵 | 同调用熵等待 | `b7-evidence` |
| --- | --- | --- | --- |
| Windows 11 · `x86_64-pc-windows-msvc` | 6 格通过 | 1 条通过 | 5 个步骤退出 0 · [门禁回执](logs/windows/evidence.json) |
| Ubuntu 26.04（WSL2）· `x86_64-unknown-linux-gnu` | 6 格通过 | 1 条通过 | 含 Linux fork 的 6 个步骤退出 0 · [门禁回执](logs/linux/evidence.json) |
| macOS · `aarch64-apple-darwin` | 待实跑 | 待实跑 | 已接入现有 `macos-15` 作业 · [维护回归工作流](../../../../../.github/workflows/maintenance-regression.yml) |

现有维护回归的三个平台都调用同一门禁脚本。新增入口串行运行，门禁要求精确筛选实际通过 1 条，并在执行前校验 Rust 宿主目标。基线 `47627727331` 的 macOS 工件仅覆盖此前的 TLS、CSPRNG 冻结用例及共享原生控制，仍可作为替代参考。当前作业从远端引用检出，本批本地改动的 macOS 结果待相同源码的 Apple Silicon 实机回执。 [门禁脚本](../../../../../tools/gates/b7-evidence.py) · [基线 macOS 原始工件索引](../entry-20261206-b7-final/review.json)

## 覆盖边界与复跑

公开的 `RunControl` 提供运行开始时计算的相对超时和独立取消令牌。精确控制内核内两个信号的到达点使用证据构建中的可控根时钟。操作系统熵 API 的实际阻塞时长及已进入内核调用时的抢占属于未覆盖项。替代证据是在原系统源阶段内用门闩锁定顺序，并实测该次系统源成功返回后紧邻检查点的中断。 [公开控制入口](../../../../../core/rust/crates/xiao-driver/src/run.rs) · [宿主调用检查点](../../../../../core/rust/crates/xiao-runtime/src/operation_control.rs)

在各目标对应宿主的仓库根用 Rust 1.96.0 复跑对应命令。

```text
python -B -X utf8 tools/gates/b7-evidence.py --target x86_64-pc-windows-msvc --output-dir target/b7-7f-runcontrol/gate-windows
python3 -B -X utf8 tools/gates/b7-evidence.py --target x86_64-unknown-linux-gnu --output-dir target/b7-7f-runcontrol/gate-linux
python3 -B -X utf8 tools/gates/b7-evidence.py --target aarch64-apple-darwin --output-dir target/b7-7f-runcontrol/gate-macos
```

## 通用验证

Linux 默认全量 workspace 退出 0，各测试载体和文档测试合计 210 组，2009 条通过，0 条失败，90 条按默认配置忽略。Windows workspace 和 B3 精确复跑均退出 101，既有 `20o_b3_carrier::carrier_capabilities_and_run_control` 的两秒截止在预期的 `control.txt` 提交前触发，驱动器返回 `X09-DRIVER-002`。该用例在 Linux 全量测试中通过。 [首次失败回执](logs/windows/b3-workspace-initial-deadline.json) · [复跑回执](logs/windows/b3-workspace-retry-deadline.json)

Windows 的默认及证据特性 Clippy、fmt、文档覆盖率（总体 90.38%，公共 API 100%）、docs、layout、发布构建和 `git diff --check` 均退出 0。锁文件、冻结文档、intrinsics、Runtime ABI 和标准库差异检查退出 0。临时索引包含本批新增文件，原工作树索引保留现状。 [通用验证日志](logs/validation.log)

批次以未提交的本地工作树及本目录回执交付。
