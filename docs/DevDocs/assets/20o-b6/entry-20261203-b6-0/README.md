# B6-0 探测与冻结回执

入口 `355991a4`。本目录保留冻结候选、原始命令和输出、锁及许可、独立向量和三份教程黄金。B6 产品实施待中枢裁定。 [冻结契约](../../../20o-b6-0-freeze.md) · [B6 规划](../../../20o-b6-native-tools-plan.md) · [冻结 JSON](freeze.json) · [收口 JSON](closeout.json)

## 平台与产物

| 目标 | 实际证据 | 无依赖 / PikeVM 与压缩 / 高层 regex 对照 |
| --- | --- | ---: |
| `x86_64-pc-windows-msvc` | Windows x64 release 可执行文件，三组均执行退出 0。 [日志](logs/windows.log) | 149,504 / 1,238,016 / 1,757,184 字节 |
| `x86_64-unknown-linux-gnu` | Ubuntu 26.04 WSL2 release ELF，三组均执行退出 0。 [日志](logs/linux-wsl.log) | 476,280 / 2,066,296 / 2,791,008 字节 |
| `aarch64-apple-darwin` | WSL2 release 交叉构建，核验标准库归档哈希及三组 Mach-O ARM64 对象头。macOS 原生链接、运行和可执行文件体积归 B6D。 [标准库与命令](logs/macos-cross-setup.log) · [构建日志](logs/macos-cross.log) | 9,080 / 241,168 / 82,608 字节，均为探针 rlib |

可执行文件的具体摘要见各日志 `B|` 行。三组均包含 Rust `fmt` 实测，体积与各自启用的功能一起解读。macOS rlib 计探针 crate 本身，依赖编译见构建输出。最初对 rlib 及拆包对象运行 `llvm-objdump` 返回 1，重跑使用 `file` 并核验 Mach-O 的 magic、CPU 与目标文件类型。 [首次查验](logs/macos-cross-initial.log) · [拆包查验](logs/macos-cross-object-tool.log)

| 点测 | Windows | WSL Linux |
| --- | ---: | ---: |
| 高层 regex 的 `a.*z\|a` 全量迭代，1,024/2,048/4,096 字节 | 1.62 / 6.41 / 25.27 ms | 1.70 / 6.59 / 27.52 ms |
| PikeVM 的 `(?:a\|aa)+z` 失败查找，4/16/64/256 KiB | 0.36 / 1.45 / 5.86 / 25.44 ms | 0.35 / 1.44 / 5.83 / 23.28 ms |
| 不可压缩 1 MiB gzip 级别 6，压缩 / 解压 | 45.22 / 1.36 ms | 43.38 / 1.27 ms |

各点计时用 `Instant`，数据准备在窗口外。压缩点测含宿主包裹与向量校验，不含 Xiao 数组转换。正式性能验收采用冻结契约中的多进程方案。Windows 已实测当前 Runtime 的 `RuntimeValue` 元素槽为 80 字节，并执行 B1 fmt 资源定点。 [样本与计时源码](probe/src/lib.rs) · [正则样本](probe/src/patterns.rs) · [压缩样本](probe/src/codec.rs) · [值布局](logs/runtime-shape.log) · [B1 fmt](logs/fmt-b1.log)

## 锁、许可与向量

八包用于候选配置，另有高层对照三包。`dependencies.json` 列出各 crate 原始校验、实际 Cargo 特性、许可元数据和许可原文字节哈希。根据锁校验缓存 `.crate`，从归档提取原文，Unicode 表的许可单独保留。26 个输入向量由 Python 3.12.8 / zlib 1.3.1 生成。独立复算对比两平台 159 条记录，反向用 Python 解出 20 份 Rust 帧，并核对教程黄金。探针的定点回归包括 `(a+)+`、反向引用、嵌套深度、CRC/ISIZE/Adler 及 DEFLATE 的保留块类型。 [探针锁](probe/Cargo.lock) · [实际依赖](probe/dependencies.json) · [覆盖与许可日志](logs/dependencies.log) · [Unicode 许可](probe/licenses/regex-syntax-0.8.12/src/unicode_tables/LICENSE-UNICODE) · [向量](probe/vectors.tsv) · [向量生成](logs/vectors.log) · [独立复算](logs/reference.log)

miniz_oxide 和 simd-adler32 的许可证由上游以 Markdown 形式提供。 [miniz_oxide Apache](probe/licenses/miniz_oxide-0.9.1/LICENSE-APACHE.md) · [miniz_oxide MIT](probe/licenses/miniz_oxide-0.9.1/LICENSE-MIT.md) · [miniz_oxide Zlib](probe/licenses/miniz_oxide-0.9.1/LICENSE-ZLIB.md) · [simd-adler32 MIT](probe/licenses/simd-adler32-0.3.10/LICENSE.md)

## 回放

在本目录运行以下命令。每次使用新日志路径，脚本为各组配置分配专用目标目录。依赖已有本地缓存时可加 `--offline`。

~~~text
py -3 -B -X utf8 probe/run.py x86_64-pc-windows-msvc windows-replay.log --offline
python3 -B -X utf8 probe/run.py x86_64-unknown-linux-gnu linux-replay.log
python3 -B -X utf8 probe/run.py aarch64-apple-darwin macos-native-replay.log
bash probe/macos-cross.sh /path/to/rust-std-1.96.0-aarch64-apple-darwin.tar.xz macos-cross-replay.log
py -3 -B -X utf8 probe/reference.py windows-replay.log linux-replay.log
~~~

macOS 原生命令在 ARM64 Mac 上执行。交叉命令在 WSL/Linux x64 上使用独立 sysroot，参数为 Rust 1.96.0 对应目标归档。生成独立向量时，把新路径交给 `probe/vectors.py`。审计许可可用 `probe/dependencies.py <target> <Cargo registry/cache/index 目录>`。 [回放入口](probe/run.py) · [交叉入口](probe/macos-cross.sh) · [标准库归档](https://static.rust-lang.org/dist/2026-05-28/rust-std-1.96.0-aarch64-apple-darwin.tar.xz)

## 教程、工作区与门禁

三份候选在 `std.*` 与 `stdlib.*` 两种导入下均过当前解析器。B6D 的运行矩阵固定空 stderr、退出 0、逐字 stdout 及产品 VM/原生 O0/O3。 [regex](tutorials/regex.md) · [compression](tutorials/compression.md) · [fmt](tutorials/fmt.md) · [教程矩阵](tutorials.json) · [解析日志](logs/tutorial-syntax.log)

从仓库根运行 `bun run check:docs` 与 `bun run check:layout`。冻结规格与现行版本、依赖锁及许可、语法与黄金、工作区范围用证据审计复核。 [docs](logs/docs.log) · [layout](logs/layout.log) · [审计入口](probe/audit.py) · [审计日志](logs/audit.log)
