# 20O-B3-6A 双路径、导出与移除验收

Windows 精确入口 `carrier_imports_exports_and_isolation` 通过 1 项，失败 0、忽略 0。
六模块的 16 个本地函数导出完成双路径对账。选择导入、移除和包隔离通过断言。
限定成员缺失的现行运行期行为另有两条 CLI 复现。
[测试源码](../../../../../core/rust/crates/xiao-driver/tests/20o_b3_carrier.rs) ·
[精确入口 stdout](logs/a/carrier-attempt9.stdout.log) · [命令与退出码](logs/a/carrier-attempt9.json)

## 入口身份

- 开工时 HEAD 为 `897584df82759b4025173fdc2c50e43478a982c7`，tree 为
  `3030bd43fcb9461e2a2fae79fa9aa395f9377d8d`。期间工作区 HEAD 前进到
  `ab302002e042716567ed50aa5d59e1c72031304f`，tree 为 `d33d315d07dcf72536b8978757f8c3440ea627b1`。
  该提交只在 22C 取消用例失败时追加释放事件日志。精确入口和最终门禁以 `ab302002` 加本批工作区为准。
  [B3-6A 规划](../../../20o-b3-6-carrier-plan.md) · [B3 总规划](../../../20o-b3-host-libraries-plan.md)
- 六份真实归档解码均为生成器 28、索引 1.1、Runtime ABI 最低及最高 1.20、标准库接口 1。
  `core/rust/Cargo.lock` 的 Git blob 为 `52c66f63f114c40da4a6fe10b1dd77e761d3904e`，
  工作区 SHA-256 为 `bf213bd5be054be6d0da544d0c7417bab3844581528c024bb521459a07fcac90`。
- 工具链为 PowerShell 7.6.10、Rust 1.96.0 `x86_64-pc-windows-msvc`、Bun 1.4.0 和
  Microsoft LINK 14.51.36256.0。机器的 Clang 与 LLVM 均为 22.1.2，对应 GNU 目标。LLVM 用例调用静态降低 API。
  Rust 测试优化级别为 1，调试信息为 0。驱动测试依赖启用 Runtime 的 `test-failpoints` 以注入固定时钟。
  子进程在独立 `XIAO_STDLIB_ROOT`、`XIAO_HOME` 与 cwd 中操作。
  [Rust](logs/a/rust.stdout.log) · [Clang](logs/a/clang.stdout.log) · [LLVM](logs/a/llvm.stdout.log) · [LINK](logs/a/linker.stdout.log)
- 冻结清单逐项对账产品源码、首导入替换后的源码、黄金与已有输入的 UTF-8/LF 长度和 SHA-256。
  清单文件 SHA-256 为 `25665474f2f3df3783f19e244d6151b46f4c690c5cc4fc3d7ceb050656543f6a`。
  六个 registry 条目均为 `planned`，各自登记对应的 `stdlib/<module>.xiao`。
  [B3-0E 清单](../entry-20261124-b3-0e/tutorials.json) · [模块登记](../../../../module-registry.json)

## 16 个导出逐项对账

两条路径独立编译，IR 接口的精确导出集合一致。15 个包装器各有一条 intrinsic 调用，按下表顺序转发同名位置参数，
编号对应的声明均为 `active`。`cli.split_terminator` 返回由两个分组变量构成的语言数组，冻结黄金覆盖分组结果。
[intrinsic 声明](../../../../../core/rust/crates/xiao-intrinsics/intrinsics.json)

