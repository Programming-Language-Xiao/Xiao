# 批次 220 回执 · 2026-12-13

实现已落地，未 commit/push。registry、HTTP/TLS、ABI、intrinsic、能力位与限额未修改。

## 冻结

- [显式清单](verified-modules.tsv)：31 个模块；别名、平台、虚拟标志与 registry 来源逐项列出。
- [清单/registry SHA-256](freeze.json)。编译器通过 include_str 嵌入清单，用户构建不读取 registry。
- first-modules → text/path；set → set；concurrent → 虚拟 concurrent；fmt.template 与 fmt 合并。
- 未纳入 draft/planned 和 rust.* 实现记录。清单覆盖测试要求 registry 的 verified stdlib 记录与冻结来源一致；变化必须显式评审更新。
- [稳定诊断](diagnostics.json)，包含冲突、保留根、非法聚合形式与目标拒绝。

## 实现与验证

导入解析后的 AST 展开为 std.<module> as <module>，生成 Name 保留原导入跨度。
无 day1 名字、运行时模块、ABI 或 intrinsic。
类型检查后对冻结官方库消除无名称读取且顶层全为函数的普通模块导入；显式导入走同一路径。
项目初始化保持既有行为。全局保守名称读取集合可能保留被遮蔽或不可达函数内引用的模块。
清单哈希进入 IR、字节码依赖、归档缓存与原生代码生成指纹，不计为运行时模块闭包。

最终命令：

```powershell
cargo test --manifest-path core/rust/Cargo.toml -p xiao-driver --test 220_day1 -- --include-ignored --nocapture
cargo test --manifest-path core/rust/Cargo.toml -p xiao-syntax --test d0_imports
```

- [专项原始日志](tests.log)：9 passed / 0 failed / 0 ignored。
- [既有语法原始日志](syntax.log)：6 passed。
- 所有 31 个别名可见；裸 dict/os/process/day1 不绑定；非法形式、重复与用户声明冲突、保留项目根、32 位目标拒绝、错误跨度均覆盖。
- 无网络源码：VM 成功；原生实际输出 42；COFF 导入不含 WS2_32/IPHLPAPI；无 HTTP/crypto 组件；归档标准库闭包为空。
- hash 只要求 stdout；TLS 客户端要求 stdout/clock/crypto；HTTP client_close 要求 network；request_tls 要求 network/clock/crypto/stdout。
- 上述 5 个归档用例均检查冷/热摘要一致、热缓存命中、精确能力、标准库闭包、day1 依赖哈希，并删除源文件后经生产协议回放成功。
- UseDocs 示例在 VM 与黄金输出对账成功。
- 聚合与逐条显式导入静态索引均为 32 项；最终单次 debug 编译约 364.92ms / 363.03ms，差约 0.5%。单次测量只作可解释性证据，不设性能门槛。
- 同一会话既有回归：20c_first_modules 12 passed / 3 ignored；20o_b7_carrier 2 passed / 1 ignored。忽略项为各自受控原生测试，本批单独运行了实际非网络原生检查。

## 平台与未覆盖

本次实跑：Windows x86_64 MSVC，LLVM 23.1.7，debug core Runtime。
冻结允许 Windows x86_64 MSVC、Linux x86_64 GNU、macOS aarch64、host/portable。
Linux/macOS 本批没有实跑；尚未跑完整 workspace 门禁、所有库的真实函数调用矩阵、HTTP/TLS 原生端到端联网矩阵、O0/O3 差分和长期性能分布。
HTTP/TLS 的能力最小性本批有归档/删源回放证据；实际原生链接本批验证的是非网络隔离。
官方库仅导入时的无引用消除不保证删除不可达函数中的名称读取，仍可能保守保留模块；此处不声称新增完整跨后端死代码分析。

## 文件

语言冻结：docs/DevDocs/05a-import-syntax.md。
UseDocs：docs/UseDocs/language/modules/imports.md。
示例：tests/fixtures/docs/http/day1.xiao 与 day1.stdout。
实现：xiao-syntax/src/day1.rs、day1.tsv；xiao-driver/src/official_imports.rs；共享 IR/指纹接线。

## 中枢复核修正

已实际在 core/rust 运行 `cargo fmt --all`，格式化 frontend.rs 的 day1 代码；修改专项测试后再次运行全量格式化。
随后实际运行 `cargo fmt --all -- --check`，退出码见 [fmt-check.exit](fmt-check.exit)，输出见 [fmt-check.log](fmt-check.log)。前次回执没有提供 fmt 证据，本节补齐实际运行证据。

[权威集合对账](registry-reconciliation.json) 独立从 status=verified 且 id 以 stdlib. 开头的 31 条记录映射模块名，输出权威集合、TSV 集合及双向差集。两集合均为 31 项，missing/extra 均为空，无重复行。first-modules → text/path（一对多）；fmt.template 与 fmt → fmt（多对一）；concurrent → 虚拟 concurrent；set → set。TSV 无需修改。专项新增独立映射断言，避免只核对来源 ID 而漏掉模块名。

本次复跑证据：

- [220 专项](recheck-220.log)：9 passed，包含明确执行的 Windows 原生隔离检查。
- [既有导入语法](recheck-syntax.log)：6 passed。
- [既有标准库导入](recheck-existing-imports.log)：12 passed / 3 ignored。
- [Clippy](clippy.log)：`cargo clippy --manifest-path core/rust/Cargo.toml -p xiao-syntax -p xiao-types -p xiao-driver --all-targets -- -D warnings`。
- [docs](docs.log)、[UseDocs](usedocs.log)、[layout](layout.log) 与 [diff](diff-check.log)。

过程失败记录：[误启用 ignored 的既有导入测试](recheck-imports.log) 中 3 项因缺少 XIAO_TARGET_TRIPLE 失败，已按默认门禁复跑；不把这三项记成通过。layout 曾发现新示例目录缺少登记与 README，已将本批示例移到 registry 已登记的 tests/fixtures/docs/http，并补该目录 README；未改 registry。

当前示例路径：tests/fixtures/docs/http/day1.xiao 与 day1.stdout。Runtime/ABI/registry 语义未改，未 commit/push。
