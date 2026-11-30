# 20O-B3-6B 类型、IR 与 TAC 验收

Windows 精确入口 `carrier_types_ir_tac` 通过 1 项，失败 0、忽略 0。两条导入合计通过 60 条静态调用、212 条静态拒绝和 28 条动态实参拒绝。18 份同源样本各通过两种 TAC 编码宽度的生产验证与往返。动态被调值的实参绑定差异见下文。
[测试入口](../../../../../core/rust/crates/xiao-driver/tests/20o_b3_carrier.rs) ·
[断言实现](../../../../../core/rust/crates/xiao-driver/tests/20o_b3_carrier/types_ir_tac.rs) ·
[精确入口原始输出](logs/b/carrier-verified.stdout.log)

## 入口身份

- B 批从 `5d691a2982ab5cc51a8a787d9c1b17d8d7a4b939` 开始，tree 为
  `6da9eb9aa907df44a56b147faa16f2fed01514e8`。测试直接复用 A 的六模块导出清单、样本实参和两条导入前缀。
  [B3-6 规划](../../../20o-b3-6-carrier-plan.md) · [A 批入口与 16 导出](README-A.md)
- 沿用 A 记录的生成器 28、归档索引 1.1、Runtime ABI 1.20、标准库接口 1。`core/rust/Cargo.lock`
  的 Git blob 为 `52c66f63f114c40da4a6fe10b1dd77e761d3904e`，工作区 SHA-256 为
  `bf213bd5be054be6d0da544d0c7417bab3844581528c024bb521459a07fcac90`。B3-0E 清单的 SHA-256 为
  `25665474f2f3df3783f19e244d6151b46f4c690c5cc4fc3d7ceb050656543f6a`。
  [冻结夹具清单](../entry-20261124-b3-0e/tutorials.json)
- Windows 使用 PowerShell 7.6.10、Rust 1.96.0 `x86_64-pc-windows-msvc`，工作目录下的
  `target/b3-6b-5d691a29` 持有 B 批独占 Cargo target 与 Xiao 缓存。Rust 测试档优化级别为 1，调试信息为 0。
  [Rust 身份](logs/b/rust.stdout.log) · [Bun 版本](logs/b/bun.stdout.log) · [测试构建环境](logs/b/carrier-verified.json)

## 导出矩阵

表中位置、命名和静态拒绝数均为单条路径的实测结果。`std.<module>`、`stdlib.<module>` 独立完成整份矩阵。命名实参按形参声明的逆序传入，逐项核对 IR 实参名称、TAC 实参求值顺序和标准库函数 TAC 签名中的形参顺序。两个零参函数使用空实参列表，并验证多余位置实参与未知命名实参被拒绝。
[time、args、cli 契约](../entry-20261123-b3-0b/contract-draft.md) ·
[fs、env、log 契约](../entry-20261123-b3-0c/contract-draft.md) ·
[intrinsic 声明](../../../../../core/rust/crates/xiao-intrinsics/intrinsics.json)

| 规范模块导出 | 冻结形参 → IR 返回 | intrinsic 与效果 | 能力 | 位置 / 命名 / 静态拒绝 |
| --- | --- | --- | --- | --- |
| `time.utc_now` | `str unit` → `int` | 49，读墙钟 | clock `0x02` | 1 / 1 / 6 |
| `time.monotonic` | `str unit` → `int` | 50，读单调钟 | clock `0x02` | 1 / 1 / 6 |
| `time.format_utc` | `int unix_time, str unit` → `str` | 51，分配字符串 | `0x00` | 1 / 1 / 8 |
| `time.sleep` | `int duration, str unit` → `none` | 52，等待 | clock `0x02` | 1 / 1 / 8 |
| `args.program_name` | `()` → `str` | 53，读运行参数 | process `0x04` | 1 / — / 2 |
| `args.argv` | `()` → `[str]` | 54，读运行参数 | process `0x04` | 1 / — / 2 |
| `cli.split_terminator` | `[str] values` → `[[str]]` | Xiao 数组构造与分配 | `0x00` | 1 / 1 / 6 |
| `fs.write_text` | `str path, str text, bool overwrite` → `none` | 55，写文件系统 | filesystem `0x01` | 1 / 1 / 10 |
| `fs.list_dir` | `str path` → `[str]` | 56，读文件系统并分配 | filesystem `0x01` | 1 / 1 / 6 |
| `fs.remove` | `str path` → `none` | 57，写文件系统 | filesystem `0x01` | 1 / 1 / 6 |
| `fs.rename` | `str source, str destination, bool overwrite` → `none` | 58，写文件系统 | filesystem `0x01` | 1 / 1 / 10 |
| `fs.metadata` | `str path` → `dict<str, int>` | 59，读文件系统并分配 | filesystem `0x01` | 1 / 1 / 6 |
| `env.get` | `str name` → `[str]`，零项或一项 | 60，读运行环境并分配 | environment `0x80` | 1 / 1 / 6 |
| `env.set` | `str name, str value` → `none` | 61，写运行环境 | environment `0x80` | 1 / 1 / 8 |
| `env.unset` | `str name` → `bool` | 62，写运行环境 | environment `0x80` | 1 / 1 / 6 |
| `log.write` | `str level, str message, str target` → `none` | 63，读钟并写 stdout | clock + stdout `0x22` | 1 / 1 / 10 |

