# 20O-B3-6D 能力、取消、超时与错误回执

Windows MSVC 的独立精确入口 `carrier_capabilities_and_run_control` 退出 0，1 项通过、0 项失败、0 项忽略。六模块的 16 个公开导出分别以 `std.*` 和 `stdlib.*` 运行，覆盖源码 VM、`.xiaoc` 和真实 `.xar`。原生对照直接执行 C 批 Windows O0/O3 封存产品。[精确入口](../../../../../core/rust/crates/xiao-driver/tests/20o_b3_carrier.rs) · [最终执行](logs/d/carrier-d-final.json) · [C 批回执](README-C.md)

入口为 `73e7e84ea817f47b8d7dff7ff2dbcd8ba786c7f7`，tree 为 `3fbf2aaa997ae37f837e8fa616eb59384ce3fb9b`。产品身份为生成器 28、归档索引 1.1、Runtime ABI 1.20、标准库接口 1。原生按封存清单逐件重算可执行文件、源码、LLVM、COFF map 摘要，并核对 `Complete`、Runtime 摘要和工具指纹。[入口身份](logs/d/identity.stdout.log) · [C 批原生原件](logs/c/windows-native.zip) · [产品摘要](logs/c/native-products.json)

## 入口矩阵

每条公开导入路径各验证 16 个最小授权正例及 15 个单缺位反例。三种载体共 96 次成功和 90 次单缺位拒绝。正例核对返回值、文件内容、日志字节和宿主环境。缺位的诊断均为 `X06-RUNTIME-026`。源码 VM 与 `.xiaoc` 的缺位发生在调用时，退出 3，结构化调用栈给出精确 UTF-8 字节区间，两入口逐项比较释放事件。真实 `.xar` 在用户代码前拒绝，退出 2，无调用 span、执行指标或用户事件。[能力测试](../../../../../core/rust/crates/xiao-driver/tests/20o_b3_carrier/run_control.rs) · [逐项请求、输出和释放原件](logs/d/cases.zip) · [摘要清单](logs/d/case-evidence.json)

| 公开导出 | 最小掩码 | 成功结果和拒绝边界 |
| --- | ---: | --- |
| `time.utc_now` | `0x02` | 固定墙钟返回 0。缺 `clock` 时文件和输出保持原状态。 |
| `time.monotonic` | `0x02` | 固定单调钟返回 0。缺 `clock` 拒绝。 |
| `time.format_utc` | `0x00` | Epoch 格式化在零授权下成功。 |
| `time.sleep` | `0x02` | 零时长通过安全点。缺 `clock` 拒绝。 |
| `args.program_name` | `0x04` | 返回合成程序名。缺 `process` 拒绝。 |
| `args.argv` | `0x04` | 返回合成的非 ASCII 参数和空参数。缺 `process` 拒绝。显式快照含 NUL 或单项 4,097 字节时，三载体在入口前分别报 `X09-DRIVER-004/005`，退出 2。 |
| `cli.split_terminator` | `0x00` | 两组数组保留第二个分隔符。单项 4,097 字节时报 `CLI_LIMIT_EXCEEDED`，退出 3，未交付返回值。 |
| `fs.write_text` | `0x01` | 写出新文件的完整内容。缺 `filesystem` 时新文件不存在。 |
| `fs.list_dir` | `0x01` | 返回探针文件名。缺 `filesystem` 时调用失败，目录保持原状。 |
| `fs.remove` | `0x01` | 删除原文件。缺 `filesystem` 时保留原文件。 |
| `fs.rename` | `0x01` | 新名称下保留原内容。缺 `filesystem` 时保留原名称和原字节。 |
| `fs.metadata` | `0x01` | 返回字典中的文件大小为 6。缺 `filesystem` 时拒绝。 |
| `env.get` | `0x80` | 返回合成快照值。缺 `environment` 拒绝。 |
| `env.set` | `0x80` | 同次运行读取到更新值。缺 `environment` 拒绝，宿主变量不变。 |
| `env.unset` | `0x80` | 删除已有条目并返回 true。缺 `environment` 拒绝，宿主变量不变。 |
| `log.write` | `0x22` | 固定 UTC 毫秒日志逐字交付。`0x00`、`0x02`、`0x20` 均拒绝，`0x00` 在 Runtime 先报 `clock`，归档按 `clock, stdout` 列出两项。 |

