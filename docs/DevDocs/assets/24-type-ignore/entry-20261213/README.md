# 批次 24 实施回执

24-0 已批准，诊断码 `X24-TYPE-DIRECTIVE-001` 已落实。实现采用 lexer 结构化保留、成功解析后的 AST 邻接绑定、类型 checker 内部分级与最终诊断过滤。

## 实测

- `cargo check --workspace -j 1`：通过。
- `cargo test -p xiao-syntax -p xiao-types --test type_directives`：9 类型语义用例、5 语法用例通过。
- `cargo test -p xiao-driver --test type_directives`：VM、生产 JSON 帧、VM/原生前端拒绝一致、并发重复消费与实参限额、运行时错误、`.xar` 构建/拒绝/重放通过。
- 真实原生执行：注入 LLVM 23 工具链与现有 debug Runtime 静态库，使用 `--include-ignored --test-threads=1`，driver 全部 9 项通过，输出 `24`。首次 20 秒驱动器总期限超时，测试期限调整为 120 秒后完整构建运行通过；未修改 Runtime。
- 最终代码 `cargo test -p xiao-syntax -p xiao-types -j 1 --no-fail-fast` 全部通过，日志见 `frontend-tests.log`。
- `cargo fmt --all -- --check`、workspace/all-targets Clippy（`-D warnings`）、layout/docs/usedocs 与 `git diff --check` 通过。仓库检查器 all 退出 0，存在全仓代码文档覆盖率 warning；未清理无关文档债务。

## 平台与未覆盖

实际平台：Windows，Rust stable 当前工具链。Linux/macOS 未执行。真实 LLVM 原生编译及运行已执行。CLI 子进程形式 `xiao --json` 端到端未执行；JSON 经与 CLI 共用的生产协议请求/响应路径、完整帧编解码测试。自动格式化器及文档生成器未验证；只能确认指令独立保留且不是 DocComment，不能宣称工具支持。VM 与归档重放是实测；归档字节结构和 registry 未改。

X04-TYPE-002 中普通函数调用参数/形状错误按显式纯类型入口分类；并发句柄消费、能力/值边界、并发实参限额、cmath 冻结契约及线程局部值容器限制保持保护类别。逐行指令对 X02/X03、函数外 return、循环外 break/continue、解析错误均有保护测试；文件级 nochak 仅扩大到经审计的 X02/X03 静态类别，能力类别仍保护。

未修改 Runtime、ABI、归档格式、registry；未 commit/push。

## @nochak 增量回执

本轮按授权先补位置方案并纳入 `24-0-freeze.md`，再实现。位置：文件首个非空物理行；允许前导空行和空格/Tab，不允许任何其他注释/代码/逐行指令在前；BOM 不新增支持，仍保留原词法错误。不合规或重复 nochak 作为普通注释，没有新诊断码。

实现：lexer 正常扫描保留 Nochak；成功解析绑定文件范围；checker 完整执行后按内部静态类别过滤 X02/X03/X04。有效范围内忽略逐行指令的额外过滤及未使用结算；静态拼接标准库时将豁免范围限制回原始文件，防止传播到追加模块。普通指令仍保持原作用域。能力/限额、生命周期、语法和运行时报告不参与过滤。

增量实测：

- 语法专项 7 项、类型专项 12 项全部通过，含位置、BOM、间隔、优先级、三组类型码和追加源码范围。
- driver 使用 LLVM 23 与现有 Runtime 静态库，以 `--include-ignored --test-threads=1` 运行 13 项全部通过。真实原生测试分别执行逐行 expect 和文件级 nochak 两份样例，均输出 `24`。
- 生产 JSON 帧和 VM 通过；语法/运行时/能力/生命周期拒绝保留；`.xar` 删除源码后重复重放通过，关闭输出能力仍按归档能力预检拒绝。
- fmt、workspace/all-targets Clippy `-D warnings`、docs/usedocs/layout 和 diff 检查通过。
- syntax/types 全量回归日志单独存于 `nochak-frontend-tests.log`；该日志与初版 `frontend-tests.log` 区分。

仍未覆盖：Linux/macOS、CLI 子进程 `--json` 端到端、自动格式化及文档生成工具回归。本批 JSON 为 CLI 共用生产协议实测。没有新增诊断码或修改 Runtime/ABI/registry/归档格式；没有 commit/push。