| 验收项 | 验证及结果 |
| --- | --- |
| 静态调用与区间 | 每条路径 16 个位置调用、14 个命名调用通过。两条路径各有 106 条拒绝，合计缺参 28、多余位置实参 32、未知命名实参 32、重复绑定 28、位置错型 46、命名错型 46。每次前端拒绝都匹配 `X04-TYPE-002` 与对应消息键。缺参诊断指向完整调用，其余主区间指向出错实参。原始输出逐条保存调用区间和主区间，均为 UTF-8 半开字节区间。 |
| 动态实参类型 | 每条路径的 14 个有参导出各注入一次动态错型值。IR 结果和 TAC 目标槽仍遵循公开签名，VM 报 `X06-RUNTIME-002`，调用栈携带应用调用的完整区间。 |
| 静态返回形状 | `args.argv`、`fs.list_dir`、`env.get` 为元素 `str`、长度未知的数组。纯 Xiao 的 `cli.split_terminator` 外层在 IR 逐位置保存两个 `[str]`，TAC 的 `NewArray` 接收两个对象槽。模块 TAC 函数签名保留完整形状，调用结果均用 `ObjHandle`。`fs.metadata` 的开放字典条目保存 `int` 值类型。可选查找的零项和单个空串由环境回归直接验证。`env.get` 的签名使用同一个 `[str]`。 |
| 动态被调值 | 对上述五个容器导出，各将公开函数值从异构数组取出再调用。函数值原来的签名保留返回形状，间接调用的 IR 结果与 TAC 目标槽均为 `Dynamic`。两条导入共 10 份样本。 |
| 效果、借读与所有权 | 从 IR 实际 `IntrinsicCall` 的 ID 查声明表，核对效果、能力枚举与位；一并核对 TAC 指令 ID、参数寄存器顺序和结果类别。作用域释放计划覆盖对象形参，形参无逃逸或返回转移。七个对象结果的临时值槽标记 `returned`，返回边转移该槽。CLI 的两组通过语言数组指令交付。 |
| `shared_mut` | 用 `time.format_utc` 的返回字符串建立 `shared_mut<str>`。对 `current_runtime()`，IR 的来源和目标 Runtime 相等，任务及线程标记、传递值槽和清理顺序与调用一致。换为 `runtime_create()` 后以 `X06-LIFETIME-008` 拒绝并指向 `spawn` 调用。 |
| intrinsic 编号 | 49–63 的 15 个 ID 逐项对应活动声明，64–99 共 36 个 ID 无声明，100 为 `__reserved_100` 墓碑。以 64 和 100 替换克隆 TAC 的调用签名，`verify_production` 返回 `X09-BYTECODE-002`。生产 VM 入口返回 `X07-FATAL-006`，指令数、用户输出、加载事件和丢弃事件均为 0。 |
| 同源往返 | 两份应用调用矩阵、六份生产加载器编译的官方模块与十份动态被调值样本各用同一份 IR 降低并执行 `verify_production`。各以 `Leb128` 和 `FixedU16` 编码、从字节解码、复验、重编码，共 36 次。每次解码的 TAC 对象相等，同宽度重编码 SHA-256 一致。日志保留源码、IR JSON 和两次 TAC 编码的摘要，另附两份应用矩阵的完整源码。 |

