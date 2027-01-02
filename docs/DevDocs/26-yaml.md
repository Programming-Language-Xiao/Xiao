# 26-YAML：单文档安全子集

状态：`draft`。这是实现说明，不是冻结提案。[教程与错误表](../UseDocs/library/yaml.md) · [源码](../../stdlib/yaml.xiao) · [VM 与归档测试](../../core/rust/crates/xiao-driver/tests/26_yaml.rs) · [原生差分测试](../../core/rust/crates/xiao-driver/tests/26_native_module_imports.rs)

## 值与解析

[20N](20n-standard-library-expansion-roadmap.md) 是历史路线；依照 [20P](20p-day1-library-architecture.md) 和 [B4](20o-b4-0-freeze.md) 共用不可变 `json_value`。JSON/TOML 的 Xiao 文件封装 Runtime 专属入口，不是可直接改写的 Xiao 语法分析器。普通同质数组不能承载 `json_value`，逐项复制不可变表或数组也会使宽容器的开销过高。因此首版只提供 `parse(str text) -> json_value`，不引入 `dynamic`、新类型或取值 API。

1. 按 Unicode 标量预检 UTF-8 字节数、控制字符与 CRLF。按行读取，块栈保存父容器的缩进列和结束符。空槽在下一行决定是子块还是 null；回退只能落在已知列。
2. 单行 flow 用独立状态机和闭合符栈。两种栈共享深度与节点预算；推入前拒绝第 65 层，每个容器、标量或隐式 null 计一次，键不计节点。没有按输入深度递归的 Xiao 调用。
3. 只生成语法分隔符、经整个 token 验证的数字和字面量、限定边界的双引号串或经 `json.new_string` / `json.stringify` 转义的字符串。字符串分块、成对拼接；最后一次 `json.parse` 校验转义、解码后重键、树限额并交付结果。不会先把不可信文本当作 Xiao 代码或构造器处理。

沿用 [B6 冻结](20o-b6-0-freeze.md) 和 [实施计划](20o-b6-native-tools-plan.md) 的有界接纳原则，不使用正则回溯、压缩或额外宿主能力。原文及转换后的 JSON 各受 1 MiB 入口限制；中间缓冲不是树载荷。普通字符最多转义为两个字节，额外引号、标点和空值与节点数成正比，拼接轮次按块数对数增长。最终 JSON 诊断的字节位置不反映 YAML 源位置；Xiao 主动抛错也没有主机构造的 YAML 位置参数。

## 兼容性与验证

规范身份 `stdlib.yaml`，标准库接口 1、Runtime ABI 1.26、原生生成器版本 35。官方库内的 `import json` 在 VM、归档和 LLVM 原生构建中均解析到 `stdlib.json`。驱动从官方源码依赖边提供签名，只登记 `parse` 导出。便携缓存按 YAML 与 JSON 两份模块定义取指纹。未加入普通包依赖或 `day1`。

用 `cargo test --manifest-path core/rust/Cargo.toml -j 1 -p xiao-driver --test 26_yaml -- --test-threads=1` 验证 VM 和归档。大输入、长字符串和宽序列边界单独用 `--release` 加 `-- --ignored --test-threads=1` 执行。后续可评估原文诊断位置、块标量及省去中间文本的建树方案，配额和对象构造仍以当前草案为准。

## 本地记录（2026-12-21）

Windows 工作树，基线 `717e17e6`。定向离线构建 `xiao-core`，未做全工作区重建。以下仅为开发验证，不是发布回执。

- `26_yaml` 常规 6 项、`20o_b4_carrier` / `20o_b4_tutorial` / `220_day1` 非原生 13 项、驱动 `module_loader::tests` 3 项、Runtime `json_value::tests` 19 项通过。未运行 YAML 大配额向量和 4 个需要原生工具链的回归用例。
- CLI 调用本工作树核心，VM `-O0` 与 `-O3` 教程退出 0，stdout 与黄金相同；stderr 含状态和 `catch` 绑定的 `X06-LIFETIME-005` 警告。`zh-CN` / `en-US` 下未捕获的标签拒绝均为退出 3、`JSON_SYNTAX`、`runtime.user_error`。跨路径判断用错误类别和 `error_code`，不要依赖消息或位置。
- `bun run check:docs`、`bun run check:usedocs`、`bun run check:layout`（复用本机 Rust 文档适配器）、改动文件 `rustfmt --check` 和 `git diff --check` 通过。

