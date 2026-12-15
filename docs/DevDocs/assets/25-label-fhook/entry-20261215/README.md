# 25-1A 双形态标与 moni/freq 前端回执

基线：`78430023`，分支 `codex/25-label-fhook`。验证平台 Windows；构建/测试均限制 `-j 2`，不运行全 workspace。前端全测试、受影响五 crate Clippy、24 driver 定向回归、文档/UseDocs/布局和覆盖率均已验证；最后汇总见下表。工具版本：rustc/cargo 1.96.0，Bun 1.4.5。

## 实施范围

- 通用描述表定义 moni/freq 双形态、目标域、变量类型/只读/初值、可见性和入口原子操作元数据；本轮仅保存元数据。
- lexer 原位识别标，合法命名标透明于连续邻接链；parser 将命名标绑定当前模块/表的唯一函数声明。
- `\#moni` / `\#freq` 专用 token，AST Name 叶节点提供结构化 `MonitorReference` 访问；类型结果保留模块、声明 span、族的绑定。
- moni 为 bool、freq 为 int；同族重复、非法参数/路径、未标/歧义、只读写和表私有访问有独立诊断与测试。24 过滤与 nochak 保护规则保留。

## 与旧 wip 的关系

读取并参考了 `wip/25-1a-partial` 的空括号-only 前端接线，没有合并或切换该分支。复用了可用的 token/类型/i18n 接线，重做双形态解析与描述表，补齐 freq、当前域命名绑定、表尾/EOF、歧义声明和写绑定槽。旧分支的单一 monitor 布尔字段已改为声明对应族集合；不把 wip 原有未完成验证当成本次证据。

## 只读写位置清点

现有直接赋值及十种赋值/复合运算符（`=`、`+=`、`-=`、`*=`、`/=`、`//=`、`%=`、`**=`、`&=`、`^=`），分组、成员根、选择器根写目标均报 004。类型/const 声明、参数/循环/catch 的名称绑定槽同样禁止使用监视 token。普通值传参、索引内引用属于读取。当前语言没有 ref/out 参数、可写借用和解构赋值语法，未新增这些语法。

## 诊断与 24 关系

| 编号 | message id | 位置 |
| --- | --- | --- |
| `X25-LABEL-FHOOK-001` | `x25.label.fhook.invalid_target` | 命名标自身或失效链最后一标 |
| `X25-LABEL-FHOOK-002` | `x25.label.fhook.duplicate` | 同函数同族第二个及以后标 |
| `X25-LABEL-FHOOK-003` | `x25.label.fhook.unresolved_reference` | 完整引用 |
| `X25-LABEL-FHOOK-004` | `x25.label.fhook.read_only` | 写目标/绑定名称 |
| `X25-LABEL-FHOOK-005` | `x25.label.fhook.invalid_reference` | 非法已注册标参数或引用 |

中英文 i18n 均注册并测试；私有方法复用 `X05-TYPE-003`。X25 不被 ignore/expect/nochak 过滤或满足 expect。24 既有两个断言按有意扩展调整：连续标共同绑定后，第一条不再产生无目标；expect 命中/过滤类别/最小节点/nochak 语义不变。

## 支持矩阵与未实施

本地模块顶层函数、本模块表方法、表内本表/`..` 模块锚点可解析；导入函数复用现有完整接口/别名和导出检查，未暴露跨模块表方法声明的接口按 003 拒绝。没有新增模块语义。`xiao-driver/frontend.rs` 仅保留导入接口中的标集合；`xiao-ir/lower.rs` 唯一变化是空类型结果构造器补一个空映射，未实现执行 lowering。

25-1B 尚未实施：VM/TAC/LLVM 原子初始化/入口置位/计数、归档与缓存身份及版本审计、默认关闭正式产物字节比较、多线程和三平台真实执行。freq 的 int 溢出必须沿用现有语义，执行策略仍待 25-1B 审计。不宣称这些能力完成。

## 原始证据

- [前端全部测试](frontend-tests.log)：`cargo test --manifest-path core/rust/Cargo.toml -p xiao-syntax -p xiao-types -p xiao-i18n -j 2`。
- [Clippy](clippy.log)：syntax/types/i18n/driver/ir 五 crate `--all-targets -j 2 -- -D warnings`。
- [24 driver 回归](24-driver-tests.log)：`cargo test --manifest-path core/rust/Cargo.toml -p xiao-driver --test type_directives -j 2`。
- [文档](docs.log)、[UseDocs](usedocs.log)、[布局](layout.log)：`bun tools/repo-check/src/cli.ts docs|usedocs|layout`。


## 验证结果

| 检查 | 结果 |
| --- | --- |
| syntax/types/i18n 全测试 | 346 项通过，0 失败；包含 24 全量原有语法/类型测试、两族新增词法/绑定/类型用例，原始结果见 frontend-tests.log |
| 25 新增定向用例 | 词法/parser 7 项、类型 15 项通过，i18n 另有五键中英文注册测试 |
| 24 driver | 12 通过、1 ignored；ignored 为真实原生执行，需 XIAO_CLANG/LLVM_AS/LLC/RUNTIME_LIBRARY。VM、JSON、前端拒绝、并发保护、归档重放等通过 |
| Clippy | 受影响 syntax/types/i18n/driver/ir，`--all-targets -j 2 -- -D warnings` 通过 |
| 格式 | 受影响五 crate `cargo fmt -- --check` 通过 |
| 文档、UseDocs、布局 | 通过；README 链接在回执创建后复检 |
| 文档覆盖率 | 通过，总体约 90.56%，公共 API 100%；日志保留仓库既有缺代码文档警告 |

补充原始日志：[新增边界用例](additional-tests.log)、[格式检查](fmt.log)、[文档覆盖率](coverage.log)。原始全文和最终测试统计保存在 [checks.json](checks.json)。所有产出仅本地工作区；未 commit/push，未切换/修改其他分支。
