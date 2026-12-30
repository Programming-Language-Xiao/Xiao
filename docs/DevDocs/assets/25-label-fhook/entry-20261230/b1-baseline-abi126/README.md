# 无标程序字节基线 ABI 1.26

`43d7b8f6` 合流后使用 Runtime ABI 1.26（`65562`，`0x0001_001a`）和生成器版本 `34`。[`91fb71a4` 的冻结基线](../../entry-20261215/b1-baseline/README.md)使用 ABI 1.25 和生成器版本 `33`。从 `43d7b8f6` 捕获的当前字节及其 SHA-256 见[清单](manifest.json)和[捕获记录](capture.log)。

## 捕获与复验

1. 在临时目录解包 `git archive 43d7b8f6`，把 [capture.rs](capture.rs) 复制到解包源码的 `core/rust/crates/xiao-driver/tests/label_fhook_abi_capture.rs`。
2. 设置 `XIAO_ABI126_CAPTURE_OUT` 为独立的空目录。Windows 将 `XIAO_ABI126_WINDOWS_FIXTURES` 指向工作树中旧 `b1-baseline` 的绝对路径，只读其下的源码夹具。其缓存键依赖规范化后的源码路径，历史捕获使用 `D:/project/Xiao/Xiao`。Linux/WSL 使用 `/tmp/xiao-25-default-off-baseline/{plain,table}-project/main.xiao`。捕获进程在输出目录内创建新缓存和归档，并运行归档检查执行结果。
3. 使用 Rust `1.96.0`，设置 `RUST_TEST_THREADS=4` 后运行下方命令。公共四类产物在两台宿主上逐字节一致。`windows/` 与 `posix/` 分别保留各自的归档与缓存索引，两个 `*-project/main.xiao` 为历史源码夹具的原字节副本。

   ```sh
   cargo test --manifest-path core/rust/Cargo.toml --offline --locked -j 4 -p xiao-driver --test label_fhook_abi_capture -- --exact capture_abi_baseline
   ```

正常测试对冻结文件做严格字节比较并运行冻结归档。测试把新归档和缓存写到临时目录。Windows 从历史原路径只读夹具，并检查夹具与新目录中的副本逐字节一致。Linux 继续使用固定的 `/tmp` 路径。macOS 保留专属 `macos/` 和 `XIAO_25_MACOS_BASELINE_DIR` 的入口。手动 runner 从固定 `43d7b8f6` 捕获 macOS 所需的全部六类文件，原生基线捕获仍引用 `91fb71a4`。

## 与 `91fb71a4` 的逐文件审计

在同一宿主、同一输入路径上，用隔离的 `43d7b8f6` 源码进行两轮对照。单独回拨 ABI 到 1.25 时，八个公共文件与历史基线逐字节一致。归档和索引仍带生成器版本 `34`。再回拨 `CODEGEN_VERSION` 到 `33` 后，两平台各 12 个产物完整匹配历史基线。生成器版本来自数据库组件合流提交 `7d5ba228`。

| 文件 | 旧 → 新字节数 | 差异 |
| --- | ---: | --- |
| `plain-project/main.xiao` | 49 → 49 | 字节相同 |
| `table-project/main.xiao` | 57 → 57 | 字节相同 |
| `plain.ir.json` | 5623 → 5623 | 字节相同 |
| `table.ir.json` | 7385 → 7385 | 字节相同 |
| `plain.tac.txt` | 5701 → 5701 | `runtime_abi_version` 为 `65561 → 65562` |
| `table.tac.txt` | 8678 → 8678 | `runtime_abi_version` 为 `65561 → 65562` |
| `plain.bytecode` | 618 → 618 | 偏移 8 的 ABI ULEB128 为 `99 80 04 → 9a 80 04` |
| `table.bytecode` | 1157 → 1157 | 偏移 8 的 ABI ULEB128 为 `99 80 04 → 9a 80 04` |
| `plain.xiaoc` | 1860 → 1860 | 头部 ABI 范围，指令分区内 ABI 和该分区校验和 |
| `table.xiaoc` | 2508 → 2508 | 头部 ABI 范围，指令分区内 ABI 和该分区校验和 |
| `posix/plain.cache-index.pb` | 162 → 162 | `codegen_version`、`request_key`、对象摘要 |
| `posix/table.cache-index.pb` | 162 → 162 | `codegen_version`、`request_key`、对象摘要 |
| `windows/plain.cache-index.pb` | 162 → 162 | `codegen_version`、`request_key`、对象摘要 |
| `windows/table.cache-index.pb` | 162 → 162 | `codegen_version`、`request_key`、对象摘要 |
| `posix/plain.xar` | 1486 → 1489 | ABI 范围、`generator_version`、载荷 ABI 和派生摘要及 ZIP 字节 |
| `posix/table.xar` | 1727 → 1722 | ABI 范围、`generator_version`、载荷 ABI 和派生摘要及 ZIP 字节 |
| `windows/plain.xar` | 1486 → 1489 | ABI 范围、`generator_version`、载荷 ABI 和派生摘要及 ZIP 字节 |
| `windows/table.xar` | 1727 → 1722 | ABI 范围、`generator_version`、载荷 ABI 和派生摘要及 ZIP 字节 |

`.xiaoc` 的 ABI 范围位于偏移 56 和 60。两公共文件的指令分区校验和位于偏移 452，指令分区中的 ABI 分别位于偏移 792 和 848。`.xar` 中 `META-INF/xiao/index.pb` 的字段 8、9 是 ABI 范围，字段 17 是生成器版本。嵌入 `.xiaoc` 的 SHA-256 同时确定归档索引中的摘要和 ZIP 成员路径。压缩数据、CRC32 及依赖压缩长度的 ZIP 偏移随载荷变化。Windows 与 WSL 的同名归档逐字节一致。

归档缓存的 protobuf 记录包含生成器版本，`request_key` 的输入同时包含生成器版本、Runtime ABI 和带源码路径的 IR。比较解码后的记录时，其他字段字节等价，两个对象的长度分别保持为 `2028` 和 `2684` 字节。用新目录路径单独捕获的一轮 Windows 对照仅改变 `request_key`，所以归档比较继续在历史路径读取夹具。

历史夹具目录中的 `main.xar` 和 `cache/global.index.pb` 分别与当时的 Windows 平台文件逐字节相同。历史缓存对象与对应归档中嵌入的 `.xiaoc` 逐字节相同。当前对应文件可从 `windows/` 的归档和缓存索引审计，夹具子目录只保存输入源码。