[逐项原件与摘要](logs/b/carrier-verified.stdout.log) ·
[生产验证器](../../../../../core/rust/crates/xiao-bytecode/src/verify.rs) ·
[环境回归](logs/b/20o_b3_env.stdout.log)

## 动态实参绑定的契约差异

选择导入的直接调用按签名校验必填、额外和命名实参。经异构数组取得动态函数值时，两条导入的 VM 均接受多余位置参数、未知命名参数与重复绑定。下列程序的三行 stdout 分别为 `1970-01-01T00:00:00.000Z`、`1970-01-01T00:00:00.000000000Z`、`1970-01-01T00:00:00.000Z`，退出 0。重复送入 `unit` 时末次绑定生效。
[短路径命令](logs/b/dynamic-arity-std.json) · [短路径 stdout](logs/b/dynamic-arity-std.stdout.log) ·
[长路径命令](logs/b/dynamic-arity-stdlib.json) · [长路径 stdout](logs/b/dynamic-arity-stdlib.stdout.log)

```xiao
from std.time import format_utc
for call in [format_utc, 0]
    print(call(0, "ms", 123))
    print(call(unit = "ns", unix_time = 0, unknown = 123))
    print(call(0, "ns", unit = "ms"))
    break
```

将循环体改成 `print(call(0))` 和 `break` 后，两条路径都在运行期以
`X06-RUNTIME-001` 报告寄存器 1 为空，退出 3。把首行的 `std.time` 换成 `stdlib.time` 即可复现长路径。
从仓库根运行 `bun cli/ts/src/main.ts run <样本路径>`，设置 `XIAO_CORE_PATH` 指向 B 批构建的 `xiao-core.exe`，
`XIAO_STDLIB_ROOT` 指向仓库的 `stdlib`。动态被调值的绑定规则待调度中枢裁定。
[短路径缺参命令](logs/b/dynamic-missing-std.json) · [短路径 stderr](logs/b/dynamic-missing-std.stderr.log) ·
[长路径缺参命令](logs/b/dynamic-missing-stdlib.json) · [长路径 stderr](logs/b/dynamic-missing-stdlib.stderr.log) ·
[VM 参数绑定实现](../../../../../core/rust/crates/xiao-vm/src/semantics/call_arguments.rs)

## 命令、退出码与原始日志

Cargo 命令在 `core/rust` 执行，其余在仓库根执行。命令记录包含工作目录、环境、起始时刻、进程退出码以及原始 stdout 和 stderr 的长度、SHA-256。

| 命令 | 结果 | 原始证据 |
| --- | --- | --- |
| `cargo +1.96.0 test --locked -p xiao-driver --test 20o_b3_carrier -- carrier_types_ir_tac --exact --nocapture` | 0，1 通过、0 失败、0 忽略 | [命令](logs/b/carrier-verified.json) · [stdout](logs/b/carrier-verified.stdout.log) · [stderr](logs/b/carrier-verified.stderr.log) |
| `cargo +1.96.0 test --locked -p xiao-driver --test 20o_b3_carrier -- carrier_imports_exports_and_isolation --exact --nocapture` | 0，1 通过、0 失败、0 忽略 | [命令](logs/b/carrier-a-final.json) · [stdout](logs/b/carrier-a-final.stdout.log) |
| `cargo +1.96.0 test --locked -p xiao-driver --test 20o_b3_log_vm -- --nocapture` | 0，6 通过、0 失败 | [命令](logs/b/20o_b3_log_vm.json) · [stdout](logs/b/20o_b3_log_vm.stdout.log) |
| `cargo +1.96.0 test --locked -p xiao-driver --test 20o_b3_env -- --nocapture` | 0，7 通过、0 失败、8 忽略 | [命令](logs/b/20o_b3_env.json) · [stdout](logs/b/20o_b3_env.stdout.log) |
| `cargo +1.96.0 test --locked -p xiao-driver --test 20o_b3_args_cli -- --nocapture` | 0，7 通过、0 失败 | [命令](logs/b/20o_b3_args_cli.json) · [stdout](logs/b/20o_b3_args_cli.stdout.log) |
| `cargo +1.96.0 test --locked --workspace` | 0，201 组共 1,857 通过、0 失败、69 忽略、26 筛选 | [命令](logs/b/workspace-final.json) · [stdout](logs/b/workspace-final.stdout.log) · [stderr](logs/b/workspace-final.stderr.log) |
| `cargo +1.96.0 clippy --locked --workspace --all-targets -- -D warnings` | 0 | [命令](logs/b/clippy-final.json) · [stderr](logs/b/clippy-final.stderr.log) |
| `cargo +1.96.0 fmt --check` | 0 | [命令](logs/b/fmt-final.json) |
| `bun run check:docs` | 0 | [命令](logs/b/docs.json) · [stdout](logs/b/docs.stdout.log) |
| `bun run check:layout` | 0 | [命令](logs/b/layout-verified.json) · [stdout](logs/b/layout-verified.stdout.log) |
| `cargo +1.96.0 build --locked -p xiao-doc-coverage-rust`，再运行 `bun run check:coverage` | 均为 0，总体 12,581/13,964（90.10%），公共 API 6,275/6,275 | [适配器构建](logs/b/coverage-adapter.json) · [命令](logs/b/coverage-final.json) · [stdout](logs/b/coverage-final.stdout.log) |
| `cmd /c git diff --check`，临时索引再执行 `cmd /c git diff --cached --check` | 均为 0 | [工作区](logs/b/diff-check.json) · [含新增文件](logs/b/diff-check-candidate-verified.json) |