已知位 `0xff`、默认 `0x7f`。请求包含 `0x100` 时三载体报 `X11-PROTOCOL-002`，退出 2，零事件。用 C 批混合归档原件核对 `0xa7` 的完整黄金和释放事件。`0xa6`、`0xa5`、`0xa3`、`0x87`、`0x27` 逐位缺失各报 026，退出 2，旧默认 `0x7f` 缺 environment 也在预检阶段拒绝。先写文件再调用未授权 `env.set` 的对照中，源码 VM 和 `.xiaoc` 保留前一条已提交的文件，`.xar` 预检阻止该文件创建。源码和 `.xiaoc` 的表现是本批对“用户代码前拒绝”判据的实测缺口。[C 批混合归档原件](logs/c/replays.zip) · [D 批掩码逐位对照](logs/d/cases.zip)

| 原生入口 | 正向与负向结果 |
| --- | --- |
| C 批 `mixed`，O0/O3 | 新 argv、env、固定时钟成功，输出逐字相等，退出 0，`demo` 为空。已消费快照的修改留在运行内。 |
| C 批 `args`、`env`，O0/O3 | 参数超限、非法注入、注入超限分别为 `X09-DRIVER-005/006/007`，退出 2，零 stdout、零文件和零释放记录。 |
| C 批 `fs`，O0/O3 | 先提交 `z.txt`，随后目标冲突报 `FS_EXISTS`，退出 3，包装函数 span `63..102`。两份目标内容均保留，无暂存。 |
| C 批 `log`，O0/O3 | 完整交付退出 0。断管 `LOG_OUTPUT_FAILED` 退出 3；限流试验见下表。原生诊断保留 `stdlib.log::write` 包装调用的 span `58..94`。 |

C 批原生能力位在生成时写入产物，独立启动只接纳 argv、env 和控制字段。C 批封存文件缺少不同能力掩码及子任务 027 的程序变体。原生缺位和原生 027 使用历史证据，分别来自 B3-5C 日志 `0x00/0x02/0x20` 退出 3，以及 B3-4 原生子任务取消退出 3。D 批原生实测平台为 Windows。[B3-5C 原生授权](../entry-20261128-b3-5/REPORT-C.md) · [B3-4 原生控制](../entry-20261127-b3-4/REPORT-FIX-B.md)

## 三类运行控制与提交边界

| 场景 | 诊断和退出 | 宿主状态与释放 |
| --- | --- | --- |
| 驱动器预取消、原生 spawn 前取消 | `X09-DRIVER-001`，退出 2；与已到截止同时出现时先报告取消。 | 零用户输出，VM 未生成探针文件。 |
| VM 在 `sleep` 安全点取消或到运行截止 | 源码驱动边界 `X09-DRIVER-001/002`，退出 2；归档内部 VM 为 `RunResult::Cancelled`。 | 文件屏障 `control.txt` 已提交。归档 VM 的 `finally` 只执行一次，取消和截止的释放序列相等，含 `unmatched_error` 退出边。 |
| 归档服务的 `Cancel` 帧 | 请求得到 `accepted: true`；运行终局 `X11-PROTOCOL-005`，退出 2。 | 已提交的 `control.txt` 仍可读。服务响应无 VM 事件，直接归档运行器保留上述释放事件。 |
| 源码、`.xiaoc`、`.xar` 启动截止 | `timeout_ms: 0` 报 `X09-DRIVER-002`，退出 2。 | 无事件、无调用区间、无文件或日志变化。 |
| 原生管道部分写入后取消 | `X09-DRIVER-001`，退出 2。 | 保留新增的 7 字节及原管道内容。两档的运行级中断各交付同一组 9 条强引用释放记录。 |
| 原生管道饱和时运行截止 | `X09-DRIVER-002`，退出 2。 | 原管道 4,096 字节保持，新增 0 字节。 |
| 原生管道写入后到十秒操作期限 | `LOG_TIMEOUT`，退出 3。 | 两档各保留已写 7 字节，18 条释放记录逐项等于相同产物的断管轨迹。 |
| 文件暂存中的取消和十秒操作期限 | Runtime 分别交付 `001` 控制和 `FS_TIMEOUT`。 | 观察到部分暂存后中断，旧目标保留、暂存删除。人为制造清理失败时，`001` 仍是主控制结果，附带 `FS_IO_FAILED` 含 `os_error`。 |
| 已提交环境值后中断下一次 set 或 unset | Runtime 交付 `001/002`，在视图线性化前退出。 | 已提交值 `committed` 仍可读，宿主变量不变。 |
| 排队任务取消 | 源码、`.xiaoc`、`.xar` 的 `wait` 报 `X06-RUNTIME-027`，退出 3，保留调用 span。 | 排队任务没有执行，探针文件未创建。 |

