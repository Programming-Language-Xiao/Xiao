# B6C 格式化、语言承载与产物

入口为 `3bfab051`。正则复用 B6A 的 PikeVM 和 Unicode 16.0.0 表，压缩复用 B6B 的 flate2 编码和 zlib-rs 解码。三模块通过同一套借读参数、独立拥有结果的值槽接入 VM 和 LLVM。 [冻结稿](../../../20o-b6-0-freeze.md) · [冻结表](../entry-20261203-b6-0/freeze.json) · [B6A](../entry-20261203-b6a/README.md) · [B6B](../entry-20261203-b6b/README.md)

## 编号和版本

| 编号 | 规范导出 | C ABI 符号 |
| ---: | --- | --- |
| 126 | `stdlib.regex.compile` | `xiao_runtime_regex_compile` |
| 127 | `stdlib.regex.find` | `xiao_runtime_regex_find` |
| 128 | `stdlib.regex.is_full_match` | `xiao_runtime_regex_is_full_match` |
| 129 | `stdlib.regex.captures` | `xiao_runtime_regex_captures` |
| 130 | `stdlib.regex.replace_all` | `xiao_runtime_regex_replace_all` |
| 131 | `stdlib.compression.gzip_compress` | `xiao_runtime_compression_gzip_compress` |
| 132 | `stdlib.compression.gzip_decompress` | `xiao_runtime_compression_gzip_decompress` |
| 133 | `stdlib.compression.zlib_compress` | `xiao_runtime_compression_zlib_compress` |
| 134 | `stdlib.compression.zlib_decompress` | `xiao_runtime_compression_zlib_decompress` |
| 135 | `stdlib.fmt.format_text` | `xiao_runtime_fmt_format_text` |
| 136 | `stdlib.fmt.format_integer` | `xiao_runtime_fmt_format_integer` |
| 137 | `stdlib.fmt.format_float` | `xiao_runtime_fmt_format_float` |

`regex_program` 使用 C ABI 标签 23、TAC 类型标签 24，支持线程内变量、赋值、独立保留和静态函数签名。显示、相等、动态实参、容器元素、常量和线程传输均拒绝。新增调用按声明顺序接纳位置和同名实参，效果为 `allocates`，能力掩码为 0。编号 100 仍是墓碑。 [声明](../../../../../core/rust/crates/xiao-intrinsics/intrinsics.json) · [类型和 TAC 精确入口](logs/types-initial.stdout.log)

升版前，已接线核心用 ABI 1.22、生成器 30 写出 B6 归档和字节码并回放成功。入口基线以同样的版本号读取该字节码，因类型标签 24 未知报 `X11-XIAOC-001`，退出 2、零事件。声明对账确认 12 个符号和一个值标签追加后，ABI 升至 **1.23**，生成器升至 **31**。归档索引使用 **1.1**，标准库接口用 **1**，`.xiaoc` 与 `.xar` 外层用 **1.0**，TAC 字节码格式用 **1**。 [升版前回放](logs/pre-version-verified.stdout.log) · [声明差分](logs/pre-version-declarations.stdout.log) · [发布符号](logs/windows-symbols.stdout.log)

| 生产 → 消费 | `.xiaoc` | `.xar` | 原生验证 |
| --- | --- | --- | --- |
| 30 → 30 | 通过 | 通过 | O0/O3 通过 |
| 31 → 31 | 通过 | 通过 | O0/O3 通过 |
| 30 → 31 | `X11-XIAOC-001` | `X17-XAR-007` | `X17-XAR-007` |
| 31 → 30 | `X11-XIAOC-001` | `X17-XAR-007` | `X17-XAR-007` |

两代核心各自重建同一份 B5 源码，归档冷写与热命中的摘要相同，移走应用源码后进行双向预检。矩阵另含两种导入生成的 B6 产物，共 32 项。跨代拒绝均退出 2、零用户事件。 [兼容矩阵](compatibility-matrix.json) · [原始输出](logs/compatibility-first.stdout.log) · [退出码](logs/compatibility-first.exit)

## 格式化与双导入