## 独立复审（2026-12-30）

修复了 flow 普通键的冒号分隔、缩进内 `---` / `...` 文本的误拒绝，以及原文 U+FFFE / U+FFFF 的漏拒绝。官方模块只导出 `parse`。PyYAML 6.0.4 的 SafeLoader 和 CSafeLoader 在 15 个共同用例上均与 VM `-O0`、`-O3` 的结果一致。另核对 10 个子集拒绝用例和 3 个约定边界。

当时的 Windows 原生探测在导入降低阶段返回 `X11-PROTOCOL-007`。该限制已由所属模块解析和静态导出绑定修复，下一节记录实现和原生回归。

- Windows 定向验证使用 Cargo `--offline --locked -j 1` 与 `--test-threads=1`。`26_yaml` 常规 9 项通过，B4 与 `day1` 非原生回归 13 项、驱动缓存指纹与加载器 4 项、共享 JSON/TOML Runtime 19 项通过。4 项既有原生回归维持跳过。
- `26_yaml` 大配额用例以 `--release` 显式执行，7 个向量合计 138.80 秒。覆盖 UTF-8 字符串 262,144 字节、节点 65,536 个、原文 1,048,576 字节的边界及越界，以及原文合格但转换后的 JSON 超限。
- `check:docs`、`check:usedocs`、`check:layout`、改动 Rust 文件格式和 `git diff --check` 通过。独立复审结论为 `accept_draft`，适用范围为 VM 和 `.xar`。

## LLVM 原生导入（2026-12-31）

原生后端按导入语句所属模块解析目标。同一份解析结果用于遍历依赖闭包、初始化模块和绑定导出函数。模块函数使用各自定义模块的导入，调用方的 `import std.toml as data` 不会改变 YAML 内部 `data` 的身份。原生驱动只移除前端已经拼入入口的选择导入，保留 YAML 的模块边界。

O0 与 O3 支持 `import std.yaml as yaml`、`import stdlib.yaml as yaml` 以及两种拼写的 `from … import parse`。差分测试覆盖教程的重复键捕获、调用方同名别名、函数内首次选择导入、纯 Xiao 和直接 JSON 对照。`complex`、`linalg` 教程及 `text` 的前后缀示例也覆盖了两种拼写的整模块函数调用。比较 VM 与原生程序的退出码、完整 stdout 和空 stderr。

从仓库根运行以下命令执行原生回归。提供本机的 `XIAO_TARGET_TRIPLE`、`XIAO_CLANG`、`XIAO_LLVM_AS`、`XIAO_LLC` 和 ABI 1.26 的 `XIAO_RUNTIME_LIBRARY`。

```sh
cargo test --locked --manifest-path core/rust/Cargo.toml -p xiao-driver --test 26_native_module_imports -- --include-ignored --test-threads=1
```

`label_fhook_baseline` 的 Windows 冻结缓存键含采集时的规范源码路径。隔离 worktree 中可用 `XIAO_25_WINDOWS_BASELINE_FIXTURES` 指向原位置的 `docs/DevDocs/assets/25-label-fhook/entry-20261215/b1-baseline`，只读源码夹具，继续逐字节比较既有基线。见[基线采集记录](assets/25-label-fhook/entry-20261230/b1-baseline-abi126/README.md)。

原生差分范围为直接函数调用。2027-01-02 已归档三平台大配额向量和发布构建的负载样本。单进程内存峰值的采样口径及后续签收项见标准库证据报告。[三平台证据与峰值内存](27-stdlib-evidence.md)
