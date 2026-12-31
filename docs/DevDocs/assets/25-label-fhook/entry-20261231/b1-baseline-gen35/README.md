# 无标程序生成器 35 冻结基线

捕获自 `codex/27-archive-impl` 上基于 `db62edad` 的未提交工作树。运行 ABI 为 1.26（`65562`），生成器为 `35`。这是追加证据，生成器 34 与 `91fb71a4` 冻结证据按原字节保留。 [清单](manifest.json) · [捕获记录](capture.log) · [逐文件审计](DIFF.md) · [生成器 34 基线](../../entry-20261230/b1-baseline-abi126/README.md) · [历史基线](../../entry-20261215/b1-baseline/README.md)

## 捕获

1. 把本目录的 [capture.rs](capture.rs) 临时复制为隔离源码目录中的 `core/rust/crates/xiao-driver/tests/label_fhook_gen35_capture.rs`，使用生成器 35 的源码及两份锁。该 fixture 与生成器 34 的捕获程序相同。
2. 把 `XIAO_ABI126_CAPTURE_OUT` 设为空输出目录。Windows 测量设 `XIAO_ABI126_WINDOWS_FIXTURES` 为 `D:/project/Xiao/Xiao/docs/DevDocs/assets/25-label-fhook/entry-20261215/b1-baseline`，在该路径只读两份历史源码。Linux 固定写入 `/tmp/xiao-25-default-off-baseline/{plain,table}-project/main.xiao`。WSL 的 `/tmp` 用隔离的 mount namespace 和 tmpfs。
3. 用 Rust 1.96.0 执行下面的命令。八个 IR、TAC、bytecode 和 xiaoc 文件在两个宿主上逐字节一致，`windows/` 与 `posix/` 各保留四个归档和缓存索引。固定源码在 `*-project/main.xiao` 保留原字节副本。

   ~~~sh
   cargo test --offline --locked --manifest-path core/rust/Cargo.toml -j 4 -p xiao-driver --test label_fhook_gen35_capture -- --exact capture_abi_baseline
   ~~~

## 比较与回放

`label_fhook_baseline` 用冻结字节比较 plain/table 的公共产物、对应平台的缓存索引和 `.xar`，并运行两代归档。Windows 默认从 checkout 中的历史目录读取源码夹具。隔离 Windows worktree 可用 `XIAO_25_WINDOWS_BASELINE_FIXTURES` 指向历史固定路径，源码字节必须等于本目录的副本。该变量只覆盖源码路径，冻结文件从本目录读取。`db62edad` 已有的比较入口尚无此变量，合流时与 `27-yaml-native-fix` 统一路径覆盖。Linux 固定使用同一 `/tmp` 路径。

macOS 需要已经捕获的本平台六类文件，可放入 `macos/` 或经 `XIAO_25_MACOS_BASELINE_DIR` 指定。手动 runner 缺少 macOS 证据时记录 `not_run`。本次捕获和验证的平台为 Windows 与 WSL Linux。

可信新基线发布前可用 [逐文件审计](DIFF.md) 复算版本变更、ZIP CRC32 和缓存对象摘要。原生 `label_fhook_native` 的冻结更新有独立批次。
