# 20O-B3-7. 证据、教程与最终收口规划

> **状态（2026-12-01）**　B3-7I 以 `a7c8d730` 为基线复算。六项 registry 和六份正式 UseDocs 同批升为 `verified`，三平台累计 612 组、3,060 批性能通过，Windows CI 28 件载体均有链接命令和 COFF `Complete`。`b3_internal_closeout_ready=true`，B3 已内部收口。能力预检时机、动态间接绑定和含并发样本的原生同源对照仍受限。B4 交接已同步，尚未开工。[B3-7I 回执](assets/20o-b3/entry-20261201-b3-7/README-I.md) · [B3 总规划](20o-b3-host-libraries-plan.md)

## 一、入口与前置

- 规划入口为提交 `fd2a647041180f05539fabf274eae15afec14df4`，tree 为 `275aac72de6aa5d4b8c95aa4f58f6802dfc94b58`。B3-6 产品身份为生成器 **28**、归档索引 **1.1**、Runtime ABI **1.20**、标准库接口 **1**。开工时固定实际提交/tree、标准库根、锁文件、工作流、核心与 Runtime、工具和夹具的摘要。历史回执按各自受测身份引用。保留 C 批旧/新读取端、拒绝、缓存与删源回放对照。产品身份变化时重核受影响证据。[C 批兼容矩阵](assets/20o-b3/entry-20261130-b3-6/README-C.md)
- 最终签核以承载规划的状态行和 E 回执的中枢裁定、收口补证为准。状态行登记维护回归 `46474359633`、`46484796826` 和工作区 `46484796898`。前者在 `17e6a004` 的第 1 次尝试补齐 macOS 并发入口与可独立复核的 Mach-O 原件。`logs/e/closeout.json` 中的 `b3_6_passed=false` 和 macOS 缺项属于 `46419904872` 的首轮快照。两次结论及原始身份均需保留。[最终签核](20o-b3-6-carrier-plan.md) · [E 批补证](assets/20o-b3/entry-20261130-b3-6/README-E.md#收口补证2026-12-01) · [首轮机器回执](assets/20o-b3/entry-20261130-b3-6/logs/e/closeout.json)
- `time`、`args`、`cli`、`fs`、`env`、`log` 分别有 B3-1～B3-5 的内部实现回执。当前登记的逐模块阶段和导出见 §四。B3-6A 核对双导入和 16 个导出，B 核对类型/IR/TAC、所有权及 15 个活动 intrinsic（49～63），C 核对 VM/LLVM/归档与兼容，D 核对授权及运行控制，E 核对并发值与 B1，FIX-A 将限定成员缺失统一到前端 `X05-MODULE-005`、退出 1、零用户输出。B3-7 接收这些专项原件并在最终矩阵按实际受测身份对账。[A](assets/20o-b3/entry-20261130-b3-6/README-A.md) · [B](assets/20o-b3/entry-20261130-b3-6/README-B.md) · [C](assets/20o-b3/entry-20261130-b3-6/README-C.md) · [D](assets/20o-b3/entry-20261130-b3-6/README-D.md) · [E](assets/20o-b3/entry-20261130-b3-6/README-E.md) · [FIX-A](assets/20o-b3/entry-20261130-b3-6/README-FIX-A.md)
- 执行前按 B3-0B～E 冻结契约列定必测行和三平台目标，准备独占任务根、Cargo target、Runtime、缓存和每次运行的 cwd。B1 用 §六的现行入口重验。B3-7 的实施范围限于教程、验收、登记与交接。若证据暴露产品或冻结契约问题，移交原所有者并在新的固定身份上复验受影响行。[time/args/cli 契约](assets/20o-b3/entry-20261123-b3-0b/contract-draft.md) · [fs/env/log 契约](assets/20o-b3/entry-20261123-b3-0c/contract-draft.md) · [版本与能力冻结表](assets/20o-b3/entry-20261124-b3-0d/freeze-table.json) · [教程冻结规划](20o-b3-0e-tutorials-fixtures-plan.md)

### 三项受限交接的判定

| B3-6 受限项 | B3-7 验证路径 | 受限交接 | 交语言批与复验 |
| --- | --- | --- | --- |
| 能力预检时机 | 同源核对源码 VM、`.xiaoc`、`.xar` 的最小授权与单缺位。源码 VM/`.xiaoc` 在 intrinsic 调用时报 `X06-RUNTIME-026`，未捕获退出 3，`catch` 可观察，先前已提交效果保留。`.xar` 索引预检报 026、退出 2、零用户事件。复核 env 的 `catch`、log 的调用区间、默认 `0x7F` 与未知位拒绝。 | 各入口按现行分区行为登记实测，统一预检列为受限。 | 若中枢确认统一行为属于必测，交语言/运行入口批裁定拒绝时机、`catch`、副作用和兼容影响，回 B3-7 重跑受影响的 B3-4/5/6 回归。[D 批](assets/20o-b3/entry-20261130-b3-6/README-D.md) · [FIX-A 对照](assets/20o-b3/entry-20261130-b3-6/README-FIX-A.md) |
| 动态间接调用绑定 | 直接调用按冻结签名验证。双导入复核间接调用的额外位置参数、未知关键字、重复绑定和缺必填项。现行前三项可被接纳，缺参读空寄存器时报 `X06-RUNTIME-001`、退出 3。 | 保留诊断、退出、事件及复跑入口，动态绑定范围列为受限。 | 交语言批裁定绑定规则、拒绝阶段及稳定诊断码。收到裁定和实现后，重验两条导入及可达载体，再签核动态绑定行。[B 批](assets/20o-b3/entry-20261130-b3-6/README-B.md#动态实参绑定的契约差异) · [D 批](assets/20o-b3/entry-20261130-b3-6/README-D.md#两项差异结论) |
| 含并发程序缺原生同源对照 | 复核三平台 VM 的六模块并发值、容器边界和清理，以 `mixed-concurrency` 核对源码 VM、`.xiaoc`、`.xar` 的同源输出。 | 原生格记不可验证，保留 `native-skipped.json` 和 LLVM 的 `Unsupported`。22D 的既有并发差分只支撑其自身案例。 | 若中枢确认同源原生属于必测，移交语言/原生后端所有者。组合受支持后用同一源码与固定工具补齐三平台 O0/O3、值/事件与逐件产物。[E 批补证](assets/20o-b3/entry-20261130-b3-6/README-E.md#收口补证2026-12-01) · [原生跳过记录的生成入口](../../core/rust/crates/xiao-driver/tests/20o_b3_carrier/native.rs) |

中枢在执行前按已冻结契约确认每项涉及的必测行、受影响模块和承接所有者。保留分区行为、交语言批和补齐验证各有独立记录。任一已冻结的必测项失败、缺证或不可验证，适用 §八的受限出口。

## 二、B3-7A～D 推荐拆分

| 批次 | 范围 | 验证与产出 | 依赖 |
| --- | --- | --- | --- |
| A 教程与精确入口 | 六份候选形成可执行的正式 UseDocs 页面草稿，接通逐字校验、VM 和受控原生精确 CI。 | 每页完整示例等于冻结夹具。三平台逐模块核对双导入、原生 O0/O3 输出与退出。归档 `tutorials.json`、实际 run/job/attempt、逐件产物/COFF 回执与首败。 | §一入口、B3-0E 冻结清单、三平台工具和当前 Runtime。 |
| B 登记与导出 | 核对两个命名空间、16 个导出、移除/隔离、登记的 `code`/`tests`/`usedocs`。编制逐模块状态候选差分与回滚条件。 | 原有签名、能力、错误、限额与对外教程一致。交付 `registry-review.json` 和审核差分。状态候选按 §四与 §八门槛应用并跑同一候选的门禁。 | 导出核对可在 A、C 取证期间进行。应用状态差分依赖 A、C 必测行通过和 D 的升级资格核对。 |
| C 资源、性能与三平台汇签 | 按冻结负载跑六模块单元/边界/资源、普通发布性能、载体回归、B1 20/18/28 和平台产物审计。 | Windows/Linux/macOS 的 VM、受支持原生 O0/O3 逐行签核。归档 `platforms.json`、性能五批原件、B1 四精确路径和独立只读复核。 | §一的固定候选和裁定，复用已有性能入口。平台签核汇入 A 的教程及产物回执。 |
| D B4 交接与最终矩阵 | 汇总 A、B、C，逐项复算证据、失败及受限项。核对升级资格和最终状态，形成 B4 JSON/TOML 交接。 | 产出 `evidence.json`、`closeout.json`、`doc-gates.json`、`self-negative-result.json`、`b4-handoff.json`、`b4-handoff.toml` 及可阅读回执。按 §八登记内部收口或受限交接。 | A、B、C 的回执和中枢裁定。采用状态候选时，最终签核依赖其实际门禁和状态快照。 |

推荐先做 A、C 取证与 B 的只读核对。D 先核对升级资格，再由 B 同步教程与登记，D 最后核对状态候选及其门禁。若进入受限出口，D 仍交付已取得的原件及逐项缺口。上述文件拟归档在 `docs/DevDocs/assets/20o-b3/entry-<受测日期>-b3-7/`，过程记录按批次、平台、作业和尝试号落盘。

[C 批资源、性能与三平台回执](assets/20o-b3/entry-20261201-b3-7/README-C.md)

## 三、B3-7A 教程验收

从六份候选的完整 Xiao 示例生成正式页面的对应代码块，发布路径拟为 `docs/UseDocs/library/<module>.md`。CI 从**实际待发布页面**提取约定的完整示例，按 UTF-8/LF 含末尾换行与 `tutorial.xiao` 逐字节比较。保存页面、提取块、夹具、独立黄金及适用输入的长度与 SHA-256。正文以 `std.<module>` 为主，第二条路径仅替换首条模块导入为 `stdlib.<module>` 并校验派生摘要。两路径独立运行，核对规范模块身份、退出 0、stderr 为空及完整 stdout。示例解释、能力、限额和平台说明按冻结契约逐项核对。[冻结摘要与入口](assets/20o-b3/entry-20261124-b3-0e/tutorials.json) · [夹具目录说明](../../tests/fixtures/docs/README.md) · [B1 教程逐字检查范式](../../core/rust/crates/xiao-driver/tests/20o_b1_probe.rs)

| 模块 | 候选、冻结夹具和执行输入 | Cargo 目标 | VM 精确名 | 受控原生精确名 |
| --- | --- | --- | --- | --- |
| `time` | `0x22`，80 字节黄金。注入墙钟 `946684800000` ms、起始单调钟 `0` ns。[候选](assets/20o-b3/entry-20261124-b3-0e/tutorials/time.md) · [源码](../../tests/fixtures/docs/time/tutorial.xiao) · [输入](../../tests/fixtures/docs/time/tutorial.input.json) · [黄金](../../tests/fixtures/docs/time/tutorial.stdout) | `20o_b3_time_tutorial` | `time_tutorial_matches_vm_golden` | `time_tutorial_matches_native_golden` |
| `args` | `0x24`，54 字节冻结黄金。合成程序名、空参数、带空格参数、`--` 和重复项按输入顺序注入。[候选](assets/20o-b3/entry-20261124-b3-0e/tutorials/args.md) · [源码](../../tests/fixtures/docs/args/tutorial.xiao) · [输入](../../tests/fixtures/docs/args/tutorial.input.json) · [黄金](../../tests/fixtures/docs/args/tutorial.stdout) | `20o_b3_args_tutorial`（待接入） | `args_tutorial_matches_vm_golden`（待接入） | `args_tutorial_matches_native_golden`（待接入） |
| `cli` | `0x20`，58 字节黄金。只用源码中的数组字面量。[候选](assets/20o-b3/entry-20261124-b3-0e/tutorials/cli.md) · [源码](../../tests/fixtures/docs/cli/tutorial.xiao) · [黄金](../../tests/fixtures/docs/cli/tutorial.stdout) | `20o_b3_cli_tutorial`（待接入） | `cli_tutorial_matches_vm_golden`（待接入） | `cli_tutorial_matches_native_golden`（待接入） |
| `fs` | `0x21`，32 字节黄金。进程在独占 cwd 中从空 `demo` 开始，退出后检查其为空。[候选](assets/20o-b3/entry-20261124-b3-0e/tutorials/fs.md) · [源码](../../tests/fixtures/docs/fs/tutorial.xiao) · [黄金](../../tests/fixtures/docs/fs/tutorial.stdout) | `20o_b3_fs_tutorial` | `fs_tutorial_matches_vm_golden` | `native::fs_tutorial_matches_native_golden` |
| `env` | `0xA0`，55 字节黄金。使用冻结合成环境对，原生走已有受控快照入口。[候选](assets/20o-b3/entry-20261124-b3-0e/tutorials/env.md) · [源码](../../tests/fixtures/docs/env/tutorial.xiao) · [输入](../../tests/fixtures/docs/env/tutorial.input.json) · [黄金](../../tests/fixtures/docs/env/tutorial.stdout) | `20o_b3_env_tutorial` | `env_tutorial_matches_vm_golden` | `env_tutorial_matches_native_golden` |
| `log` | `0x22`，103 字节黄金。固定同一墙钟，独立捕获 stdout，复核时区设置不影响 UTC 毫秒记录。[候选](assets/20o-b3/entry-20261124-b3-0e/tutorials/log.md) · [源码](../../tests/fixtures/docs/log/tutorial.xiao) · [输入](../../tests/fixtures/docs/log/tutorial.input.json) · [黄金](../../tests/fixtures/docs/log/tutorial.stdout) | `20o_b3_log_tutorial` | `log_tutorial_matches_vm_golden` | `log_tutorial_matches_native_golden` |

`args`、`cli` 现有 VM 汇总入口是 `20o_b3_args_cli -- both_import_paths_match_the_vm_tutorials`，原生是同目标的 `native::args_cli_matches_native_goldens_and_boundaries`（启用 `args-cli-native-test`）。A 批复用其输入及执行支撑，实现 B3-0E 冻结的独立精确名。`args` 的 VM 使用输入中的 `demo.xiao`。原生直启使用宿主提供的 `argv[0]`，建议沿用 B3-2 口径，从预先记录的实际调用路径只派生 `program=` 行的预期值，其余字节直接取冻结黄金。独立保存预期与实测原件及摘要。如果中枢要求原生也输出 `demo.xiao`，需先确认三平台能在同一生产入口受控提供该 `argv[0]`。任一平台做不到就把该验收行记为不可验证。[args/cli VM](../../core/rust/crates/xiao-driver/tests/20o_b3_args_cli.rs) · [原生预期派生](../../core/rust/crates/xiao-driver/tests/support/b3_args_cli_native.rs) · [B3-2 收口](assets/20o-b3/entry-20261125-b3-2-final/README.md)

将下列命令接入现有维护回归。Linux 默认作业运行 VM 精确入口，三平台 `native-regression` 各提供本平台 VM 证据与受控原生精确证据。每条命令须退出 0，且仅有一条合格 Cargo 汇总，计数为 1 passed、0 failed、0 ignored。批量轮次应跳过已独立执行的同名入口，避免重复计入。每平台至少对账 12 次 VM 导入执行与 24 次原生导入/档位执行，额外用例单列。[维护回归工作流](../../.github/workflows/maintenance-regression.yml)

```text
cargo +1.96.0 test --locked --manifest-path core/rust/Cargo.toml -p xiao-driver --test <目标> -- <VM精确名> --exact --nocapture
cargo +1.96.0 test --locked --manifest-path core/rust/Cargo.toml -p xiao-driver --test <目标> <所需Cargo特性> -- <原生精确名> --exact --ignored --nocapture
```

`time` 与 `fs` 的原生命令分别传 `--features time-native-test` 和 `--features fs-native-test`。固定 `XIAO_TARGET_TRIPLE`、`XIAO_CLANG`、`XIAO_LLVM_AS`、`XIAO_LLC` 和静态库路径。time 测试的 `XIAO_RUNTIME_LIBRARY` 指向固定时钟 Runtime，log 用 `XIAO_FIXED_RUNTIME_LIBRARY`，其余教程用普通发布 Runtime。每个平台分别构建和保存普通发布库与启用 `test-failpoints` 的固定时钟库的 Cargo 事件和摘要。性能只使用普通发布构建。[time 入口](../../core/rust/crates/xiao-driver/tests/20o_b3_time_tutorial.rs) · [fs 原生入口](../../core/rust/crates/xiao-driver/tests/support/b3_fs_native.rs) · [env 入口](../../core/rust/crates/xiao-driver/tests/20o_b3_env_tutorial.rs) · [log 入口](../../core/rust/crates/xiao-driver/tests/20o_b3_log_tutorial.rs) · [log 原生支撑](../../core/rust/crates/xiao-driver/tests/support/b3_log_native.rs)

每份公共/发布候选及被纳入本批原生验收的 Windows 产物均需由产品构建的 `verify_artifact_with_link_evidence` 给出 COFF `Complete`。声明组件等于观察组件，未分类 Runtime 符号为空。逐件核对 PE、同次链接 map、实际链接命令、Runtime 和 LLVM 摘要、目标/能力/档位、验证回执、原始输出与退出码。将映像及 map 的 SHA-256 与产品回执绑定。单独导出表、同链接补验、未绑定的 sidecar、`UnverifiedCoffExports` 均无法满足该行。[COFF 冻结判据](assets/20o-b3/entry-20261124-b3-0d/coff-criteria-revision.json) · [产品验证器](../../core/rust/crates/xiao-codegen-llvm/src/artifact.rs) · [B3-4D 逐件回执](assets/20o-b3/entry-20261127-b3-4/REPORT-1C-RERUN2.md)

源/黄金不符、零或重复命中、忽略、非预期退出、COFF 不完整均记失败。runner 未分配、工具不可用或原始证据无法复核时，标明未执行或不可验证，记录缺的平台/模块/档位、阻塞及复跑命令。归档首败与每次尝试的原始 stdout/stderr、退出码、提交/tree、实际 run/job/attempt。补跑通过计入其实际身份。对复用的作业绑定产生日志的原 job/attempt。[B3-4E 平台与重试](assets/20o-b3/entry-20261127-b3-4/REPORT-1E-CI.md) · [B1 收口重试范式](20o-b1-closeout.md)

## 四、B3-7B 模块登记与回滚

以下六项当前均为 `planned`。升级资格以同一产品身份的 A 教程矩阵、C 必测证据和 D 逐项复核为共同前提。校对双路径归一至单个 `stdlib.<module>`、签名和效果、导出/移除/普通包隔离。逐项核对下表的专项前提，按真实验证范围描述对外能力。[当前登记](../module-registry.json) · [六模块导出和移除](assets/20o-b3/entry-20261130-b3-6/README-A.md) · [类型与能力矩阵](assets/20o-b3/entry-20261130-b3-6/README-B.md)

| 登记及现 stage | 导出 | 共同前提之外的升级依据 | 撤回该项状态候选的条件 |
| --- | --- | --- | --- |
| `stdlib.time` · `20O-B3-1` | `utc_now`、`monotonic`、`format_utc`、`sleep`（49～52） | UTC 毫秒/纳秒、单调钳制、格式化域、真实等待及可取消 sleep。取钟和 sleep 查 `clock`，格式化在零授权成立。[B3-1](assets/20o-b3/entry-20261124-b3-1/README.md) | 时钟/精度、错误或取消顺序、真实等待预算、冻结黄金任一失配。 |
| `stdlib.args` · `20O-B3-2` | `program_name`、`argv`（53～54） | `process` 授权，程序名与 argv 分离，严格原生 Unicode、Windows 引号/空参、快照隔离、接纳预算和 004/005。保留受控原生程序名的逐字证据。[B3-2](assets/20o-b3/entry-20261125-b3-2-final/README.md) | 程序名或 argv 预期错绑、二次拆引号、有损解码、快照或限额失配。 |
| `stdlib.cli` · `20O-B3-2` | `split_terminator`（纯 Xiao，推导 `[[str]]`） | 首个 `--` 拆分、后续分隔符及空项/重复/NUL 保留，新结果容器、输入资源上限、零宿主能力。[B3-2](assets/20o-b3/entry-20261125-b3-2-final/README.md) | 返回形状或分组语义漂移，限额失效，纯 Xiao 入口出现宿主能力或 intrinsic 依赖。 |
| `stdlib.fs` · `20O-B3-3` | `write_text`、`list_dir`、`remove`、`rename`、`metadata`（55～59） | `filesystem` 授权、与 `stdlib.os` 的分工、普通宿主路径/权限、排他重命名、同目录原子提交、故障清理与限额。[重命名复验](assets/20o-b3/entry-20261126-b3-3-rename-fix/README.md) | 覆盖、符号链接、原子性或清理失败，或把未交付的受限文件系统模式写进教程/登记。 |
| `stdlib.env` · `20O-B3-4` | `get`、`set`、`unset`（60～62） | `environment` 位 7，隔离快照、空值/缺失、Windows 名称大小写、严格编码、并发可见性、配额及提交前控制。[B3-4 CI](assets/20o-b3/entry-20261127-b3-4/REPORT-1E-CI.md) | 权限或快照/宿主隔离失配，编码/配额失败，或对外声明越过能力预检裁定。 |
| `stdlib.log` · `20O-B3-5` | `write`（63） | `clock + stdout`，级别/UTC 毫秒记录、stdout、刷新/短写/断管、运行级配额和控制边界。并发证据按实际后端列明。[B3-5D](assets/20o-b3/entry-20261128-b3-5/REPORT-D.md) · [B3-5E](assets/20o-b3/entry-20261128-b3-5/REPORT-E.md) | 授权、记录、已写前缀、定额或性能失配，或并发范围超出实际证据。 |

通过升级资格检查后，建议将模块 `status` 与对应正式 UseDocs 的 front matter 同步为 `verified`，保留历史 `stage` 并追加 `20O-B3-7`。对照每项的 `code`/`tests`/`usedocs` 和证据路径，确认实际源码、执行入口、当前教程与最终证据均可到达。状态候选用同一快照跑工作区和维护门禁，汇签后采纳。若出现任一必测失败、缺证、版本或摘要错绑，撤回本轮状态差分，按入口的 `planned` 快照交接。修正证据与产品后重新评估。全批必测缺项时，全批只交受限回执。[B1 状态升级范式](20o-b1-closeout.md#三状态提交的最终门禁) · [B3 总规划](20o-b3-host-libraries-plan.md)

## 五、B3-7C 资源、性能与三平台汇签

| 模块 | 功能、错误与资源必测 | 正式性能负载 |
| --- | --- | --- |
| `time` | UTC 与单调钟精度/回退、`ms`/`ns`、时间域、`012`/`009`、sleep 的 0、1 ns、1 ms、60 s 和上限加一，取消先于截止和自然完成，`finally`/释放各一次。 | 各取钟/格式化 4,096/8,192/16,384 次。真实 sleep 1/10/100 ms 各五个独立样本，记录唤醒延迟。自然返回不得早于期限，取消响应中位数 ≤100 ms、最大 ≤1 s。 |
| `args` | 程序名、空项、Windows 引号、原生非法编码及 NUL、顺序和快照隔离。argv ≤1,024 项，程序名和每项 ≤4,096 字节，累计 ≤65,536 字节。区分 `X09-DRIVER-004/005`。 | 程序名与 argv 读取用 256/512/1,024 个 32 字节参数，另核单项/总字节边界，使用实际返回值。 |
| `cli` | 空输入、分隔符首/中/尾/无、保留重复/空项及 NUL、静态及动态类型诊断。输入 ≤1,024 项、单项 ≤4,096 字节、总计 ≤65,536 字节，`CLI_LIMIT_EXCEEDED`，核对输出数量和所有权。 | 256/512/1,024 项分别测首/中/尾/无分隔符，另核最大总字节及输出预算。 |
| `fs` | cwd、相对/绝对/`..`/符号链接、宿主权限、覆盖和排他。检查提交前旧目标与暂存清理、提交后目录项保留。路径 ≤4,096 字节，写入 ≤8 MiB，枚举 ≤1,024 项、单项 ≤4,096 字节、累计 ≤65,536 字节。核对 `FS_LIMIT_EXCEEDED`、`FS_EXISTS`、`FS_UNSUPPORTED`、`FS_IO_FAILED`、10 s `FS_TIMEOUT` 及运行控制。 | 1/2/4/8 MiB 同目录原子写，256/512/1,024 项枚举，另测删除、重命名和元数据。每批独立目录，构建和准备语料在计时外。 |
| `env` | get 缺失/空值、set/unset、快照接纳/线性化、并发可见性、宿主隔离、Windows 名称大小写、严格编码。≤1,024 对、名 ≤256 字节、值 ≤65,536 字节、累计 ≤1 MiB。核对 `X09-DRIVER-006/007`、`ENV_LIMIT_EXCEEDED` 和提交前控制。 | 256/512/1,024 对的快照构建、固定次数的读/替换/删，满额同名替换及超限失败。 |
| `log` | 等级、UTC 毫秒时区、输出边界、并发记录、短写/断管/刷新失败、优先级与 10 s 操作期限。消息 ≤4,096 字节、每运行 ≤1,024 次交付、编码记录累计 ≤1 MiB。核对 `LOG_LIMIT_EXCEEDED`、`LOG_OUTPUT_FAILED`、`LOG_TIMEOUT` 和已写前缀。 | 256/512/1,024 条 64 字节消息，每个重复建立新运行视图，计时含实际交付与刷新。最大单条、累计字节及故障注入独立记录。 |

上限均含边界值。边界报告保留上限、越界、错误优先级、诊断/退出、可观察宿主状态和释放证据。C 汇签还须覆盖类型/IR/TAC、源码 VM、删源 `.xiaoc`、真实 `.xar`、LLVM、能力、取消与超时。沿用已有载体精确入口，包含 FIX-A 和并发入口。按 Windows `x86_64-pc-windows-msvc`、Linux `x86_64-unknown-linux-gnu`、macOS `aarch64-apple-darwin` 分行，注明真实宿主、文件系统、VM/原生 O0/O3 与产品验证实例。原生 COFF、ELF、Mach-O 和可回放原件绑定本次构建，受限项按 §一归属。[0B 性能与三平台](assets/20o-b3/entry-20261123-b3-0b/contract-draft.md#性能与三平台) · [0C 资源与性能](assets/20o-b3/entry-20261123-b3-0c/contract-draft.md#资源与性能) · [载体精确入口](../../core/rust/crates/xiao-driver/tests/20o_b3_carrier.rs)

性能按冻结协议使用 Rust 1.96.0 锁定的普通 release VM/Runtime 和受控原生 O0/O3。每组合五个独立进程，各预热一次，测量批至少 50 ms、校准目标 100 ms，每轮最多增长 16 倍、总重复 ≤`2^24`。每批用末轮时长除以实测重复数，以未舍入的五批中位数和峰值驻留增量判断。VM ≤10 s、原生各档 ≤2 s、五批最大驻留增量 ≤64 MiB，适用的相邻翻倍比 ≤3。进程当前驻留基线与高水位须可重算，记录单位、采样窗口和测量工具。sleep 的真实等待按独立判据。复用现有 env/log 采样入口，按冻结负载补齐其余模块的正式证据。[env 入口](../../core/rust/crates/xiao-driver/src/bin/b3_env_performance.rs) · [log 入口](../../core/rust/crates/xiao-driver/src/bin/b3_log_performance.rs) · [B3-4E 采样格式](assets/20o-b3/entry-20261127-b3-4/REPORT-1D-RERUN.md) · [B3-5E 采样格式](assets/20o-b3/entry-20261128-b3-5/REPORT-E.md)

每个汇签单元记录模块/用例、平台/目标、后端/档位、期望与实测、状态及原件索引。参照 B3-4/B3-5 保存 `identity.json`、`sampling.json`、`performance.json`、`completion.json`、`ci.json`、退出码与只读审计。身份包含完整提交/tree、工作流和受测脚本、锁、夹具、普通与固定时钟 Runtime 特性/摘要、VM rlib/原生静态库、构建与链接命令、runner/硬件和任务根。采样文件保留五批数据、峰值基线、各轮原始时长和重复数及 stdout/stderr。原件按实际 run/job/attempt 分开归档，历史性能记录保留原受测身份。[B3-4 采样身份](assets/20o-b3/entry-20261127-b3-4/logs/1d-rerun/windows/performance-identity.json) · [B3-5 CI 性能原件](assets/20o-b3/entry-20261128-b3-5/logs/e/ci/windows/performance.json) · [归档清单](assets/20o-b3/entry-20261128-b3-5/logs/e/archive-manifest.json)

## 六、B1 逐项回归与 F10 身份

在当期固定候选执行契约/资源及 VM/原生双精确入口，最终矩阵按下列编号对账。B1-CLOSE 的历史资源口径为 17 项，当前目标第 10 项补上转义码点之间的 UTF-8 状态复位，合计 18。[B1 收口](20o-b1-closeout.md) · [B3-6E 当期对账范式](assets/20o-b3/entry-20261130-b3-6/README-E.md#b1-对账)

### 20 个产品入口

从 `CALL_CONTRACTS` 与 `PRODUCTS` 独立取数，逐个核对名前缀、签名和双导入调用，并记录 `entries=20/20`、契约目标 9/9。[签名矩阵](../../core/rust/crates/xiao-driver/tests/20o_b1_imp_contract.rs) · [产品表](../../core/rust/crates/xiao-driver/tests/support/b1_imp.rs) · [前批命令](assets/20o-b3/entry-20261130-b3-6/logs/e/windows/b1-contract.json) · [前批输出](assets/20o-b3/entry-20261130-b3-6/logs/e/windows/b1-contract.stdout.log)

| 编号 | 产品入口 | 源码 |
| ---: | --- | --- |
| 01 | `math.abs` | [math.xiao](../../stdlib/math.xiao) |
| 02 | `math.min` | [math.xiao](../../stdlib/math.xiao) |
| 03 | `math.max` | [math.xiao](../../stdlib/math.xiao) |
| 04 | `math.clamp` | [math.xiao](../../stdlib/math.xiao) |
| 05 | `math.gcd` | [math.xiao](../../stdlib/math.xiao) |
| 06 | `math.pow` | [math.xiao](../../stdlib/math.xiao) |
| 07 | `statistics.sum` | [statistics.xiao](../../stdlib/statistics.xiao) |
| 08 | `statistics.min` | [statistics.xiao](../../stdlib/statistics.xiao) |
| 09 | `statistics.max` | [statistics.xiao](../../stdlib/statistics.xiao) |
| 10 | `fmt.pad_left` | [fmt.xiao](../../stdlib/fmt.xiao) |
| 11 | `fmt.pad_right` | [fmt.xiao](../../stdlib/fmt.xiao) |
| 12 | `fmt.format_int` | [fmt.xiao](../../stdlib/fmt.xiao) |
| 13 | `hex.encode` | [hex.xiao](../../stdlib/hex.xiao) |
| 14 | `hex.decode` | [hex.xiao](../../stdlib/hex.xiao) |
| 15 | `base64.encode` | [base64.xiao](../../stdlib/base64.xiao) |
| 16 | `base64.decode` | [base64.xiao](../../stdlib/base64.xiao) |
| 17 | `url.encode_component` | [url.xiao](../../stdlib/url.xiao) |
| 18 | `url.decode_component` | [url.xiao](../../stdlib/url.xiao) |
| 19 | `csv.parse_record` | [csv.xiao](../../stdlib/csv.xiao) |
| 20 | `csv.format_record` | [csv.xiao](../../stdlib/csv.xiao) |

### 18 项资源

以下 18 项均定义于同一资源测试文件，实际日志须各出现一次 `ok`，总数 18/18。[资源测试源码](../../core/rust/crates/xiao-driver/tests/20o_b1_imp_resources.rs) · [前批命令](assets/20o-b3/entry-20261130-b3-6/logs/e/windows/b1-resources.json) · [前批输出](assets/20o-b3/entry-20261130-b3-6/logs/e/windows/b1-resources.stdout.log)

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

### 双精确入口和 28 项守卫

从仓库根运行下列入口。默认 Linux VM 和 Windows/Linux/macOS 原生共四条实际 CI 路径，每条必须恰好 1 passed、0 failed、0 ignored。两个测试共享七库加 `aliases`、`string-index`，原生每档九样例。取当期四份真日志，按其原工作流的判断派生 24 个负例。每例保存源日志/输入/判断片段摘要、实际退出码与拒绝原因。模拟脚本可回归判断逻辑，28 项的验收用实际日志衍生记录。[双精确入口](../../core/rust/crates/xiao-driver/tests/20o_b1_probe.rs) · [当期判断来源](../../.github/workflows/maintenance-regression.yml) · [前批逐例文件](assets/20o-b3/entry-20261130-b3-6/logs/e/b1-guards.json) · [前批原始 CI 日志](assets/20o-b3/entry-20261130-b3-6/logs/e/ci/actions.zip)

```text
cargo +1.96.0 test --locked --manifest-path core/rust/Cargo.toml -p xiao-driver --test 20o_b1_imp_contract -- --nocapture
cargo +1.96.0 test --locked --manifest-path core/rust/Cargo.toml -p xiao-driver --test 20o_b1_imp_resources -- --nocapture
cargo +1.96.0 test --locked --manifest-path core/rust/Cargo.toml -p xiao-driver --test 20o_b1_probe -- b1_capabilities_have_vm_golden_outputs --exact --nocapture
cargo +1.96.0 test --locked --manifest-path core/rust/Cargo.toml -p xiao-driver --test 20o_b1_probe -- b1_capabilities_match_native_golden_outputs --exact --ignored --nocapture
```

| 编号 | 路径/用例（同名键见逐例文件） | 守卫预期退出 |
| ---: | --- | ---: |
| 01 | `default/actual` | 0 |
| 02 | `default/zero` | 1 |
| 03 | `default/two` | 1 |
| 04 | `default/ignored` | 1 |
| 05 | `default/failed` | 1 |
| 06 | `default/failed-exit` | 1 |
| 07 | `default/duplicate` | 1 |
| 08 | `windows/actual` | 0 |
| 09 | `windows/zero` | 1 |
| 10 | `windows/two` | 1 |
| 11 | `windows/ignored` | 1 |
| 12 | `windows/failed` | 101 |
| 13 | `windows/failed-exit` | 101 |
| 14 | `windows/duplicate` | 1 |
| 15 | `linux/actual` | 0 |
| 16 | `linux/zero` | 1 |
| 17 | `linux/two` | 1 |
| 18 | `linux/ignored` | 1 |
| 19 | `linux/failed` | 1 |
| 20 | `linux/failed-exit` | 1 |
| 21 | `linux/duplicate` | 1 |
| 22 | `macos/actual` | 0 |
| 23 | `macos/zero` | 1 |
| 24 | `macos/two` | 1 |
| 25 | `macos/ignored` | 1 |
| 26 | `macos/failed` | 1 |
| 27 | `macos/failed-exit` | 1 |
| 28 | `macos/duplicate` | 1 |

`actual` 为真实输出。`zero`、`two`、`ignored` 改对应汇总计数。`failed` 带失败汇总和 Cargo 退出 101，`failed-exit` 保留绿色汇总但退出 101。`duplicate` 重复汇总行。判据为四个实测接纳及 24 个派生拒绝。Windows 的两项 Cargo 失败透传 101。[守卫生成与审计](../../tools/gates/b3-carrier-audit.py)

### 721 条 F10

只引用历史固定产品 `44dc9d6efa5e636ee6d83aa9db3722237aae7c43`、与 `df27ca75` 同源的工具、Runtime ABI 1.18、生成器 20、维护回归 `41464439400`（第 2 次尝试汇总成功）。其中 VM/Linux 103 条与原生 Linux、Windows 各 206 条来自尝试 1，原生 macOS 206 条来自尝试 2。按历史清单核对真实作业身份与 20 入口/31 负载。本期维护回归保持 `b1_f10` 关闭，本期回归依赖以上精确入口与原件。[F10 身份与审计](assets/20o-b1-imp/rem-identity-final-41464439400/README.md) · [清单](assets/20o-b1-imp/rem-identity-final-41464439400/evidence.json) · [VM/Linux](assets/20o-b1-imp/rem-identity-final-41464439400/b1-f10-vm-Linux.json) · [原生 Linux](assets/20o-b1-imp/rem-identity-final-41464439400/b1-f10-native-Linux.json) · [原生 Windows](assets/20o-b1-imp/rem-identity-final-41464439400/b1-f10-native-Windows.json) · [原生 macOS](assets/20o-b1-imp/rem-identity-final-41464439400/b1-f10-native-macOS.json)

## 七、B3-7D 给 B4 的 JSON/TOML 交接单

建议同一份数据输出为 JSON 与 TOML，保留一个共同的模式版本。六条模块记录按规范模块名唯一索引，引用最终矩阵的稳定行号或用例键。B4 接收 B3 的已证版本、错误/资源与教程范式，以及剩余限制及其归属。B4 产品实施按其自身的开工闸门授权。[B4 JSON/TOML 规划](20o-b4-json-toml-plan.md)

| 字段 | 内容 |
| --- | --- |
| `schema_version`、`source.commit`、`source.tree`、`status`、`matrix_path` | 交接单版本、最终候选的完整 Git 身份、内部收口或受限交接的总结果、最终矩阵路径。 |
| `modules[].module`、`aliases`、`exports`、`status` | `stdlib.<module>`、两条导入、公开签名与模块证据状态。注明哪些平台/后端/档位属于交付范围。 |
| `modules[].versions` | `generator`、`archive_index`、`runtime_abi`、`stdlib_interface`，关联受测 Runtime 与工具身份。 |
| `modules[].capabilities[]` | `export`、`mask`、`names`、`default_mask`，逐导出记录最小能力。教程输出授权单列，缺位诊断关联错误和证据行。 |
| `modules[].error_codes[]` | `code`、`class`、`entry`、`trigger`、`priority`、`exit_code`、`catchable`、`case_id`。区分驱动、归档预检、运行期和可捕获错误。 |
| `modules[].limits[]` | `name`、`max`、`unit`、`inclusive`、`scope`、`error_code`。性能预算与运行级/操作级期限注明口径。 |
| `modules[].evidence[]` | `case_id`、`platform`、`target`、`backend`、`optimization`、`status`、`path`、`archive_member`、`sha256`、`run_id`、`job_id`、`attempt`。路径相对仓库根，覆盖契约、教程、产物、资源与性能。 |
| `modules[].restrictions[]` | `id`、`scope`、`observation`、`missing`、`owner`、`decision`、`attempts`、`evidence_paths`、`replay_command`。跨模块共用限制编号。 |

JSON 用 `modules` 对象数组及嵌套数组。TOML 用 `[[modules]]`、`[modules.versions]`、`[[modules.capabilities]]`、`[[modules.error_codes]]`、`[[modules.limits]]`、`[[modules.evidence]]` 和 `[[modules.restrictions]]` 表达同一结构。接口、掩码和限额用整数，ABI/归档版本及摘要用字符串。不适用的字段在两份文件同时省略，缺证原因写入限制记录。D 解析两份文件，逐模块比较字段和值，从对应矩阵重算结论并复核路径、摘要及限制归属。

## 八、出口条件与中枢裁定

以下均完成后可记 **B3 内部收口**。[B3 总规划 §五](20o-b3-host-libraries-plan.md)

- [ ] B3-0 契约、六份冻结夹具及版本身份可重算。A～E/FIX-A 来路与三项受限裁定均有原件，受限格保留实际结果。
- [ ] 六模块单元、边界、错误优先级、资源、运行控制、功能与性能全量通过。16 个导出、双路径、移除、隔离、类型/IR/TAC/VM/原生/归档兼容逐项对账。
- [ ] Windows/Linux/macOS 的必测平台、VM 与原生 O0/O3 有同一候选的实际回执。每份 Windows 必测公共/发布产物为产品级 COFF `Complete`，声明等于观察。逐件原件可离线复核。
- [ ] 六份正式教程逐字进入 CI，各精确点 1/0/0，双导入与档位证据均可追溯。六条登记的状态、签名、能力与已证范围和教程一致，状态候选实际通过既有门禁。
- [ ] B1 20/20、18/18、四路双精确入口与 28/28 守卫齐备。历史 F10 身份、原件和旧债独立保留，工作流记录本期 F10 关闭。
- [ ] 工作区、格式、Clippy、文档/UseDocs、布局、覆盖率等已有门禁均通过。范围审计确认 B2 数值语义、冻结外的 intrinsic/ABI（含 1～48 与 ID 100）、B4～B9 产品范围均未发生越界变更。
- [ ] 只读审计由固定 Git 对象和归档原件重算最终矩阵与 B4 交接。复核自反例至少包含缺平台/档位、错绑 Runtime/COFF map、替换黄金、漏首败或守卫、受限项标为通过。保存每条实际拒绝和原件前后摘要。[B3-6 只读审计范式](assets/20o-b3/entry-20261130-b3-6/logs/e/self-negative-result.json)

任一必测失败、缺项或不可验证时，只出受限交接。逐行列出模块、用例、平台、后端/档位、实际结果、阻塞、首败与重试、证据路径、复跑命令及归属。registry 与教程状态以 `planned` 快照交接，B3 收口判据待满足后再核。B4 交接可列经证实的输入和未满足的前置。公共收口由中枢按实际验收另行登记。

### 待中枢裁定

1. **状态升级时机。** 建议 B 先交审核差分，A、C 齐备且 D 核对资格后同一候选同步教程和登记。请中枢确定最终状态快照及其 CI 汇签落点。
2. **三项受限的必测范围及归属。** 确认预检按分区复核后的统一化归属，动态绑定交语言批的拒绝时机与错误码，以及并发同源原生缺口的承接方和补证条件。裁定以已经冻结的必测要求为底线。
3. **args 原生程序名口径。** 确认使用 B3-2 的实际调用路径独立派生预期，或在三平台补证能够受控使用同一冻结程序名后统一黄金输入。

### 规划交付检查

```text
bun tools/repo-check/src/cli.ts docs
bun tools/repo-check/src/cli.ts layout
cmd /c git diff --check
```

## 2026-12-03 裁定：翻倍比判据范围

性能翻倍比在毫秒级样本上多次抖动（fs 8 MiB/512 KiB、args argv 1024、cli last 1024、toml stringify 128 KiB、fractions gcd-coprime 2048）。中枢裁定：

1. 每个负载只有**最小相邻对**承担翻倍比判据，更大档记录比值但只判时限与内存；
2. 较小档中位数低于 1 ms 时，比值只记录不判定；
3. 10 ms 以下的比值按 5% 容差判定。

多次抖动与首败原样保留。规则由 `b3-module-performance.py` 统一实现，B5 判据共用同一容差。补充：`fractions/gcd-*` 的复杂度随位数超线性增长（macOS 2048 位实测倍率 3.33），该负载只判时限与内存。
