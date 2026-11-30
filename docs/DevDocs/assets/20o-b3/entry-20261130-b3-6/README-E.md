# 20O-B3-6E 并发值、B1 与收口回执

## 中枢裁定

补齐 macOS 并发入口、三平台原生原件与 VM 侧组合对照后，中枢按必测项裁定 `b3_6_passed=true`，并保留三项受限交接：源码 VM 与 `.xiaoc` 的能力预检时机（B3-4/B3-5 已验收的分区语义）、动态间接调用绑定（语言批）、含并发程序的六模块原生同源对照（原生后端既有边界）。受限项均有独立证据与复现，不计作通过项，也不构成 B3-6 必测项失败。

B3-6E 首次按受限交接登记 `b3_6_passed=false`，补证后由中枢改判。新增并发精确入口在 Windows、Linux 与 CI 的 macOS 均退出 0，各为 **1 通过、0 失败、0 忽略**。macOS arm64 的证据来自维护回归 `46419904872` 第 1 次尝试，覆盖该提交已有的载体入口、原生 O0/O3 和 B1 精确探针。新增并发入口的 macOS 证据待补。[Windows 原件](logs/e/windows/carrier-e.stdout.log) · [Linux 原件](logs/e/linux/carrier-e.stdout.log) · [维护回归](https://github.com/Programming-Language-Xiao/Xiao/actions/runs/46419904872/attempts/1)

实施基线是 `c5a87f282ff535ad7027e4db7bee653bb6098800`，tree 为 `c4707f0f0cc89130ae9afced4443bf5bbb75542f`。CI 提交 `dad64111eb8072477a1a52da7bf1fde51833124a` 的 tree 为 `f33b4d26c6086ab6013cb9be43a41c5e157fc64a`。两提交间的差异为 C 批回执文字。工作树候选的产品身份为生成器 **28**、归档索引 **1.1**、Runtime ABI **1.20**、标准库接口 **1**。测试源码的 SHA-256 由审计重算。Windows 通过 PowerShell 7 执行，Linux 使用 Ubuntu 26.04 WSL 并在 Linux 本地文件系统运行隔离子进程，两端均用 Rust 1.96.0。[Windows 工具和 Runtime 摘要](logs/e/windows/tools.stdout.log) · [Linux 工具和 Runtime 摘要](logs/e/linux/tools.stdout.log) · [C 批生成差分](README-C.md#生成差分与建议)

## 并发值矩阵

两条公开导入各运行两次独立的驱动请求，每次顺次执行 `spawn/join` 和 `submit/wait`。父任务发送标量、字符串和递归元组，子任务回传包含下表六模块安全值的递归元组。两次请求使用不同的 argv、env、文件大小和受控起始时钟。[精确入口](../../../../../core/rust/crates/xiao-driver/tests/20o_b3_carrier.rs) · [用例](../../../../../core/rust/crates/xiao-driver/tests/20o_b3_carrier/concurrency.rs) · [Windows 值和事件原件](logs/e/values/windows.zip) · [Linux 值和事件原件](logs/e/values/linux.zip)

| 模块 | 两条并发路径的正向证据 | 原形边界 |
| --- | --- | --- |
| time | UTC 毫秒和格式化 `str` 往返。父任务见到单调钟从 13 或 31 ns 起步，每个子任务推进 7 ns | 标量、`str` 和安全元组按冻结契约传递 |
| args | 程序名 `str` 往返，两个子任务读取本次运行的 argv 与父任务同一快照 | `argv` 的 `[str]` 实参和返回均拒绝 |
| cli | 从首个 `--` 分组的头组取 `str` 回传，尾组非 ASCII 值在子任务校对 | `split_terminator` 的 `[[str]]` 实参和返回均拒绝 |
| fs | 读取 `metadata["size"]`，两次请求分别回传 `4` 和 `5` | `list_dir` 的 `[str]`、`metadata` 的 `dict<str,int>` 实参和返回均拒绝 |
| env | 子任务读到父任务快照，回传 `unset` 的 `true`，父任务随后读取空视图。父任务重新写入的值对下一子任务可见 | `get` 的 `[value]` 和 `[]` 实参和返回均拒绝 |
| log | 子任务将 `write` 的 `none` 回传。每次运行父任务写 1,022 条，两个子任务各写 1 条，第 1,025 次写入触发 `LOG_LIMIT_EXCEEDED` | 固定时间戳与日志流逐行对账。子 VM 的 `print` 事件在等待时刷新，允许与运行日志流交错 |

每端 24 个容器实参以 `X03-TYPE-030` 在前端拒绝，24 个容器返回在子任务已产生值后以 `X06-RUNTIME-029` 拒绝，12 个可变容器构造 `shared_mut` 以 `X03-TYPE-030` 拒绝。普通句柄实参保持 `X03-TYPE-031`，跨 Runtime `shared_mut<int>` 实参保持 `X06-LIFETIME-008`，子任务跨 Runtime 返回 `shared_mut<int>` 保持 `X06-RUNTIME-031`。[22A-FIX 冻结类型表](../../../22a-fix-concurrency-freeze.md) · [22D 差分](../../../22d-llvm-concurrency-differential.md)

两种导入的排队取消均有一槽阻塞任务。待测任务体执行 0 次，`wait` 保持 `X06-RUNTIME-027`，三份参数副本依 TAC 的 `cleanup_order` 各释放一次，观测为 `33 → 29 → 25`。值原件包含当次 TAC 计划和完整 VM 事件。22C 既有回归同时验证 16 MiB 超限后的部分回滚、启动失败回滚和排队取消。[Windows 22C](logs/e/windows/22c.stdout.log) · [Linux 22C](logs/e/linux/22c.stdout.log)

## B1 对账

当期 Windows 契约目标 **9/9**，日志标记 `entries=20/20`。审计从固定 Git 对象独立提取 `CALL_CONTRACTS` 和 `PRODUCTS`，逐条核对无缺口、无重复。两种公开导入均由契约测试覆盖。[契约命令](logs/e/windows/b1-contract.json) · [Cargo 原始输出](logs/e/windows/b1-contract.stdout.log)

| 编号 | 模块 | 逐条通过的产品入口 |
| --- | --- | --- |
| 01–06 | math | `abs`、`min`、`max`、`clamp`、`gcd`、`pow` |
| 07–09 | statistics | `sum`、`min`、`max` |
| 10–12 | fmt | `pad_left`、`pad_right`、`format_int` |
| 13–14 | hex | `encode`、`decode` |
| 15–16 | base64 | `encode`、`decode` |
| 17–18 | url | `encode_component`、`decode_component` |
| 19–20 | csv | `parse_record`、`format_record` |

当期资源目标 **18/18**，以下测试各出现一次 `ok`。第 10 项包含转义码点间的 UTF-8 状态复位。[资源命令](logs/e/windows/b1-resources.json) · [Cargo 原始输出](logs/e/windows/b1-resources.stdout.log)

1. `fmt_checks_both_radix_bounds_and_padding_argument_domains`
2. `hex_accepts_the_frozen_maximum_input_and_output`
3. `base64_standard_accepts_the_frozen_maximum`
4. `base64_url_safe_accepts_the_frozen_maximum`
5. `base64_checks_actual_decoded_size_after_the_last_quartet`
6. `url_encoding_reaches_the_ascii_output_budget`
7. `url_encoding_reaches_the_unicode_output_budget`
8. `url_decoding_reaches_the_ascii_result_budget`
9. `url_decoding_reaches_the_unicode_result_budget`
10. `url_decoding_resets_utf8_state_between_escaped_codepoints`
11. `url_limits_and_mixed_error_order_are_streamed`
12. `csv_accepts_the_maximum_ascii_record`
13. `csv_accepts_the_maximum_quoted_record`
14. `csv_accepts_the_maximum_multiline_record`
15. `csv_accepts_the_maximum_unicode_record`
16. `csv_accepts_the_maximum_field_count`
17. `csv_rejects_every_format_budget_dimension`
18. `csv_parse_budget_and_syntax_priority_is_positional`

`b1_capabilities_have_vm_golden_outputs` 和 `b1_capabilities_match_native_golden_outputs` 共用七库清单和 `aliases`、`string-index`。维护回归的四条精确路径各为 **1/0/0**，原生的九个样例每档各一次。工作树上的 Windows 和 Linux 又各复跑 VM 与原生探针，各为 **1/0/0**。[Windows VM](logs/e/windows/b1-vm.stdout.log) · [Windows 原生](logs/e/windows/b1-native.stdout.log) · [Linux VM](logs/e/linux/b1-vm.stdout.log) · [Linux 原生](logs/e/linux/b1-native.stdout.log)

守卫从同次 CI 原始 ZIP 取四条真实 Cargo 输出，剥离 Actions 时间戳和 ANSI 控制序列，按当前工作流提取四段判断。每条 `actual` 接纳，其余只改汇总或 Cargo 退出码，结果为 **4 个实测接纳、24 个派生拒绝**。Windows 的两种 Cargo 失败透传退出 101，其他拒绝为 1。每例记录来源、派生输入、工作流片段摘要、退出码和拒绝原因。[四路逐例记录](logs/e/b1-guards.json) · [同次 CI 原始日志](logs/e/ci/actions.zip)

| 路径 | 接纳，退出 0 | `zero`，`two`，`ignored` | `failed`，`failed-exit` | `duplicate` |
| --- | --- | --- | --- | --- |
| Linux 默认 VM | 01 | 02–04 各 1 | 05–06 各 1 | 07 为 1 |
| Windows 原生 | 08 | 09–11 各 1 | 12–13 各 101 | 14 为 1 |
| Linux 原生 | 15 | 16–18 各 1 | 19–20 各 1 | 21 为 1 |
| macOS 原生 | 22 | 23–25 各 1 | 26–27 各 1 | 28 为 1 |

F10 的 721 条沿用产品 `44dc9d6e`、工具 `df27ca75`、运行 `41464439400` 第 2 次尝试的历史证据。维护回归与本地回归都按当期非 F10 路径执行。[历史身份与报告](../../20o-b1-imp/rem-identity-final-41464439400/README.md) · [B1 收口](../../../20o-b1-closeout.md)

## 三平台回执

维护回归 `46419904872` 第 1 次尝试触发于 `dad64111` 的 push。六作业的元数据与当次原始日志包均已封存，所有作业结论为成功。[运行原件](logs/e/ci/run.json) · [作业原件](logs/e/ci/jobs.json) · [Actions 原始日志包](logs/e/ci/actions.zip)

| 作业 | ID | 尝试 | 结论 |
| --- | --- | --- | --- |
| 确定性解析与产物安全回归 | [141852144781](https://github.com/Programming-Language-Xiao/Xiao/actions/runs/46419904872/job/141852144781) | 1 | 成功 |
| 确定性产物大小回归 | [141852145216](https://github.com/Programming-Language-Xiao/Xiao/actions/runs/46419904872/job/141852145216) | 1 | 成功 |
| Windows 原生差分 | [141852145237](https://github.com/Programming-Language-Xiao/Xiao/actions/runs/46419904872/job/141852145237) | 1 | 成功 |
| Linux 默认工作区 | [141852145374](https://github.com/Programming-Language-Xiao/Xiao/actions/runs/46419904872/job/141852145374) | 1 | 成功 |
| Linux 原生差分 | [141852145473](https://github.com/Programming-Language-Xiao/Xiao/actions/runs/46419904872/job/141852145473) | 1 | 成功 |
| macOS 原生差分 | [141852145581](https://github.com/Programming-Language-Xiao/Xiao/actions/runs/46419904872/job/141852145581) | 1 | 成功 |

三端的原生门禁日志各有 A/B/C 回放/D/FIX-A 五个精确入口，各 1/0/0，另有 `carrier_native_matches_vm`。Windows 原生入口命中两次，来自既有精确命令和工作区 ignored 轮次。Linux、macOS 各命中一次，来自各自工作区 ignored 轮次。每次都有 28 份 O0/O3 验证回执摘要。Windows 和 Linux 本轮各重跑七个单入口，均为 1/0/0，另执行 22B 15 项、22C 29 项、三个 22D 原生精确入口和一个 22E 发布精确入口。[Windows 运行记录](logs/e/windows/carrier-c-native.json) · [Linux 运行记录](logs/e/linux/carrier-c-native.json) · [Windows 22E 复跑](logs/e/windows/22e-retry.json) · [Linux 22E 复跑](logs/e/linux/22e-retry.json)

审计从 C 批固定 Git 对象检查 Windows 28 份 COFF `Complete` 和 Linux 28 份 ELF `Complete`，逐件复算二进制、LLVM、源码、前端 IR、COFF map 与黄金输出，核对优化档、Runtime 声明及观察组件。另对两端各 13 个回放样本重算归档、索引和源码 VM、`.xiaoc`、`.xar` 三个入口的黄金与退出码。macOS 留存当期 CI 的逐件验证摘要，当前证据包中缺独立封存的 Mach-O、Runtime 和链接原件。[C 批 Windows 原件](logs/c/windows-native.zip) · [C 批 Linux 原件](logs/c/linux-native.zip) · [逐件清单](logs/c/native-products.json) · [归档回放原件](logs/c/replays.zip)

## 只读审计

审计从本期文件和固定 Git 对象重算版本、六项 CI 作业、逐件原生档位、两端入口计数、B1 的 20/18/28 及值矩阵。每个自反例包含副本审计前后摘要。[审计脚本](../../../../../tools/gates/b3-carrier-audit.py) · [审计输出](logs/e/audit-summary.json) · [证据摘要](logs/e/evidence.json) · [阶段回执](logs/e/closeout.json) · [门禁摘要](logs/e/doc-gates.json) · [自反例结果](logs/e/self-negative-result.json)

| 自反例 | 退出码 | 拒绝依据 |
| --- | --- | --- |
| B1 契约计数降到 19 | 1 | 当期 20 个入口对账失败 |
| B1 少一个守卫记录 | 1 | 4 个实测与 24 个派生缺一 |
| Linux 少一个 carrier 精确入口 | 1 | 缺少独立运行原件 |
| CI attempt 字段缺失 | 1 | 运行尝试不可核对 |
| macOS 缺证却申报齐全 | 1 | 平台申报与证据不符 |
| 生成器 28 替换为 29 | 1 | 回执版本字段不符 |
| 申报阶段通过 | 1 | 阶段状态与证据不符 |
| CI macOS 少一个 O3 回执 | 1 | 原生档位逐件记录缺失 |
| COFF map 摘要错绑 | 1 | 封存二进制和 map 摘要不符 |
| Linux 并发黄金替换 | 1 | 并发黄金和配额输出不符 |
| Windows 首败记录删除 | 1 | 缺少首轮原始命令记录 |

原样副本退出 0，11 个自反例各退出 1，审计前后各副本内容摘要相同。守卫回放同样仅使用临时目录。以下从仓库根执行，Windows 使用 PowerShell 7。[原始守卫结果](logs/e/b1-guards.json)

```powershell
python -B -X utf8 tools/gates/b3-carrier-audit.py
python -B -X utf8 tools/gates/b3-carrier-audit.py --self-test
python -B -X utf8 tools/gates/b3-carrier-audit.py --replay-guards --bash D:/msys64/usr/bin/bash.exe
cargo +1.96.0 test --locked --manifest-path core/rust/Cargo.toml -p xiao-driver --test 20o_b3_carrier -- carrier_concurrency_value_boundaries --exact --nocapture
```

## 门禁与失败记录

工作区测试、Clippy、fmt、文档、目录、文档覆盖率及 Git 空白检查最终均退出 0。文档覆盖率 12,711/14,094（90.19%），公共 API 6,283/6,283（100%）。日志和命令记录使用本目录的 Git 属性保留原始字节。[工作区](logs/e/windows/workspace.json) · [Clippy](logs/e/windows/clippy.json) · [fmt](logs/e/windows/fmt.json) · [文档](logs/e/windows/docs-retry.json) · [目录](logs/e/windows/layout.json) · [覆盖率](logs/e/windows/coverage.json) · [Git 空白检查](logs/e/windows/diff-check.json)

- Windows 并发入口首三轮均退出 101。首轮发现夹具调用了无定义的 `len`，且两个 transfer 复用了生命周期值。第二轮依原始事件观察，将日志流和子 VM 输出各自按顺序比对。第三轮改用公开结果的类型推断绕开 `[[str]]` 显式注解的语法限制。第四轮通过，加入递归元组实参后两端最终再各通过一次。[首轮](logs/e/windows/carrier-e-attempt1.stderr.log) · [第二轮](logs/e/windows/carrier-e-attempt2.stderr.log) · [第三轮](logs/e/windows/carrier-e-attempt3.stderr.log) · [第四轮](logs/e/windows/carrier-e-attempt4.json)
- 两端 22E 首轮因执行环境缺少 `XIAO_STRIP` 而退出 101，指向同平台 `llvm-strip` 后复跑通过。[Windows 首轮](logs/e/windows/22e.stderr.log) · [Linux 首轮](logs/e/linux/22e.stderr.log) · [Windows 复跑](logs/e/windows/22e-retry.stdout.log) · [Linux 复跑](logs/e/linux/22e-retry.stdout.log)
- 文档门禁首轮因缺入链退出 1，规划补入回执链接后退出 0。封存时提前检查了尚未写入的自反例结果，退出 1，写入后复跑退出 0。[首轮](logs/e/windows/docs.stdout.log) · [补入链接](logs/e/windows/docs-retry.stdout.log) · [封存前检查](logs/e/windows/docs-final.stdout.log)
- CI 取证首次请求遇到 TLS 握手超时。尝试号元数据和原始包通过 GitHub API 重取成功，回执均绑定第 1 次尝试。[作业接口首轮](logs/e/ci/jobs-first.stderr.log) · [日志接口首轮](logs/e/ci/logs-first.stderr.log) · [原始日志包](logs/e/ci/actions.zip)

## 受限交接与 B3-7 输入

| 项目 | 已取证边界及待接续范围 |
| --- | --- |
| 能力预检差异 | `.xar` 在执行前按索引以 026、退出 2 拒绝，零用户事件。源码 VM 与 `.xiaoc` 在 intrinsic 处以 026 拒绝，未捕获时退出 3，可由语言 `catch` 观察。按中枢裁定保留分区语义，交 B3-7 或语言批统一。[FIX-A 回执](README-FIX-A.md) |
| 动态间接调用绑定 | 间接调用的未知关键字、重复绑定与缺参仍有 D 批实测差异。由语言批裁定拒绝时机和诊断码。[B 批对照](README-B.md#动态实参绑定的契约差异) · [D 批对照](README-D.md#两项差异结论) |
| macOS 新入口 | 同平台 CI 已有既有 carrier、22 系列及 B1 O0/O3。等候工作树候选对应的 `carrier_concurrency_value_boundaries`，并补齐本期 Mach-O 可独立复核原件。复跑命令见上方。 |
| 并发组合后端 | 六模块组合的值矩阵是生产 VM 结果。22D 的原生 O0/O3 差分覆盖既有并发语义，六模块组合的同源原生对照待单独取证。 |
| 22E 已登记差异 | 两端复跑均观察到取消进入首个 `finally` 时主诊断为 027，VM 多一层 suppressed 027。既有 22E 回执已登记这一差异。[22E 发布边界](../../../22e-standard-library-and-release.md) |
| B3-7 验证输入 | 交付 28 / 1.1 / ABI 1.20 / 接口 1 的候选身份、C 批兼容和缓存矩阵、六模块冻结夹具、两端并发值、B1 20/18/28、本次 CI 与缺口。六份正式教程的独立 CI、六模块全量资源和性能、registry `planned` 的验证范围升级和 B4 交接由 B3-7 收齐。F10 使用固定历史身份作交接引用。[C 批回执](README-C.md) · [B3-6 规划](../../../20o-b3-6-carrier-plan.md) · [B3-7 总规划](../../../20o-b3-host-libraries-plan.md) |

## 收口补证（2026-12-01）

维护回归 `46474359633` attempt 1（提交 `17e6a004`）六个作业全部成功，补上此前三项缺证中的前两项：

- 三平台维护作业各跑五个非 ignored 载体入口与原生载体入口；macOS 的 `carrier_concurrency_value_boundaries` 已在 CI 通过。
- 原生载体入口固定 `XIAO_B3_6C_EVIDENCE` 基目录并上传 `b3-6-carrier-native-<平台>-46474359633-1`（Linux 42,318,967 字节、Windows 23,394,856 字节、macOS 18,302,020 字节），macOS 的 Mach-O 原件与 `verification.json` 可独立复核。
- 新增同源组合样本 `mixed-concurrency`：六模块的 `str` 结果值经 `spawn`/`join` 往返，VM 与 `carrier_replays_xiaoc_and_xar` 逐字节对照。
- **原生侧仍未覆盖该组合**：LLVM 原生计划对含并发调用的模块返回 `Unsupported { feature: "模块体并发暂不支持" }`（`native_concurrency.rs`），属既有能力边界。`Case` 增加 `native` 标记，组合样本只进 VM；原生入口将跳过名单写入 `native-skipped.json`。此项保留为受限交接，不计作通过。

接入过程中的四次首败保留在维护回归 `46436248329`、`46443073941`、`46459586692`、`46465496795`：平台步骤变量未进 `GITHUB_ENV`、MSYS tar 冒号、内部任务变量误用、macOS 作业 40 分钟超时。最终超时提高到 60 分钟。