模板允许 0～32 个重复使用同一实参的字段。`{{`、`}}` 输出单个花括号，宽度按 Unicode 标量计算，居中时多余的一格放右。整数先保留符号再换进制，定点从精确 binary64 取最近偶数并保留负零。精确回归覆盖最大有限值、精度 0～17、模板与文本字节上限、字段计数、宽度与输出预算、优先级、取消及受控分配重试。 [格式](logs/fmt-semantics-first.stdout.log) · [错误与限额](logs/fmt-limits-first.stdout.log) · [控制](logs/fmt-control-first.stdout.log)

三份冻结教程草案在当前产品 VM 中各测两种导入。六次执行均逐字匹配 UTF-8 stdout 黄金、stderr 为空、退出 0。 [教程矩阵](../entry-20261203-b6-0/tutorials.json) · [实测](logs/tutorial-vm-retry.stdout.log)

| 两种导入 | 规范身份 | 新增导出 | 一并回归 |
| --- | --- | ---: | --- |
| `std.regex` / `stdlib.regex` | `stdlib.regex` | 5 | — |
| `std.compression` / `stdlib.compression` | `stdlib.compression` | 4 | — |
| `std.fmt` / `stdlib.fmt` | `stdlib.fmt` | 3 | `pad_left`、`pad_right`、`format_int` |

15 个导出分别运行两种拼写、三种导入方式、完整源码、删除导出和删除模块，共 270 项。删除导出报 `X05-MODULE-005`，删除模块报 `X05-MODULE-004`，均退出 1、零事件。混合拼写只加载一次规范模块，普通包中的三个同名子模块各用自己的签名和值。B1 的三项输出和参数域继续按 B1 源码回归。新增范围分别登记 `stdlib.regex`、`stdlib.compression`、`stdlib.fmt.template`，状态均为 `planned`。 [隔离入口](logs/types-initial.stdout.log) · [登记](../../../../module-registry.json)

## 产物

Windows x64 的两种导入分别实际构建 O0、O3。四份 COFF 均为 `Complete`，声明与观测组件均为 `compression`、`containers`、`env`、`fmt`、`rc`、`regex`、`value`、`weak`，未分类 Runtime 符号为零。每份映像都链接 12 个新增入口，产品验证器报告的摘要与映像一致。直接运行退出 0，stdout 与 stderr 均为空。截止退出 2，取消与截止同时出现时优先报告取消。 [Windows 精确入口](logs/native-first.stdout.log) · [退出码](logs/native-first.exit)

| 映像 | O0 摘要前缀 | O3 摘要前缀 |
| --- | --- | --- |
| Windows，正则主导入为 `std.regex` | `64e6b4ad` | `3d8c3dda` |
| Windows，正则主导入为 `stdlib.regex` | `c5021fb1` | `2d8572fc` |
| Linux，正则主导入为 `std.regex` | `06aada89` | `ab0456ee` |
| Linux，正则主导入为 `stdlib.regex` | `e5bdbda3` | `b104d657` |

单入口 COFF 链接确认 12 个入口各自保留强释放与弱释放。JSON、TOML 的 `parse_bytes` 单入口只保留强释放。发布静态库新增符号与冻结表逐项相符，四份 B6 映像的 PE 导出表为空，动态导入为 Windows 系统库。 [单入口链接](logs/windows-symbols.stdout.log) · [退出码](logs/windows-symbols.exit)

C 探针直接链接发布 Runtime 并调用全部 12 个入口，验证 16 字节值槽、标签 23、独立保留、输出失败原子性和状态 0/1/2/3/6。入口内取消返回状态 8、保留原输出并令进程退出 2。Rust 定点另检查正则程序、字符串和数组跨线程拒绝 `X06-RUNTIME-010`、分配失败 `X06-RUNTIME-011`、安全重试及对象释放。 [C 探针](probe.c) · [C 调用](logs/c-probe.stdout.log) · [C 取消](logs/c-probe-control.stdout.log) · [Rust ABI](logs/abi-exact.stdout.log)

