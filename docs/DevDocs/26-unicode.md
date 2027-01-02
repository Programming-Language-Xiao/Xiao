# 26-UNICODE：标量分类与大小写

2026-12-21，基线 `717e17e6`，`draft`。按 [20N](20n-standard-library-expansion-roadmap.md) 的纯 Xiao 优先原则及 [20P](20p-day1-library-architecture.md) 的教程和身份约定交付候选实现。精确语义与三平台发布验收尚未冻结。

## 现状与边界

- `xiao-runtime/src/value/mod.rs` 的 `StringHandle` 持有不可变 UTF-8 `String`。ASCII 不建表；其余字符串由 `char_indices` 建标量偏移表，下标从零开始。`value/ops.rs` 要求 `int(str)` 恰好一个标量；`chr` 拒绝负数、代理区和大于 U+10FFFF 的值。没有独立 `char` 类型，也不会收到非法 UTF-8；字节解码失败属于输入层。继续使用原有越界及非法值错误。
- [text](../../stdlib/text.xiao) 的迭代、长度、切片使用标量，大小写和 `trim` 只覆盖 ASCII。`fmt` 区分标量数和 UTF-8 字节预算。`json` 和 `regex` 通过模块限定的 intrinsic 包装宿主操作；冻结的 `regex-syntax` 0.8.12 属性表为 Unicode 16.0，不适合逐次编译正则判断单个字符，不能提供大小写替换。
- `std.unicode`、`stdlib.unicode` 共用 `stdlib.unicode`。驱动按可执行清单加载模块，VM 与 LLVM 都按该身份解析 Unicode 导入。模块沿用 `xiao-standard-library` 接口 1、ABI 1.26、现有指纹与归档规则。实现使用既有的 `chr`（intrinsic 21）、转换和 `array_push`，模块计算所需能力集为空。`day1` 清单保持原样。

## 数据决策

| 候选 | 版本与成本 | 取舍 |
| --- | --- | --- |
| Rust `char` | 仓库 1.96.0，`UNICODE_VERSION` 17.0.0，随工具链离线可用 | `is_alphabetic` 不等于 GC=L；没有完整 GC。`to_lowercase`/`to_uppercase` 是无条件扩展映射的独立校验依据。运行时直接调用需要宿主入口 |
| `unicode-general-category` 1.1.0 | Apache-2.0，无依赖；发布包 36,486 字节 | 发布源码 `UNICODE_VERSION` 为 16.0.0，本机 Cargo 离线缓存未命中 |
| `unicode-case-mapping` 1.0.0 | Apache-2.0，无依赖；发布包 41,157 字节 | 同为 16.0.0，离线缓存未命中；有大小写和标题映射，但也需要宿主入口 |
| 固定纯 Xiao 表 | Node 24.21.0 / ICU 78.3（Unicode 17.0）；源码约 53 KiB | 构建与运行都无需 Node。维护时用 Unicode 17.0 的 Node 离线重建，无新增 npm/Cargo 依赖，不改锁文件 |

两个候选包的数据来自 crates.io 对应版本的 `.crate`、`Cargo.toml` 与 `src/lib.rs`，字节数为下载包大小，非二进制增量。生成表以 `General_Category` 属性和单标量的非区域化映射为源；分发保留 [Unicode-3.0 通知](../../stdlib/UNICODE-LICENSE.txt)。分类和映射使用同一版本，新分配字符与旧 `regex` 可有差异。升级要求同时复核工具链、生成器版本断言、数据差异与黄金，不能跟随用户机器的 ICU 自动变化。

## 接口与实现

[教程与完整签名](../UseDocs/library/unicode.md) · [规范源码](../../stdlib/unicode.xiao) · [生成器](../../tools/unicode/generate.mjs)

1. `category(str value) -> str`：先读至多两个标量，无或多个返回空串。ASCII 直接索引 128 项小表，其他标量在 4,143 段中二分求最后一个不大于输入的起点。每段四个 ASCII 数位（基数 40，偏移 48）加双字母类别，首段从 0 开始。29 种可达 GC 包含 `Cn`、`Co`，`Cs` 不可达。`is_letter`、`is_number`、`is_mark`、`is_punctuation`、`is_symbol` 分别取 L/N/M/P/S 大类，`is_control` 只取 Cc，`is_space` 取 White_Space；参数同上，返回 `bool`，无类别一律为假。
2. `lower(str text) -> str`、`upper(str text) -> str`：ASCII 直接转换，其他标量二分查 1,462 / 1,554 条有变化的记录。每条为源标量加三个输出位，空格仅为尾部填充，生成器拒绝不满足约束的数据。未命中原样保留。扩展为 1 至 3 个标量，空串不变，不读取上下文，`ΟΣ` 小写为 `οσ`。不承诺可逆、字节数或下标不变。
3. 采用 `csv` 的分块合并方式。每 64 个输入标量形成一块，再两两合并。长度 n、表长 m 时查找 O(n log m)，合并复制 O(n log(n+1))，活跃输出存储 O(n)。VM 会为单标量分类物化 ASCII 小表，为非 ASCII 分类额外物化区间表，并为每次大小写转换物化对应映射表。两个转换方向由同一模板生成。

