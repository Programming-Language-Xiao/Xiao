# B3-6-FIX-A 官方限定成员与能力预检

基线为 `7fe078df`。Windows MSVC 使用 PowerShell 7.6.10 和 Rust 1.96.0。每条命令的 JSON 记录参数、工作目录、退出码及原始 stdout 和 stderr 的 SHA-256。回归用例从生产驱动协议读取退出码、诊断、用户输出和执行事件。

## 中枢裁定

- **限定成员诊断缺陷：已修复。** 缺失导出在前端拒绝，`X05-MODULE-005`、退出 1、零用户输出。
- **能力预检差异：维持现状，列为 B3-6 受限交接项。** `.xar` 在执行前按索引拒绝（026、退出 2）；源码 VM 与 `.xiaoc` 在 intrinsic 调用处拒绝（026、退出 3，可被 `catch`）。两边分区语义分别由 B3-5 归档预检与 B3-4 env `catch`、B3-5 log 调用区间验收固定；统一预检会推翻这些已收口证据，不属于 B3-6 的承载范围。该差异交 B3-7 或语言批统一，B3-6 不得据此宣称能力语义完全一致。
- **动态间接调用绑定：交语言批裁定。** 见 D 批结论，B3-6 不改。

## 官方限定成员

移除隔离标准库副本的 `time.utc_now` 后，选择导入在前端报 `X05-MODULE-005`、退出 1。限定调用经过类型检查时，已知导入模块的成员只有函数签名命中和子模块命中分支。缺签名继续落到普通动态成员处理，VM 因而先交付前置 `print`，再报 `X06-RUNTIME-012`、退出 3。项目文件模块的 `resolve_member_chain` 原本就用模块导出表检查符号。官方源码索引在项目模块分析后接入，原有专项只校验导入语句。[B3-6D 复现](README-D.md#两项差异结论) · [修复前命令](logs/fix-a/before-member.json) · [stdout](logs/fix-a/before-member.stdout.log) · [stderr](logs/fix-a/before-member.stderr.log)

前端把官方源码导出表接入类型检查的导入路径解析。限定成员沿当前作用域识别模块，复用选择导入的诊断构造器，并以成员名的 UTF-8 区间定位。限定调用先于集合、字典的同名方法分流检查缺失导出。磁盘项目内其他源码模块的同类错误在入口编译期间收集。[前端](../../../../../core/rust/crates/xiao-driver/src/frontend.rs) · [导入绑定](../../../../../core/rust/crates/xiao-types/src/checker/imports.rs)

## 能力预检与暂停原因

归档构建沿入口、模块初始化和可达调用闭包收集 intrinsic，构建器从声明生成 `required_capabilities`。执行归档时，`validate_archive_context` 比较索引需求与请求掩码，缺位由归档入口交付 `X06-RUNTIME-026`、退出 2。源码 VM 和 `.xiaoc` 目前由已进入的 VM 在 intrinsic 调用处检查。独立用例中两者均先输出 `before capability`，再报 026、退出 3。同源 `.xar` 退出 2，零用户输出。[闭包](../../../../../core/rust/crates/xiao-driver/src/archive_closure.rs) · [归档检查](../../../../../core/rust/crates/xiao-xar/src/runner.rs) · [源码 VM 原件](logs/fix-a/before-source.json) · [源码 VM stderr](logs/fix-a/before-source.stderr.log) · [`.xiaoc` 原件](logs/fix-a/before-xiaoc.json) · [`.xiaoc` stderr](logs/fix-a/before-xiaoc.stderr.log)

B3-4 的 `20o_b3_env` 明确断言两条源码入口会执行 `catch` 并输出 026。B3-5 的 `20o_b3_log_vm` 通过源码驱动断言缺位仍有 intrinsic 调用区间。按归档规则在源码入口拒绝会截断这两项既有观察。B3-6-FIX-A 要求影响已验收行为时暂停实施。能力预检等待对源码入口行为的裁定。[B3-4 env 回归](../../../../../core/rust/crates/xiao-driver/tests/20o_b3_env.rs) · [B3-4 公开运行回执](../entry-20261127-b3-4/REPORT-FIX-A.md#原生产物实测) · [B3-5 log 回归](../../../../../core/rust/crates/xiao-driver/tests/20o_b3_log_vm.rs) · [B3-5 验收](../entry-20261128-b3-5/REPORT-D.md)

归档编译器只支持能够收敛的调用图，且会拒绝第三方包依赖。源码 VM 和旧 `.xiaoc` 不携带归档索引，直接移植整套归档校验会扩大拒绝范围。两条精确回归用例以测试补丁封存，退出 101 的运行原件中包含当前驱动的退出码、026、调用区间和前置输出。[测试补丁](logs/fix-a/capability-preflight-regression.patch) · [源码 VM 响应](logs/fix-a/before-source-response.json) · [`.xiaoc` 响应](logs/fix-a/before-xiaoc-response.json) · [同源归档响应](logs/fix-a/before-xar-response.json)

## 修复前后对照

| 场景 | 修复前 | 本批结果 |
| --- | --- | --- |
| 官方限定访问 `utc_now` | `X06-RUNTIME-012`，退出 3，前置 `print` 已执行 | `X05-MODULE-005`，退出 1，零用户输出和 VM 事件。六种限定访问和磁盘项目依赖通过。两种选择导入匹配同一消息、参数与成员区间。[最终命令](logs/fix-a/after-member-final.json) · [stdout](logs/fix-a/after-member-final.stdout.log) · [stderr](logs/fix-a/after-member-final.stderr.log) |
| 源码 VM 缺 `environment` | `X06-RUNTIME-026`，退出 3，前置 `print` 已执行 | 等待裁定 |
| `.xiaoc` 缺 `environment` | `X06-RUNTIME-026`，退出 3，前置 `print` 已执行 | 等待裁定 |
| 同源 `.xar` 缺 `environment` | `X06-RUNTIME-026`，退出 2，零用户输出 | 对照通过 |

## 回归与门禁

Cargo 命令从 `core/rust` 运行。四个承载入口和成员回归使用 `--exact --nocapture`，原生入口还使用 `--ignored` 显式执行，复用 C 批 Windows MSVC 普通与固定时钟发布 Runtime。Bun 和 Git 命令从仓库根运行。[原生运行环境](logs/fix-a/carrier-c-native.json) · [D 批回放环境](logs/fix-a/carrier-d.json)

| 执行 | 退出码和结果 |
| --- | --- |
| 限定成员精确入口 | 0，1 通过、0 失败、0 忽略。[命令](logs/fix-a/after-member-final.json) |
| `20o_b3_carrier` 四入口 | 各 0，各 1 通过、0 失败、0 忽略。[A](logs/fix-a/carrier-a.json) · [B](logs/fix-a/carrier-b.json) · [C](logs/fix-a/carrier-c.json) · [D](logs/fix-a/carrier-d.json) |
| `carrier_native_matches_vm` | 0，1 通过、0 失败、0 忽略。[命令](logs/fix-a/carrier-c-native.json) |
| `20o_b3_env` | 0，7 通过、8 个原生用例保持默认忽略。[命令](logs/fix-a/20o_b3_env.json) |
| `20o_b3_log_vm` | 0，6 通过。[命令](logs/fix-a/20o_b3_log_vm.json) |
| `22c_vm_concurrency` | 0，29 通过。[命令](logs/fix-a/22c_vm_concurrency.json) |
| `20d_first_api` | 0，15 通过、2 忽略，覆盖导入签名及局部遮蔽。[命令](logs/fix-a/20d_first_api.json) |
| 公开 CLI 两种拼写 | 均报 `X05-MODULE-005`，进程退出 1，stdout 均为 0 字节。[`std`](logs/fix-a/after-cli-member-std-retry.json) · [`stdlib`](logs/fix-a/after-cli-member-stdlib-retry.json) |
| 工作区测试 | 0，201 组，1,860 通过、0 失败、70 忽略、26 筛选。[命令](logs/fix-a/workspace.json) · [stdout](logs/fix-a/workspace.stdout.log) · [stderr](logs/fix-a/workspace.stderr.log) |
| Clippy、fmt | 各 0。[Clippy](logs/fix-a/clippy.json) · [fmt](logs/fix-a/fmt.json) |
| 文档、目录、覆盖率 | 各 0，文档覆盖 12,695/14,078（90.18%），公共 API 6,282/6,282（100%）。[文档](logs/fix-a/docs-final.json) · [目录门禁](logs/fix-a/layout.json) · [覆盖率](logs/fix-a/coverage.json) |
| `git diff --check` | 工作区和包含新增回执、测试补丁的临时索引检查均退出 0。最终复核以 `-final` 日志登记。[工作区](logs/fix-a/diff-worktree.json) · [临时索引](logs/fix-a/diff-candidate.json) |

## 失败与重试

- 限定成员、源码能力和字节码能力的三条精确回归初次均以 101 退出，每条精确命中 1 个失败。限定成员补上导出检查后，首次复跑通过。[限定成员首轮复跑](logs/fix-a/after-member.json)
- 扩展磁盘项目和重新赋值对照时，正例误用字典表字面量进行表对象成员访问，触发 `X06-RUNTIME-002`。换成真正的 `ClockFixture` 表对象后，保留相同的重新赋值与输出断言，最终精确入口通过。[对照首轮](logs/fix-a/after-member-project.json) · [stderr](logs/fix-a/after-member-project.stderr.log) · [复跑](logs/fix-a/after-member-final.json)
- CLI 补测首轮把 `stdlib` 拼写的项目目录与标准库副本放在同一路径，导致入口源码被标准库索引扫描，先报 `X05-MODULE-004`。把两个项目分别放入 `cases/std` 和 `cases/stdlib` 后，两种拼写均报 005。[长路径首轮](logs/fix-a/after-cli-member-stdlib.json) · [长路径复跑](logs/fix-a/after-cli-member-stdlib-retry.json)
- 文档门禁首轮退出 1。修复回执缺少主题入链，且三个门禁日志链接在检查开始时尚未生成。第二轮仍退出 1，文档门禁要求日志链接指向文件。将入链追加到 B3-6 承载计划，等日志落盘后再引用原件。[首轮](logs/fix-a/docs.json) · [第二轮](logs/fix-a/docs-retry.json)