共享日志 Runtime 的受控短写探针复现 `002 → 026 → 012 → LOG_LIMIT_EXCEEDED → 运行控制 → 交付`。前四种拒绝的控制回调计数和输出均为零。中断和断管仅保留实际交付的前缀。C 批 LLVM 在状态分派前逆序归还日志的三个借读槽，进程 TSV 保留实际释放轨迹。[控制探针](../../../../../core/rust/crates/xiao-driver/tests/20o_b3_carrier/control_boundaries.rs) · [原生管道探针](../../../../../core/rust/crates/xiao-driver/tests/20o_b3_carrier/control_pipe_windows.rs)

## 两项差异结论

- **A 批 `utc_now` 移除属于官方限定成员的诊断缺陷。** 选择导入在前端检查符号并报 `X05-MODULE-005`，退出 1。限定调用先输出 `before member`，再由 VM 报 `X06-RUNTIME-012`，退出 3。普通文件模块的限定成员在 `resolve_member_chain` 检查导出，官方桥接的 `standard_library_import_diagnostics` 只遍历导入语句，遗漏已知模块限定访问的缺符号检查。用 C 批发布核心在独立目录复现两条官方拼写，并确认本地文件模块对照仍在前端报 005。[A 批原件](README-A.md#限定成员和普通包的现行行为) · [模块诊断契约](../../../../UseDocs/language/modules/errors.md) · [官方导入检查](../../../../../core/rust/crates/xiao-driver/src/frontend.rs) · [文件模块解析](../../../../../core/rust/crates/xiao-modules/src/resolver.rs) · [短路径](logs/d/lang-member-short-isolated.json) · [长路径](logs/d/lang-member-long-isolated.json) · [本地对照](logs/d/lang-member-local-isolated.json)
- **B 批动态间接调用绑定需语言批裁定。** 公开传参规则要求拒绝未知关键字、重复绑定和缺少必填项。间接调用确有函数签名，VM 跳过无对应槽的参数，重复槽由末次写入覆盖，缺参到读寄存器时才报 `X06-RUNTIME-001`。C 批发布核心对两条导入路径复现相同输出和退出码。动态调用应何时拒绝以及使用哪个诊断码归语言批裁定。[B 批原件](README-B.md#动态实参绑定的契约差异) · [传参规则](../../../../UseDocs/language/functions/calls.md) · [VM 绑定](../../../../../core/rust/crates/xiao-vm/src/semantics/call_arguments.rs) · [间接绑定复跑](logs/d/lang-dynamic-arity-std.json) · [缺参复跑](logs/d/lang-dynamic-missing-std.json)

## 命令与退出码

PowerShell 7.6.10 下执行。Cargo 命令在 `core/rust` 执行，Bun 和 Git 门禁在仓库根执行。设置 `XIAO_B3_6D_NATIVE` 指向解包的 `windows-native.zip` 中的 `native` 目录，`XIAO_B3_6D_ARCHIVE` 指向解包的 `replays.zip` 中的 `windows/mixed/main.xar`，`XIAO_B3_6D_EVIDENCE` 指向独占任务根。每份 JSON 记录命令参数、环境、退出码和原始 stdout/stderr 的 SHA-256。[最终执行环境](logs/d/carrier-d-final.json) · [原生解包](logs/d/extract-c.json) · [归档解包](logs/d/extract-c-archives.json)

~~~powershell
cargo +1.96.0 test --locked -p xiao-driver --test 20o_b3_carrier -- carrier_capabilities_and_run_control --exact --nocapture
cargo +1.96.0 test --locked --workspace
cargo +1.96.0 clippy --locked --workspace --all-targets -- -D warnings
cargo +1.96.0 fmt --all -- --check
bun run check:docs
bun run check:layout
bun run check:coverage -- --rust-adapter <C 批适配器路径>
cmd /c git diff --check
~~~

| 执行 | 退出码与原件 |
| --- | --- |
| D 精确入口 | 0，1 通过、0 失败、0 忽略。[命令](logs/d/carrier-d-final.json) · [stdout](logs/d/carrier-d-final.stdout.log) · [stderr](logs/d/carrier-d-final.stderr.log) |
| A、B、C 精确回归 | 各 0，各 1 通过、0 失败、0 忽略。[A](logs/d/carrier-a.json) · [B](logs/d/carrier-b.json) · [C 归档回放](logs/d/carrier-c.json) |
| C 原生执行回归 | 0，封存 O0/O3 的 28 次预期成功和 2 次预期退出 3 均通过，重新计算映像和 map 摘要。[命令](logs/d/carrier-c-native-sealed-retry.json) · [原生回放原件](logs/d/c-native-replay.zip) |
| 工作区测试 | 0，共 201 组，1,859 项通过、0 项失败、70 项忽略、26 项筛选。[命令](logs/d/workspace-final.json) · [stdout](logs/d/workspace-final.stdout.log) · [stderr](logs/d/workspace-final.stderr.log) |
| Clippy、fmt | 各 0。[Clippy](logs/d/clippy-retry.json) · [fmt](logs/d/fmt-final.json) |
| 文档、目录、覆盖率 | 各 0。覆盖率 12,688/14,071（90.17%），公共 API 6,281/6,281（100%）。[文档](logs/d/docs.json) · [目录](logs/d/layout.json) · [覆盖率](logs/d/coverage.json) |
| `git diff --check` | 0，临时索引包含新增代码和回执的检查也退出 0。[工作区](logs/d/diff-worktree.json) · [临时索引](logs/d/diff-candidate.json) |

## 失败与重试

- 精确入口第 1 至 12 次退出 101。首轮修正参数快照构造，随后按协议类型读取诊断字段和产物调用 span。CLI 超限探针触发事件缓冲上限，提高该样本的采集容量后保持零丢失判据。归档中断对账 `unmatched_error` 退出边。Windows 暂存文件改由打开的句柄读取大小。原生重试修正 32 位十六进制握手值、标准库包装区间及 LLVM 日志调用个数，并按实际释放动作核对 TSV。第 13 次通过。[首轮编译](logs/d/carrier-d-attempt1.stderr.log) · [事件上限](logs/d/carrier-d-attempt5.stderr.log) · [暂存观察](logs/d/carrier-d-attempt8.stderr.log) · [原生释放](logs/d/carrier-d-attempt12.stderr.log)
- 追加 C 批封存归档后的第 14 次退出 101。正例移除额外的枚举探针文件后，黄金对账通过。第 15 次与工作区测试同时访问同名测试映像，Windows 链接报 LNK1104。等待工作区结束后重跑，精确入口退出 0。[第 14 次](logs/d/carrier-d-attempt14.json) · [第 15 次](logs/d/carrier-d-attempt15.json) · [最终复跑](logs/d/carrier-d-final.json) · [失败场景原件](logs/d/case-attempts.zip)
- 覆盖率首轮为 89.76%，退出 1，补充新测试声明的文档后重跑通过。Clippy 首轮退出 101，因为 `std::io::pipe` 高于项目 MSRV 1.85。改用本机回环连接后退出 0。[覆盖率首轮](logs/d/coverage-initial.json) · [Clippy 首轮](logs/d/clippy.json)
- A 批补测首轮共享项目目录，已存在的选择导入样本使限定调用被项目诊断提前拦下。独占目录复跑重现 A 批结果。C 原生封存回归首轮用 Python stdout 管道，日志样本报 `LOG_TIMEOUT`。复跑把 stdout 和 stderr 指向独立文件，30 次均匹配原件。[A 批补测首轮](logs/d/lang-member-short.json) · [C 封存回归首轮](logs/d/carrier-c-native-sealed.json) · [C 封存回归复跑](logs/d/carrier-c-native-sealed-retry.json)