两种导入均用能力 0 直接运行，验证冷写、热命中、移走应用源码后的 `.xiaoc` 和 `.xar` 独立回放。载体沿用工具链的官方标准库加载器，登记三份规范模块指纹、intrinsic 摘要、生成器与标准库接口版本。 [便携产物](logs/replay-evidence.stdout.log) · [能力与控制](logs/control-evidence.stdout.log)

| 平台 | 原件与验证 |
| --- | --- |
| Windows MSVC x64 | 两种导入的 O0/O3 COFF、运行控制及产品验证。 [输出](logs/native-first.stdout.log) · [工具链](logs/windows-toolchain.stdout.log) |
| Linux GNU x64 | 两种导入的 O0/O3 ELF 均为 `Complete`。从静态库逐一链接 257 个 ABI 导出，组件声明与实际符号一致。四份映像的动态表仅见系统依赖。 [运行](logs/linux-native-offline.stdout.log) · [组件](logs/linux-symbols.stdout.log) · [动态符号与依赖](logs/linux-dynamic-symbols.stdout.log) |
| macOS ARM64 | 交叉构建发布 Runtime 静态库，核对 Mach-O ARM64 对象头及 12 个新增 ABI 符号。原生链接和执行归 B6D。 [构建摘要](logs/macos-cross.stdout.log) · [符号与对象头](logs/macos-symbols-retry.stdout.log) |

ZIP 收录 Windows、Linux 原生映像、Windows 链接映射及元数据节、LLVM 文本、归档和字节码、协议帧、生产验证 JSON 和 C 探针。封存逐件重读核验 698 项。两份产品锁及冻结稿与入口基线逐字对账。 [产物原件](carrier-artifacts.zip) · [逐件摘要](carrier-artifact-manifest.json) · [封存](logs/pack-first.stdout.log) · [冻结差异检查](logs/frozen-diff.exit) · [三目标特性树](logs/feature-closure.stdout.log)

## 失败与重试

| 首轮观察 | 修正与复验 |
| --- | --- |
| 生命周期映射的类型分支拼接错误，随后错误类别导入指向类型别名。 | 修正两处 Rust 接线，未升版的核心成功构建。 [首轮](logs/check-initial.stderr.log) · [第二轮](logs/check-retry.stderr.log) · [构建](logs/pre-version-build.exit) |
| 载体夹具误用数组声明拼写，最小整数的直接字面量推导为 `lint`，数组下标写入触发已有生产降级缺口。 | 用现有语言语法初始化变量，由 `int` 运算生成最小整数，用 `array_push` 检验独立数组。 [解析](logs/pre-version-probe.stderr.log) · [类型](logs/pre-version-probe-retry.stderr.log) · [选择器](logs/pre-version-probe-final.stderr.log) |
| VM 的显式执行登记缺少 regex 和 compression。 | 登记规范模块，升版前回放通过。 [首轮](logs/pre-version-difference.stderr.log) · [复跑](logs/pre-version-verified.stdout.log) |
| 两轮 Clippy 分别拒绝冗余结构更新、重复一次字符串，以及常量断言。 | 简化输出构造和测试向量，同步当前版本断言，复跑通过。 [首轮](logs/clippy-first.stderr.log) · [第二轮](logs/clippy-retry.stderr.log) · [复跑](logs/clippy-final.exit) |
| WSL 离线缓存缺少 `zlib-rs 0.6.9`，在线补取超时。 | 校验 Windows 缓存的 crate SHA-256 后补入同版索引和压缩包。 [离线首轮](logs/linux-native.stderr.log) · [联网](logs/linux-fetch.stderr.log) · [缓存校验](logs/linux-seed.stdout.log) |
| macOS ARM64 静态库已交叉构建，LLVM 21 的符号工具无法读取 Rust 1.96 携带的 LLVM 22 位码。 | 保留交叉库并使用 Windows LLVM 22 检查符号和 Mach-O 目标头。 [首轮](logs/macos-cross.stderr.log) · [复跑](logs/macos-symbols-retry.exit) |
| ABI 升版后，固定归档的实测尺寸从 1,169 降至 1,168 字节。 | 复核并同步固定归档尺寸，固定字节码仍为 1,256 字节。 [首轮](logs/size-first.stderr.log) · [复跑](logs/size-retry.exit) |
| 全仓首轮的 B1 导出清单只包含旧三项，性能夹具拼入整个模块后触发新私有原语的作用域校验。 | 扩充实际导出断言，直接从标准库取被测 B1 函数正文，保留黄金、计时窗口和预算。 [全仓首轮](logs/workspace-release.stdout.log) · [B1 功能复跑](logs/b1-contract-retry.stdout.log) · [全仓复跑](logs/workspace-release-retry.exit) |
| 布局门禁发现 B6 载体夹具目录缺少 README。 | 补齐夹具职责、样例和精确入口。 [首轮](logs/layout-first.stdout.log) · [复跑](logs/layout-retry.exit) |
| B1 原生精确入口首轮缺少目标三元组。 | 为复跑显式设置 Windows MSVC 目标。 [首轮](logs/b1-native.stderr.log) · [复跑输出](logs/b1-native-retry.stdout.log) |
| 教程补测使用了带连字符的临时模块文件名，触发源码名校验。 | 用下划线生成临时文件名，六项黄金复跑通过。 [首轮](logs/tutorial-vm.stderr.log) · [复跑](logs/tutorial-vm-retry.exit) |