| 规范导出 | 源码签名 | 函数体调用形状 | 源码 |
| --- | --- | --- | --- |
| `stdlib.time.utc_now` | `(str unit) -> int` | 返回 `os_time_utc_now(unit)`，49 | [time.xiao](../../../../../stdlib/time.xiao#L1) |
| `stdlib.time.monotonic` | `(str unit) -> int` | 返回 `os_time_monotonic(unit)`，50 | [time.xiao](../../../../../stdlib/time.xiao#L4) |
| `stdlib.time.format_utc` | `(int unix_time, str unit) -> str` | 返回 `os_time_format_utc(unix_time, unit)`，51 | [time.xiao](../../../../../stdlib/time.xiao#L7) |
| `stdlib.time.sleep` | `(int duration, str unit) -> none` | 调用 `os_time_sleep(duration, unit)`，52 | [time.xiao](../../../../../stdlib/time.xiao#L10) |
| `stdlib.args.program_name` | `() -> str` | 返回 `os_args_program_name()`，53 | [args.xiao](../../../../../stdlib/args.xiao#L1) |
| `stdlib.args.argv` | `() -> [str]` | 返回 `os_args_argv()`，54 | [args.xiao](../../../../../stdlib/args.xiao#L4) |
| `stdlib.cli.split_terminator` | `([str] values)`，推导为 `[[str]]` | 向 `before`、`after` 追加，返回 `[before, after]` | [cli.xiao](../../../../../stdlib/cli.xiao#L1) |
| `stdlib.fs.write_text` | `(str path, str text, bool overwrite) -> none` | 调用 `os_fs_write_text(path, text, overwrite)`，55 | [fs.xiao](../../../../../stdlib/fs.xiao#L1) |
| `stdlib.fs.list_dir` | `(str path) -> [str]` | 返回 `os_fs_list_dir(path)`，56 | [fs.xiao](../../../../../stdlib/fs.xiao#L4) |
| `stdlib.fs.remove` | `(str path) -> none` | 调用 `os_fs_remove(path)`，57 | [fs.xiao](../../../../../stdlib/fs.xiao#L7) |
| `stdlib.fs.rename` | `(str source, str destination, bool overwrite) -> none` | 调用 `os_fs_rename(source, destination, overwrite)`，58 | [fs.xiao](../../../../../stdlib/fs.xiao#L10) |
| `stdlib.fs.metadata` | `(str path) -> dict<str, int>` | 返回 `os_fs_metadata(path)`，59 | [fs.xiao](../../../../../stdlib/fs.xiao#L13) |
| `stdlib.env.get` | `(str name) -> [str]` | 返回 `os_env_get(name)`，60 | [env.xiao](../../../../../stdlib/env.xiao#L1) |
| `stdlib.env.set` | `(str name, str value) -> none` | 调用 `os_env_set(name, value)`，61 | [env.xiao](../../../../../stdlib/env.xiao#L4) |
| `stdlib.env.unset` | `(str name) -> bool` | 返回 `os_env_unset(name)`，62 | [env.xiao](../../../../../stdlib/env.xiao#L7) |
| `stdlib.log.write` | `(str level, str message, str target) -> none` | 调用 `os_log_write(level, message, target)`，63 | [log.xiao](../../../../../stdlib/log.xiao#L1) |

## 双路径与隔离

| 短路径 | 长路径和规范身份 | 两条源码 VM 黄金字节数 | 混合 VM 与归档 |
| --- | --- | --- | --- |
| `std.time` | `stdlib.time` | 80 / 80，均退出 0 | 各加载 1 次，退出 0 |
| `std.args` | `stdlib.args` | 54 / 54，均退出 0 | 各加载 1 次，退出 0 |
| `std.cli` | `stdlib.cli` | 58 / 58，均退出 0 | 各加载 1 次，退出 0 |
| `std.fs` | `stdlib.fs` | 32 / 32，均退出 0 | 各加载 1 次，退出 0 |
| `std.env` | `stdlib.env` | 55 / 55，均退出 0 | 各加载 1 次，退出 0 |
| `std.log` | `stdlib.log` | 103 / 103，均退出 0 | 各加载 1 次，退出 0 |

两条路径分别与黄金逐字节比较。time 和 fs 冻结样例还加载 `stdlib.text`、`stdlib.os`，
fs 样例运行后 `demo` 目录为空。混合用例同时调用两条选择导入、无别名模块和有别名模块。
每份归档只有一条规范标准库依赖和一个应用字节码对象，解码检查确认官方函数体未内嵌。
删除应用源码后归档回放成功。
[模块身份归一](../../../../../core/rust/crates/xiao-standard-library/src/lib.rs) ·
[双路径及回放日志](logs/a/carrier-attempt9.stdout.log)

普通包 `std` 提供六个同名叶模块，并声明与各官方模块同名的函数，初始化会打印标记。
官方两种导入只加载对应的 `stdlib.<module>`，包初始化事件和标记均为零。普通包 `carrier` 的
`carrier.<module>.package_value` 正常读出 99，事件显示一个 `package:carrier.<module>` 和一个
`stdlib.<module>`。将普通包根设为保留名称 `stdlib` 时，两种导入均在源码阶段被拒绝。
[普通包规范](../../../../UseDocs/language/modules/imports.md) · [隔离日志](logs/a/carrier-attempt9.stdout.log)

## 拒绝与移除

| 用例 | 实测数量 | 诊断与退出 | 可观察结果 |
| --- | --- | --- | --- |
| 缺模块的选择导入 | 6 模块 × 2 路径 | `X05-MODULE-004`，退出 1 | 诊断含 `stdlib.<module>`，事件和用户输出为零 |
| 缺函数的选择导入 | 16 导出 × 2 路径 | `X05-MODULE-005`，退出 1 | 诊断指向规范模块，事件和用户输出为零 |
| 导入后引用未声明的 `wrong_alias` | 6 模块 × 2 路径 | `X02-TYPE-001`，退出 1 | 未定义名称，事件和用户输出为零 |
| 普通包占用 `stdlib` 根 | 6 模块 × 2 路径 | `X05-MODULE-003`，退出 1 | 保留根冲突，事件和用户输出为零 |
| 直接 VM 缺官方加载器 | 6 份混合 IR | `X06-RUNTIME-012` | VM API 返回可恢复错误，零用户输出、零依赖加载 |
| 删除一个官方模块的源码后运行克隆 IR | 6 份混合 IR | `X06-RUNTIME-012`，退出 3 | VM 查找 `stdlib.<module>` 失败，零用户输出、零依赖加载 |
| 从官方源码删一个导出后运行预先编译的 IR | 16 导出 × 2 路径 | `X06-RUNTIME-012`，退出 3 | 加载规范模块后报告缺 `ascii:<name>`，零用户输出 |
| 从克隆 IR 删除官方函数体后尝试原生静态降低 | 16 导出 × 2 路径 | `CodegenError::Unsupported` | 诊断含规范全名和精确导入 span，调用在 API 内结束 |
| 删除一个官方模块的源码后回放真实归档 | 6 份混合归档 | `X17-XAR-008`，退出 2 | 归档预检拒绝规范标准库依赖，尚未进入 VM |
| 恢复该官方源码后回放同一归档 | 6 份混合归档 | 退出 0 | 归档字节一致，加载规范模块 1 次，输出恢复 |

源码拒绝用例在导入之前放置输出探针，并要求响应没有 VM 指标。已有 IR 在 VM 中会产生入口加载事件，
官方依赖加载从该事件之后计数。68 条源码拒绝与 32 条 LLVM span 均逐条登记。
[拒绝与恢复日志](logs/a/carrier-attempt9.stdout.log)

### 限定成员和普通包的现行行为

隔离复制 `stdlib/time.xiao`，从副本只删除 `utc_now`。下列源码经 CLI 执行时，
`std` 和 `stdlib` 两条路径均先输出 `before member`，随后 VM 报 `X06-RUNTIME-012` 并退出 3。
选择导入的 `X05-MODULE-005` 校验发生在导入语句，限定成员缺失由 VM 报错。
本批记录这项语义差异与复现。
[短路径命令](logs/a/qualified-missing-std-retry.json) · [短路径 stdout](logs/a/qualified-missing-std-retry.stdout.log) ·
[短路径 stderr](logs/a/qualified-missing-std-retry.stderr.log) · [长路径命令](logs/a/qualified-missing-stdlib-retry.json) ·
[长路径 stdout](logs/a/qualified-missing-stdlib-retry.stdout.log) · [长路径 stderr](logs/a/qualified-missing-stdlib-retry.stderr.log)

```xiao
print("before member")
import std.time as selected
selected.utc_now("ms")
```

在独立任务目录中将该程序保存为 `qualified_std.xiao`，令 `XIAO_STDLIB_ROOT` 指向源码副本目录，
`XIAO_CORE_PATH` 指向本批 Cargo target 的 `debug/xiao-core.exe`。从该目录执行
`bun <仓库>/cli/ts/src/main.ts run qualified_std.xiao`。将第二行换成 `import stdlib.time as selected`
并保存为 `qualified_stdlib.xiao`，用同一命令形态执行长路径。

普通环境包从延迟命名空间访问。包对照第 6 次使用 `from carrier.time import utc_now as ordinary`，
VM 查找 `project:carrier.time`，报 `X06-RUNTIME-012`、退出 3。第 7 次的 `print(carrier.env.get())`
命中动态字典同名方法检查，报 `X03-TYPE-027`、退出 1。复现后者时，在登记过的普通包 `carrier` 的
`env.xiao` 添加 `def get() -> int` 并返回 99。最终用包的独立值导出确认普通路径可用，
保留同名函数作为官方绑定的碰撞对照。
[显式导入原始诊断](logs/a/carrier-attempt6.stderr.log) · [动态 get 原始诊断](logs/a/carrier-attempt7.stderr.log)

## B1 前置与本机命令

B1 的七库 20 产品入口和 18 资源项沿用规划第四节。F10 的 721 条保留原 run 41464439400 attempt 2、
产品 `44dc9d6e` 与工具 `df27ca75`。
[B1 回归清单](../../../20o-b3-6-carrier-plan.md) · [B1 收口](../../../20o-b1-closeout.md) ·
[F10 原件](../../20o-b1-imp/rem-identity-final-41464439400/README.md)

各命令均通过 PowerShell 7.6.10 执行。每份 JSON 记录命令、工作目录、原始 stdout/stderr 文件、
SHA-256 与进程退出码。Cargo 命令在 `core/rust` 下执行，其他门禁从仓库根执行。

| 命令 | 结果 | 原始证据 |
| --- | --- | --- |
| `cargo +1.96.0 test --locked -p xiao-driver --test 20o_b3_carrier -- carrier_imports_exports_and_isolation --exact --nocapture` | 0，1 通过、0 失败、0 忽略 | [命令](logs/a/carrier-attempt9.json) · [stdout](logs/a/carrier-attempt9.stdout.log) · [stderr](logs/a/carrier-attempt9.stderr.log) |
| `cargo +1.96.0 test --locked -p xiao-driver --test 20o_b1_imp_contract -- --nocapture` | 0，9 通过、0 失败、0 忽略，覆盖 20 函数的契约矩阵 | [命令](logs/a/b1-contract-final.json) · [stdout](logs/a/b1-contract-final.stdout.log) |
| `cargo +1.96.0 test --locked -p xiao-driver --test 20o_b3_args_cli -- --nocapture` | 0，7 通过、0 失败、0 忽略 | [命令](logs/a/args-cli-final.json) · [stdout](logs/a/args-cli-final.stdout.log) |
| `cargo +1.96.0 test --locked -p xiao-driver --test 20o_b1_imp_resources` | 0，18 通过、0 失败、0 忽略 | [命令](logs/a/b1-resources.json) · [stdout](logs/a/b1-resources.stdout.log) |
| `cargo +1.96.0 test --locked -p xiao-driver --test 20o_b1_probe -- b1_capabilities_have_vm_golden_outputs --exact --nocapture` | 0，1 通过、0 失败、0 忽略 | [命令](logs/a/b1-vm-exact.json) · [stdout](logs/a/b1-vm-exact.stdout.log) |
| `pwsh -NoProfile -File tools/gates/b1-probe-guards.ps1 -BashPath D:/msys64/usr/bin/bash.exe` | 0，四路计数模拟 28/28 | [命令](logs/a/b1-guards-simulated.json) · [stdout](logs/a/b1-guards-simulated.stdout.log) |
| `cargo +1.96.0 test --locked --workspace` | 0，201 组共 1,856 通过、0 失败、69 忽略、26 筛选 | [命令](logs/a/workspace.json) · [stdout](logs/a/workspace.stdout.log) · [stderr](logs/a/workspace.stderr.log) |
| `cargo +1.96.0 clippy --locked --workspace --all-targets -- -D warnings` | 0 | [命令](logs/a/clippy.json) · [stderr](logs/a/clippy.stderr.log) |
| `cargo +1.96.0 fmt --check` | 0 | [命令](logs/a/fmt.json) |
| `bun run check:docs` | 0 | [命令](logs/a/docs-final.json) · [stdout](logs/a/docs-final.stdout.log) |
| `bun run check:layout` | 0 | [命令](logs/a/layout-final.json) · [stdout](logs/a/layout-final.stdout.log) |
| `bun run check:coverage` | 0，总体 12,556/13,939（90.08%），公共 API 6,274/6,274 | [适配器构建](logs/a/coverage-adapter.json) · [命令](logs/a/coverage.json) · [stdout](logs/a/coverage.stdout.log) |
| `cmd /c git diff --check` | 0，另用临时索引覆盖新增文件，退出 0 | [工作区命令](logs/a/diff-check.json) · [临时索引命令](logs/a/diff-check-candidate-final.json) |

## 失败与重试

精确入口第 1 至第 8 次均退出 101，修订测试后第 9 次退出 0。

| 次数 | 实际原因与处理 | 原始证据 |
| --- | --- | --- |
| 1 | 固定时钟被 `with_vm_clock` 按值消费，每次运行从冻结输入新建时钟 | [命令](logs/a/carrier-attempt1.json) · [stderr](logs/a/carrier-attempt1.stderr.log) |
| 2 | 把入口自身加载事件计入依赖，改为核对入口之后的完整加载序列 | [命令](logs/a/carrier-attempt2.json) · [stderr](logs/a/carrier-attempt2.stderr.log) |
| 3 | CLI 混合程序在默认容量下丢弃 28 个事件，测试容量提高到 4096 | [命令](logs/a/carrier-attempt3.json) · [stderr](logs/a/carrier-attempt3.stderr.log) |
| 4 | 事件容量构造方法返回请求本身，去掉多余的 `unwrap` | [命令](logs/a/carrier-attempt4.json) · [stderr](logs/a/carrier-attempt4.stderr.log) |
| 5 | 包映射顺序校验报 `X05-CACHE-008`，夹具按包根排序 | [命令](logs/a/carrier-attempt5.json) · [stderr](logs/a/carrier-attempt5.stderr.log) |
| 6 | 普通包的显式选择导入落到项目路径，改用环境包延迟命名空间 | [命令](logs/a/carrier-attempt6.json) · [stderr](logs/a/carrier-attempt6.stderr.log) |
| 7 | 动态成员 `get` 命中既有字典方法检查，包对照读取独立的 `package_value` | [命令](logs/a/carrier-attempt7.json) · [stderr](logs/a/carrier-attempt7.stderr.log) |
| 8 | 克隆 IR 的缺导出报告带 `ascii:` 键前缀，断言匹配实际键与缺失原因 | [命令](logs/a/carrier-attempt8.json) · [stderr](logs/a/carrier-attempt8.stderr.log) |

限定成员 CLI 补测首轮的文件名含连字符，两条均以 `X05-MODULE-002` 退出 1。换成下划线后得到
上文的运行期结果。LINK 版本探针 `link /?` 打印版本及用法并返回 1100。
[短路径首轮](logs/a/qualified-missing-std.json) · [长路径首轮](logs/a/qualified-missing-stdlib.json) ·
[LINK 命令](logs/a/linker.json)

文档门禁首次以 `A0-DOCS-001` 退出 1，在 B3-6A 规划行补入回执链接后通过。
临时索引纳入新增文件的首次差异检查退出 2，报告 libtest 原样输出的末尾空行。
日志目录通过 Git 属性保留原始换行和末尾空行。第一次重跑与文档门禁并行读取同一日志，
遇到 Windows 文件占用，退出 128。等待日志关闭后串行重跑，退出 0。
[文档首轮](logs/a/docs.json) · [文档重跑](logs/a/docs-retry.json) ·
[差异首轮](logs/a/diff-check-candidate.json) · [差异诊断](logs/a/diff-check-candidate.stdout.log) ·
[文件占用](logs/a/diff-check-candidate-retry.stderr.log) · [差异重跑](logs/a/diff-check-candidate-final.json)
