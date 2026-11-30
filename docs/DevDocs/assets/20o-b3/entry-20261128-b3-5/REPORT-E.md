# B3-5E 日志性能与本地证据

Windows 和 Ubuntu WSL 各完成 45 批正式采样，18 个组合均达到冻结阈值；macOS 由三平台维护回归完成同样采样并通过。
只读审计从原始记录重算结果。维护回归 `46334812493` 与工作区门禁 `46334812499` 均成功，三平台性能和审计回执齐备。
`b3_5_passed=true`，`stdlib.log` 的 registry 状态保持 `planned`。[本地审计](logs/e/audit.json) · [CI 回执](#ci-回执)

## 受测身份

两端使用同一检出。进入批次时的干净基线为 `c52c7631474ca8548cf3fe030206c354feebb0bb`，Git tree 为
`33dd8fb31d715b4bdb359eebe3a6280de07563b0`。受测源码为该基线及本批工作区采样、审计和 CI 差异。
各端归档中的 `source-before.json` 与 `source-after.json` 逐文件记录实际源码、三份 Cargo 锁、冻结夹具和工作流。
两端源码清单 SHA-256 同为 `c92171b54b0acbb69ac65e2bddcaee99e31348258e260fe3c91459f7b83d07ad`，采样前后
`source_unchanged=true`。产品身份为生成器 28、归档索引 1.1、ABI 1.20、标准库接口 1。
[Windows 完成回执](logs/e/windows/completion.json) · [Ubuntu WSL 完成回执](logs/e/ubuntu-wsl/completion.json)

| 本地平台 | 目标与工具 | VM 链接的 Runtime rlib SHA-256 | 原生 O0/O3 链接的 Runtime staticlib SHA-256 |
| --- | --- | --- | --- |
| Windows 11 | `x86_64-pc-windows-msvc`，Rust/Cargo 1.96.0、MSYS2 LLVM 22.1.2、MSVC link 14.51.36256.0 | `b11a38629664d5d81a35cee0c0bff0ee782d48d3adeb95fcd0a2de169260802c` | `81125d7e5ce10182bcaeecf5c789e6430bc663aece9b3d38a3470ccf97ebd509` |
| Ubuntu 26.04 WSL2 | `x86_64-unknown-linux-gnu`，Rust/Cargo 1.96.0、Ubuntu LLVM 22.1.2、GNU ld 2.46 | `6db7f8a6ebb46b8f0ad4b139fc5be654fb6e2cadacf407f52700b67e0d1116d3` | `e8b4278572bfa4c88c6ae792ce18724d612de87352fb041c7f8b256d5cfd8ef4` |

两种 Runtime 和 VM 二进制的 Cargo 编译事件均为普通 release，`features=[]`、`opt_level=3`。
VM 启动先断言 `test-failpoints` 关闭，审计再核对 rustc 的 `--extern xiao_runtime` 与实际链接命令。
原生 O0/O3 在每个规模使用同一发布静态库，六条实际链接命令均绑定归档的 Runtime 原件。
Windows 六件得到产品验证器的 COFF `Complete`，Ubuntu WSL 六件为 ELF `Complete`。声明组件与观察组件一致，
未分类 Runtime 符号为空。每件归档同时保留 LLVM IR、链接 map、实际 Clang 阶段和验证回执。
[Windows 身份](logs/e/windows/identity.json) · [Ubuntu WSL 身份](logs/e/ubuntu-wsl/identity.json) · [归档清单](logs/e/archive-manifest.json)

## 正式五批

每种后端在独立进程和工作目录各测 256、512、1,024 条 `log.write`，消息固定为 64 字节。
每个重复通过正常入口建立新运行视图。VM 在计时前准备日志模块，计时涵盖 VM 执行、捕获及逐条写出刷新。
原生计时从调用正常入口到返回，涵盖 Runtime 的实际输出交付和刷新。每个子进程将 stdout 重定向到独占文件，
stderr 保留采样协议和诊断。墙钟和计时均来自宿主。每条输出按 95 字节、UTC 毫秒格式和合成消息验证，原始时间戳随包保存。

每进程预热一次。单次达到 50 ms 即可收样，较短负载校准至 100 ms，单轮最多增长 16 倍、重复数最多
`2^24`。每批按末次校准时长除以重复数，每个组合取五批中位数。峰值为以进程当前驻留量为基线的高水位增量，
取五批最大值。Windows 使用工作集，Ubuntu WSL 使用 `VmRSS` 和 `VmHWM`。所有阈值使用未舍入的数值判定。
[冻结协议](../entry-20261123-b3-0c/contract-draft.md#资源与性能)

下表三项中位数按 256 / 512 / 1,024 条排列。翻倍比分别对应 512/256 和 1,024/512。

| 平台 | 后端 | 中位数（ms） | 最大驻留增量（MiB） | 翻倍比 |
| --- | --- | ---: | ---: | ---: |
| Windows | VM | 8.715 / 17.573 / 33.912 | 8.664 | 2.016 / 1.930 |
| Windows | 原生 O0 | 3.013 / 5.992 / 11.867 | 0.461 | 1.989 / 1.981 |
| Windows | 原生 O3 | 2.898 / 5.942 / 11.710 | 0.438 | 2.050 / 1.971 |
| Ubuntu WSL | VM | 4.042 / 7.748 / 14.964 | 13.348 | 1.917 / 1.931 |
| Ubuntu WSL | 原生 O0 | 1.291 / 2.569 / 5.115 | 1.047 | 1.989 / 1.991 |
| Ubuntu WSL | 原生 O3 | 1.292 / 2.540 / 5.126 | 1.023 | 1.966 / 2.018 |

冻结阈值为 VM ≤10 秒、原生每档 ≤2 秒、驻留增量 ≤64 MiB、翻倍比 ≤3。每端九个组合均达标。
两端采样和只读复跑退出 0。各端归档含 210 个文件，原始日志以归档内 `batches/<backend>-<规模>/<批次>/` 为索引。
[Windows 原件](logs/e/windows.tar.gz) · [Windows 汇总](logs/e/windows/performance.json) ·
[Ubuntu WSL 原件](logs/e/ubuntu-wsl.tar.gz) · [Ubuntu WSL 汇总](logs/e/ubuntu-wsl/performance.json)

## 只读审计与自反例

审计从 stdout 重数记录，从 stderr 协议重算末轮重复数、五批中位数、驻留增量和翻倍比。
同时重算文件摘要并核对 Cargo 发布身份、Clang 实际优化档、二进制和 map。既有 D 批的 CI run
`46223012853` attempt 1、三个作业及每平台 10 件原生教程和缺位原件也已复核。此次 E 批的 CI 回执见下节。
[原件审计](logs/e/audit.json) · [解包复跑](logs/e/archive-audit.json) · [D 批回执](REPORT-D.md)

`--self-test` 退出 0，逐例独立执行审计并观察到以下进程退出码。
[自反例](logs/e/attempts/self-test-formal2.stdout.json) · [退出码](logs/e/attempts/self-test-formal2.exit.txt)

| 注入变化 | 拒绝退出码 |
| --- | ---: |
| 缺 stdout 的用例返回成功 | 10 |
| 缺 clock 的用例返回成功 | 10 |
| 替换教程黄金 | 11 |
| 替换原生可执行文件 | 11 |
| 调换 O0/O3 | 12 |
| 重复原生产物并更新摘要 | 13 |
| 替换 map 并更新摘要 | 14 |
| 遗漏 CI 首次尝试 | 15 |
| 缺 macOS 却申报三平台齐全 | 16 |

## 首败与重试

- Windows 探针首轮的 VM 1,024 条用例触及事件容量，退出 1。提高采样接收器容量后，九组合探针均退出 0。
  [首败 stderr](logs/e/attempts/windows-probe1/failed-vm-1024/stderr.jsonl) · [复跑](logs/e/attempts/windows-probe3/sampling.json)
- 自反例首轮在冻结别名源码复算处退出 11，修正导入替换后九例按预期拒绝。Windows 只读复核首轮遇到工具路径大小写，
  随后遇到 serde 原始参数编码，分别退出 18 和 17。补齐实际工具链路径、按平台解码原始参数后复核退出 0。
  [别名首败](logs/e/attempts/self-test1.stderr.log) · [路径首败](logs/e/attempts/windows-probe2.audit.stderr.log) ·
  [参数首败](logs/e/attempts/windows-probe3.audit.stderr.log) · [探针复核](logs/e/attempts/windows-probe3.audit-retry.stdout.json)
- 两端的首轮正式样本均在阈值内，复盘发现 VM 延迟导入会将模块编译计入时长。最终运行在计时前预编译日志模块，
  两端顺序重跑五批。Windows 使用 PowerShell 7.6.10，WSL 使用独占 Linux 构建及运行根。
  [首轮审计](logs/e/attempts/audit-formal1.stdout.json) · [Windows 首轮原件](logs/e/attempts/windows-formal1.tar.gz) ·
  [WSL 首轮原件](logs/e/attempts/ubuntu-wsl-formal1.tar.gz) · [WSL 最终启动日志](logs/e/attempts/wsl-formal2.launch.stderr.log)
- Windows 工作区 Clippy 首轮因采样器的常量断言退出 101。将发布档检查移到入口分派前。
  [Clippy 首轮](logs/e/gates/clippy.stderr.log)
- CI 首轮 `46283447469` 的 Windows 性能步骤审计退出 18：cargo 在 MSYS 环境下把 `--extern` 值写成单引号形式，
  判据按无引号匹配漏判。判据改为容忍单引号、仍要求同一编译行出现该 extern；用该次 CI 产物与本地原件重算均通过。
  [首败日志](logs/e/ci/attempt1/windows-log-perf-failed.log)
- 同一提交的工作区门禁 `46283447593` 因四个原始样本压缩包尚未推上远端而报 `A0-DOCS-001` 链接缺失；
  补齐远端后 `46334812499` 通过。[首败日志](logs/e/ci/attempt1/workspace-docs-failed.log)
- 重复推送压缩包时远端返回 `HTTP 408` 和断连，最终按平台逐个提交推送成功，历史保留四个独立归档提交。
- 收口提交 `f1946911` 的工作区门禁 attempt 1 在 `22c_vm_concurrency::queued_task_cancel_never_runs_body_and_wait_is_027`
  失败：释放事件为 `[34, 36]`，该 transfer 的 `cleanup_order` 为 `[36, 34]`。本机连跑五次均通过，attempt 2 重跑通过，
  判定为 22C 既有测试的偶发误判，与本批改动无关，未在本批修改。[attempt 1 日志](logs/e/ci/attempt1/workspace-22c-flake.log)

## 本地门禁

Windows 通过 PowerShell 7.6.10 保留每条命令的工作目录、原始 stdout/stderr 和退出码。
工作区测试沿 D 批使用测试优化级别 1 和关闭调试信息的设置。

| 命令 | 结果与证据 |
| --- | --- |
| `cargo test --locked --workspace` | 0。200 组，1,855 项通过、0 失败、69 项忽略、26 项被筛选。[命令](logs/e/gates-final/test.json) · [测试日志](logs/e/gates-final/test.stdout.log) |
| `cargo clippy --workspace --all-targets -- -D warnings`、`cargo fmt --check` | 均为 0。[Clippy](logs/e/gates-final/clippy.json) · [格式](logs/e/gates-final/fmt.json) |
| docs、layout、coverage、`cmd /c git diff --check` | 均为 0。覆盖率 12,529/13,911（90.07%），公共 API 6,273/6,273（100%）。[文档](logs/e/gates-final/docs.json) · [布局](logs/e/gates-final/layout.json) · [覆盖率](logs/e/gates-final/coverage.stdout.log) · [差异检查](logs/e/gates-final/diff-check.json) |
| GitHub Actions 静态检查 | 0。[命令与退出码](logs/e/gates-final/workflow.json) |
| 复用采样组件后的 Windows env 预热探针 | 0，42 个组合通过。[原始 stdout](logs/e/env-probe.stdout.log) · [退出码](logs/e/env-probe.exit.txt) |

## CI 回执

维护回归 `46334812493` attempt 1 在 `160fbdcd` 上六个作业全部成功，三个原生作业各完成五批采样和单端审计，
产物名含平台、run id 和 attempt（`b3-5e-log-perf-<平台>-46334812493-1`）。工作区门禁 `46334812499`
成功，含审计自反例与文档链接检查。下面是从三端 CI 产物解包后本地重算审计的结果。
[维护运行](logs/e/ci/maintenance-run.json) · [工作区运行](logs/e/ci/workspace-run.json) ·
[Windows 日志](logs/e/ci/windows-maintenance.log) · [Linux 日志](logs/e/ci/linux-maintenance.log) ·
[macOS 日志](logs/e/ci/macos-maintenance.log)

| CI 平台 | VM 中位数（ms） | 原生 O0 中位数（ms） | 原生 O3 中位数（ms） | 最大驻留增量（MiB） | 最大翻倍比 |
| --- | ---: | ---: | ---: | ---: | ---: |
| Windows | 4.831 / 9.446 / 18.882 | 1.571 / 3.138 / 6.213 | 1.569 / 3.138 / 6.220 | 8.688 | 1.999 |
| Linux | 2.257 / 4.455 / 8.780 | 0.676 / 1.348 / 2.695 | 0.678 / 1.349 / 2.683 | 13.477 | 2.000 |
| macOS | 3.047 / 5.622 / 12.650 | 2.355 / 3.450 / 6.425 | 1.572 / 3.306 / 6.753 | 30.062 | 2.250 |

三端九组合均 `passed=true`，产品身份同为生成器 28、归档索引 1.1、ABI 1.20、标准库接口 1、能力掩码 `0x22`。
本地解包复核三端审计退出 0。证据按平台归档，各含 `ci.json`、`exits.json`、`audit.json`、`identity.json`、`performance.json`：
[Windows 身份](logs/e/ci/windows/identity.json) · [Windows 性能](logs/e/ci/windows/performance.json) ·
[Linux 身份](logs/e/ci/linux/identity.json) · [Linux 性能](logs/e/ci/linux/performance.json) ·
[macOS 身份](logs/e/ci/macos/identity.json) · [macOS 性能](logs/e/ci/macos/performance.json)
[维护工作流](../../../../../.github/workflows/maintenance-regression.yml) · [验收条件](../../../20o-b3-5-log-implementation-plan.md)