## 门禁

| 门禁 | 实测 |
| --- | --- |
| B6 类型、回放、能力控制、Windows 原生 | 各精确命中 1 通过、0 失败、0 忽略。 [类型](logs/types-initial.stdout.log) · [回放](logs/replay-evidence.stdout.log) · [控制](logs/control-evidence.stdout.log) · [原生](logs/native-first.stdout.log) |
| B5 载体回归 | 默认 3 通过，Windows 原生另行精确命中 1 通过、0 失败、0 忽略。 [默认](logs/b5-regression.stdout.log) · [原生](logs/b5-native.stdout.log) |
| B1 产品回归 | 七库 20/20 入口、9 项契约、18 项资源和 5 项默认性能测试通过。两个精确目标均为 1 通过、0 失败、0 忽略，计数守卫 28/28。 [契约](logs/b1-contract-retry.stdout.log) · [VM](logs/b1-vm.stdout.log) · [Windows](logs/b1-native-retry.stdout.log) · [守卫](logs/b1-guards.stdout.log) |
| Rust workspace 发布构建 | 208 组，1,973 通过、0 失败、79 忽略。 [标准输出](logs/workspace-release-retry.stdout.log) · [标准错误](logs/workspace-release-retry.stderr.log) · [退出码](logs/workspace-release-retry.exit) |
| Clippy、Rust 格式与基准锁 | 各退出 0。 [Clippy](logs/clippy-close.exit) · [格式](logs/fmt-close.exit) · [基准锁](logs/lock-benchmark.exit) |
| 文档、布局及 UseDocs | 各退出 0。 [文档](logs/docs-final.exit) · [布局](logs/layout-retry.exit) · [UseDocs](logs/usedocs-first.exit) |
| 文档覆盖率 | 公共 API 6,471/6,471（100.00%），全仓 13,536/15,017（90.14%）。 [原始计数](logs/coverage-close.stdout.log) · [退出码](logs/coverage-close.exit) |
| Git 空白检查 | 已跟踪差分和新增源文档均通过。 [差分](logs/git-diff-check.exit) · [新增文件](logs/git-new-files-check.exit) |

Windows 工程门禁由 `pwsh` 执行。各门禁按名称并列保存原始命令、stdout、stderr 和退出码。汇总逐项核对精确命中、兼容矩阵、归档校验及全仓计数。 [验收对账](logs/evidence-audit.stdout.log) · [退出码](logs/evidence-audit.exit)

## 维护回归 47063822528 的失败与修正

attempt 1 的 Linux 与 macOS 在 `Run and audit B3-5E release log performance` 退出 1：B6C 把生成器升到 31、ABI 升到 1.23 后，`tools/gates/b3-log-{audit,performance}.py` 中硬编码的期望仍为 30 / 65558，审计与采样身份不符。

修正：两个工具的当前版本期望同步为 31 / 65559（历史版本仍为 28 / 65556）。版本升级的连锁维护清单应包含全部性能与审计工具的硬编码期望。