复审中，`from stdlib.unicode import lower` 曾把整个模块的源码拼进调用方。LLVM 会拒绝 `category` 中分支局部字符串的释放计划。这种拼接还把未选择的 `upper` 暴露给调用方，并与自定义 `category` 冲突。ASCII 表绑定已移到函数作用域。两种拼写的选择导入都保留显式导入，LLVM 按模块身份绑定所选函数。回归验证了重复名称、未导入函数和原生执行。[驱动测试](../../core/rust/crates/xiao-driver/tests/26_unicode.rs)

首版不含有条件的整串/区域映射、简单一对一模式、title、case folding、规范化、全半角、字素簇和显示宽度。后续需独立裁定版本升级、性能预算及对应语义。

## 验证入口

`node tools/unicode/generate.mjs` 只读核对生成结果，传 `--write` 则重建。`node tools/unicode/verify-ucd.mjs --fetch` 从官方 UCD 17.0.0 独立核对分类、空白规则和非 ASCII 大小写表。也可传本地 UCD 目录离线执行。[数据核验说明](../../tools/unicode/README.md)

从仓库根运行：

```powershell
cargo test --manifest-path core/rust/Cargo.toml --offline --locked -j 1 -p xiao-driver --test 26_unicode -- --test-threads=1
cargo test --manifest-path core/rust/Cargo.toml --offline --locked -j 1 -p xiao-driver --test 26_unicode unicode_tutorial_native -- --ignored --exact --test-threads=1
```

第二条需要 `XIAO_TARGET_TRIPLE`、`XIAO_CLANG`、`XIAO_LLVM_AS`、`XIAO_LLC` 和 `XIAO_RUNTIME_LIBRARY`。纯 Xiao 产物通过 `FrontendNativeDriver` 直接构建并运行。教程的两种模块别名导入和 `from stdlib.unicode import lower` 各跑 O0/O3，核对退出码 0、空 stderr 和逐字输出。打印需要 stdout 能力。[教程黄金输出](../../tests/fixtures/docs/unicode/tutorial.stdout)

## 本地验证记录

2026-12-30 独立复审，Windows x86_64 MSVC，Rust 1.96.0，LLVM 23.1.7。Cargo 使用 `--offline --locked -j 1`，测试使用 `--test-threads=1`。原生测试链接本地 test profile 构建的 Runtime 静态库。

| 项目 | 结果 |
| --- | --- |
| `26_unicode`，含 `--include-ignored` | 9/9 通过。覆盖 29 类、Unicode 17 新字符、空串及多标量、类型与码点错误、全 ASCII 转换、Rust `char` 非 ASCII 全表、零能力运行和选择导入作用域。两种教程导入及长路径选择导入共 6 组 O0/O3 原生产物通过 |
| CLI 教程 | `run` 退出码为 0，stdout 与黄金逐字一致。stderr 包含运行摘要及既有生命周期警告 `X06-LIFETIME-005` |
| Unicode 17.0.0 数据 | 生成器只读检查通过，`unicode.xiao` 为 54,044 字节。官方 UCD SHA-256 固定核验的联网和本地目录两种方式均通过。全量数据对照覆盖 1,112,064 个合法标量、4,143 段分类、25 个 White_Space，以及 1,462 / 1,554 条非 ASCII 小写和大写记录 |
| VM 补充探测 | 与本机 Python 3.12 的 Unicode 15 数据对照 304 个输入，固定抽样种子 2617。1,048,576 个字符的分类返回空串，4,097 个 `ß` 展开为 8,194 个 `S`。百万标量大小写转换在显式超时下沿用 `X09-DRIVER-002` |
| 归档 | 两种拼写各构建一次，仅登记 `stdlib.unicode` 和示例打印所需的 stdout 能力。删除应用源码后重放，输出逐字一致 |
| 既有定向回归 | `20i_indexing_and_text` 13/13、`20m_text_and_path` 6/6、`220_day1` 9/9，含 Windows 原生及归档。`xiao-runtime` 的 `value::ops::tests` 和 `value::string_index_tests` 共 18/18，出现两条既有 TLS 测试辅助函数未使用的警告 |
| 轻量门禁 | `bun run check:docs`、`check:usedocs`、`check:layout`、定向 rustfmt、`git diff --check` 通过 |
| 当时待验收项 | Linux/macOS、release Runtime、Unicode 逐 API 移除、全标量 VM 执行、性能基线、全工作区与 CI 门禁 |

VM 可混用 `import std.text as t` 和 `std.unicode`。本机 LLVM 在单独导入 `import std.text as t` 并调用 `t.length` 时也会报告 `contains_char` 缺少动态值槽。选择导入 `from std.text import length` 后可与 `u.upper` 一起构建并运行。教程与 registry 保持 `draft`。[教程中的构建说明](../UseDocs/library/unicode.md#错误与原生构建)

## 2027-01-02 三平台证据

release Runtime 上的三平台导入、边界、逐 API 移除、便携回放及 VM 全标量已验证。Windows 与 WSL 的 LLVM O0/O3 已扫描全部 1,112,064 个合法标量。macOS 原生全标量、发布性能预算与独立签收仍待完成。[平台矩阵、原生全标量入口及结果](27-stdlib-evidence.md)
