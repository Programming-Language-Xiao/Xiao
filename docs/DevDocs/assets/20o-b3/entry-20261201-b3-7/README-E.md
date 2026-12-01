# 20O-B3-7E-FIX 四模块普通发布性能补证

本批固化 `time`、`args`、`cli`、`fs` 的 C 批性能入口。维护回归的 Windows MSVC、Linux GNU、macOS arm64 原生作业各执行 VM、原生 O0、原生 O3，并以 `b3-7f-perf-<平台>-<run>-<attempt>` 上传。采样、打包和上传分别执行，采样退出非零时仍封存已有原件。 [C 批回执](README-C.md) · [维护回归](../../../../../.github/workflows/maintenance-regression.yml)

## 工具与协议

`b3-module-performance.py` 按 C 批样例生成 51 份冻结负载。驱动使用生产前端、VM 和原生链接器。Cargo 事件绑定普通 release Runtime 的 VM rlib 和原生静态库，入口断言 `test-failpoints` 关闭，记录源码和库的前后摘要。原生 O0/O3 均要求产品验证为 `Complete`，Windows 额外核对 COFF 映像与同一次链接的 map。 [采样入口](../../../../../tools/gates/b3-module-performance.py) · [Rust 驱动](../../../../../core/rust/crates/xiao-driver/src/bin/b3_module_performance.rs)