## 失败与重试

精确入口第 1–6 次退出 101，第 7 次及后续复跑均退出 0。

| 次数 | 原因与处理 | 原始证据 |
| --- | --- | --- |
| 1 | 从 crate 根导入 `ArgKind` 失败，改用 `xiao_bytecode::tac`。 | [命令](logs/b/carrier-attempt1.json) · [stderr](logs/b/carrier-attempt1.stderr.log) |
| 2 | CLI 返回数组的外层按两个位置存储，按实际 IR 断言两个 `[str]`。 | [命令](logs/b/carrier-attempt2.json) · [stderr](logs/b/carrier-attempt2.stderr.log) |
| 3 | CLI 输入字面量也按位置保存三个 `str`，补充该表示的断言。 | [命令](logs/b/carrier-attempt3.json) · [stderr](logs/b/carrier-attempt3.stderr.log) |
| 4 | `spawn` 同时登记任务和线程边界，修正 `shared_mut` 检查。 | [命令](logs/b/carrier-attempt4.json) · [stderr](logs/b/carrier-attempt4.stderr.log) |
| 5 | 生产验证器的错误路径为 `program`，调用签名索引在消息内，分别断言。 | [命令](logs/b/carrier-attempt5.json) · [stderr](logs/b/carrier-attempt5.stderr.log) |
| 6 | VM 在验证失败后仍上报一条指标，补充指令数为 0 的断言。 | [命令](logs/b/carrier-attempt6.json) · [stderr](logs/b/carrier-attempt6.stderr.log) |
| 7 | 拒绝验证通过，随后补充 CLI 外层数组的两个对象槽断言。 | [命令](logs/b/carrier-attempt7.json) · [对象槽复跑](logs/b/carrier-final.json) |

目录门禁两轮均以 `A0-LAYOUT-001` 退出 1，先补测试目录的 README，再登记工程期，第三轮退出 0。
覆盖率首轮为 12,561/13,964（89.95%），退出 1。补齐新增声明的文档注释后达到 90.10%，重跑退出 0。
[目录首轮](logs/b/layout.stdout.log) · [目录次轮](logs/b/layout-final.stdout.log) ·
[目录通过](logs/b/layout-verified.json) · [覆盖率首轮](logs/b/coverage.json) · [覆盖率通过](logs/b/coverage-final.json)

临时索引的差异检查首轮退出 2，报告两份 CLI 原始 stderr 中状态表的右侧补位空格。
第二轮退出 2，因为首轮诊断逐字回显了同样的空格。在 B 的日志属性中为原始状态表和回显保留行尾空格后，第三轮退出 0。
[首轮命令](logs/b/diff-check-candidate.json) · [首轮诊断](logs/b/diff-check-candidate.stdout.log) ·
[第二轮命令](logs/b/diff-check-candidate-final.json) · [第三轮命令](logs/b/diff-check-candidate-verified.json)