每个组合运行五个独立进程，各占一个工作目录。预热一次，校准目标 100 ms，单次达到 50 ms 时可直接采用，单轮重复至多增长 16 倍，重复上限为 `2^24`。按末轮秒数除以重复数取五批中位数，驻留增量用同一进程的高水位减基线。取钟和格式化的计时窗口覆盖整份负载，`args`、`cli`、`fs` 使用操作内部窗口。真实 sleep 每进程各预热和正式等待一次，两次均核对不早于期限，并记录正式样本唤醒延迟。普通负载按未舍入结果判定 VM ≤10 s、原生 ≤2 s、驻留增量 ≤64 MiB、适用翻倍比 ≤3。 [C 批协议和原件](README-C.md#普通发布性能) · [B3-4E 五批协议](../entry-20261127-b3-4/REPORT-1D-RERUN.md)

```text
python -B -X utf8 tools/gates/b3-module-performance.py --self-test
python -B -X utf8 tools/gates/b3-module-performance.py --target aarch64-apple-darwin --output-dir <新采样目录>
python -B -X utf8 tools/gates/b3-module-performance.py --audit <采样目录>
```

本机复跑按实际宿主指定目标，重复 `--module` 可选模块。工具记录命令、stdout、stderr、退出码、五批样本、原生产物回执和阈值复算。CI 另记运行号、作业号、尝试号及提交。

## 本机五批与 C 批对照

本机以 `c93d3cef` 为基线，Windows 用 MSVC，Ubuntu WSL 使用 Linux 文件系统内展开的同一基线。Rust 为 1.96.0，LLVM 为 22.1.2，两端的六个测量改动文件摘要一致。两端各 153 个组合、765 批通过，采样和离线复算均退出 0。组合键 `case/size/backend` 与 C 一致，51 份负载与 C 原件逐字一致。下表的中位数是各模块、各后端的组合最大值，按 VM / O0 / O3 排列，单位 ms。驻留和翻倍比均为本批最大值。 [逐组合对照与原件索引](logs/e/local-performance.json)

| 平台 | 模块 | 通过组合 | 样本 | C 最大中位数 | 本批最大中位数 | 驻留 MiB | 翻倍比 |
| --- | --- | ---: | ---: | --- | --- | ---: | ---: |
| Windows | `time` | 63/63 | 315 | 783.591 / 54.574 / 50.236 | 610.755 / 50.785 / 51.149 | 6.938 | 2.308 |
| Windows | `args` | 21/21 | 105 | 1.466 / 0.462 / 0.454 | 1.447 / 0.480 / 0.492 | 7.996 | 2.623 |
| Windows | `cli` | 39/39 | 195 | 866.216 / 121.513 / 120.223 | 870.990 / 115.387 / 112.700 | 7.941 | 2.103 |
| Windows | `fs` | 30/30 | 150 | 8.096 / 7.672 / 9.605 | 6.807 / 6.184 / 6.598 | 8.805 | 1.981 |
| Ubuntu WSL | `time` | 63/63 | 315 | 527.959 / 37.178 / 35.241 | 348.623 / 35.073 / 33.478 | 2.645 | 2.101 |
| Ubuntu WSL | `args` | 21/21 | 105 | 0.968 / 0.201 / 0.199 | 0.811 / 0.194 / 0.194 | 3.688 | 1.973 |
| Ubuntu WSL | `cli` | 39/39 | 195 | 302.613 / 97.676 / 86.743 | 261.539 / 71.854 / 70.942 | 3.750 | 2.114 |
| Ubuntu WSL | `fs` | 30/30 | 150 | 6.105 / 6.223 / 6.490 | 6.727 / 6.264 / 6.234 | 16.992 | 2.868 |

两端的 `time` VM 最大值都从 C 的 16,384 次 UTC 毫秒取钟变为本批的 16,384 次纳秒格式化。WSL 的 `fs.rename` 原生 O0 是逐项相对升幅最大的组合，从 8.180 µs 到 15.648 µs。表内保留实测差异，逐项中位数和倍数按同一组合键对照。两轮采用相同的计时窗口和判据。 [C 正式数据](performance.json) · [本批对照](logs/e/local-performance.json)

## 三平台维护回归与收口判定

远端 `codex/b1-imp-seven-libraries` 仍指向 `c93d3cef`，本批采样步骤待调度中枢发布后才可运行。三平台新作业的运行号、作业号和尝试号均空缺。macOS arm64 仍缺 `time` 315 批、`args` 105 批、`cli` 195 批及 `fs` 150 批。 [上次维护回归](https://github.com/Programming-Language-Xiao/Xiao/actions/runs/46510958596/attempts/2) · [性能索引](performance.json)

对 C/D 正式数据复算为 459 个达标组合、2,295 批通过、765 批缺证。本批本机复跑收入上述逐组合对照。收口仍为受限，六模块 registry 升级资格待三平台证据齐备后复核。 [最终矩阵](closeout.json)

D 批的 `audit-d.py --verify` 绑定原工作流、矩阵和守卫运行身份，复跑限制见 D 回执。本批样本使用上方 `--audit` 从原始流复算。 [D 批审计入口](README-D.md)

## 失败与重试

- Windows 第 1 次的 Rust 参数分派构建退出 101。修复切片匹配后进入实际采样。 [首次构建原件](logs/e/windows-1-build-failed.zip)
- Windows 第 2 次保留了 765 批原始流，汇总时原生回执的文件名为平台结构，路径拼接失败，入口退出 1。该轮原始流另显示 `args.argv` 原生 O3 的 1,024/512 翻倍比为 3.051。
- Windows 第 3 次用字符串文件名输出回执并完整复跑 153 个组合。采样与离线复算均退出 0，`args.argv` 原生 O3 的 1,024/512 翻倍比为 2.437。
- Ubuntu WSL 首次采样和离线复算均退出 0。两端的完整样本、原生产物及 Windows 前两轮原始记录均有目录或归档摘要。 [原件索引](logs/e/local-performance.json)
- WSL 工作区测试首轮因 `cache_list_returns_structured_result` 退出 101，精确入口复跑为 1/0/0。第二轮使用独立的 `XIAO_HOME` 和单线程，五个载体子进程退出 0，子进程的输出插入测试名与 `ok` 之间，外层断言退出 101。第三轮保留独立缓存并恢复仓库默认并行度，全量测试退出 0。 [各轮测试原件](logs/e/workspace-gates.zip)

## 验证

Windows 工作区 1,863 通过、0 失败、70 忽略。Ubuntu WSL 工作区 1,864 通过、0 失败、72 忽略。工作区测试、Clippy、格式、文档、布局、UseDocs、工作流静态检查、Git 差异检查、工具帮助及自检的退出码均为 0。覆盖率为 12,717/14,129（90.01%），公共 API 为 6,289/6,289（100%）。解包 WSL 原件并在 Windows 离线复算也退出 0。 [命令与退出码索引](logs/e/local-performance.json) · [原始日志](logs/e/workspace-gates.zip)
