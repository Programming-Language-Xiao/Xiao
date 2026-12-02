# B4C 语言承载、双导入与产物

本批承接 B4A `a05d1a7f` 和 B4B `9cd0ad33`。门禁在共享工作区 `8f60be0e` 上运行。B4B 基线缺少 JSON、TOML 的登记，本批按实施规划补录两项 `planned`。状态升级和正式教程验收归 B4D。 [冻结稿](../../../20o-b4-0-freeze.md) · [机器冻结表](../entry-20261201-b4-0/freeze.json) · [B4A](../entry-20261201-b4a/README.md) · [B4B](../entry-20261202-b4b/README.md) · [B3-5C 版本范式](../../20o-b3/entry-20261128-b3-5/REPORT-C.md) · [B4 规划](../../../20o-b4-json-toml-plan.md) · [模块登记](../../../../module-registry.json)

## Intrinsic 编号与承载

编号依冻结表签名顺序追加。26 项均为零能力、全参数必填，接受位置和同名关键字。90～99 仍未分配，100 为墓碑。值槽函数返回 `int32_t` 状态，参数为对应顺序的 `const XiaoValue *`，末项为 `XiaoValue *out`。零元构造只接收 `out`。 [编号声明](../../../../../core/rust/crates/xiao-intrinsics/intrinsics.json) · [C ABI 声明](../../../../../core/rust/crates/xiao-runtime-abi/src/data.rs) · [冻结签名逐项对账](logs/carrier_types_ir_tac-storage.stdout.log)

| 编号 | 规范导出 | C 符号 |
| ---: | --- | --- |
| 64 | `stdlib.json.parse` | `xiao_runtime_json_parse` |
| 65 | `stdlib.json.stringify` | `xiao_runtime_json_stringify` |
| 66 | `stdlib.json.new_null` | `xiao_runtime_json_new_null` |
| 67 | `stdlib.json.new_bool` | `xiao_runtime_json_new_bool` |
| 68 | `stdlib.json.new_number` | `xiao_runtime_json_new_number` |
| 69 | `stdlib.json.new_string` | `xiao_runtime_json_new_string` |
| 70 | `stdlib.json.new_array` | `xiao_runtime_json_new_array` |
| 71 | `stdlib.json.new_table` | `xiao_runtime_json_new_table` |
| 72 | `stdlib.json.kind` | `xiao_runtime_json_kind` |
| 73 | `stdlib.json.as_bool` | `xiao_runtime_json_as_bool` |
| 74 | `stdlib.json.number_text` | `xiao_runtime_json_number_text` |
| 75 | `stdlib.json.as_string` | `xiao_runtime_json_as_string` |
| 76 | `stdlib.json.array_len` | `xiao_runtime_json_array_len` |
| 77 | `stdlib.json.array_get` | `xiao_runtime_json_array_get` |
| 78 | `stdlib.json.array_set` | `xiao_runtime_json_array_set` |
| 79 | `stdlib.json.array_push` | `xiao_runtime_json_array_push` |
| 80 | `stdlib.json.array_remove` | `xiao_runtime_json_array_remove` |
| 81 | `stdlib.json.table_len` | `xiao_runtime_json_table_len` |
| 82 | `stdlib.json.table_has` | `xiao_runtime_json_table_has` |
| 83 | `stdlib.json.table_get` | `xiao_runtime_json_table_get` |
| 84 | `stdlib.json.table_key_at` | `xiao_runtime_json_table_key_at` |
| 85 | `stdlib.json.table_set` | `xiao_runtime_json_table_set` |
| 86 | `stdlib.json.table_remove` | `xiao_runtime_json_table_remove` |
| 87 | `stdlib.json.equal` | `xiao_runtime_json_equal` |
| 88 | `stdlib.toml.parse` | `xiao_runtime_toml_parse` |
| 89 | `stdlib.toml.stringify` | `xiao_runtime_toml_stringify` |

`json_value` 可写入变量、静态参数和返回类型。单态推断可得到相同签名，擦除型泛型和可变参数的通用容器在静态阶段拒绝。两种 TAC 操作数宽度 `Leb128`、`FixedU16` 均编码并往返 `JsonValue` 类型与调用指令，类型字节为 20。编译期值常量、通用容器、隐式比较和显示均有拒绝用例。 [静态及 TAC 入口](../../../../../core/rust/crates/xiao-driver/tests/20o_b4_carrier.rs) · [承载首轮探针](logs/storage-probe-before.stdout.log)

VM 和 LLVM 各自进入同一份 Runtime 数据分派。原生 `XiaoValueTag::JsonValue` 为 19，以当前 Runtime 线程的强句柄持有值。调用期间借读输入，成功发布拥有的结果，失败保留 `out` 原值。读取的子树可在释放原根及其他别名后继续使用。更新交付新根，样本核对旧值及失败重试。 [共享分派](../../../../../core/rust/crates/xiao-runtime/src/data_intrinsics.rs) · [同源样本](../../../../../core/rust/crates/xiao-driver/tests/20o_b4_carrier/data.xiao) · [ABI 专项](logs/abi-verified.stdout.log)

## ABI、生成器与归档裁定

| 身份 | 差分与裁定 |
| --- | --- |
| Runtime ABI 1.20 → 1.21 | 新标签 19 及 28 个公开符号。26 个值槽函数对应上表，`xiao_runtime_json_parse_bytes` 和 `xiao_runtime_toml_parse_bytes` 使用 `const uint8_t *`、`size_t`、`XiaoValue *out`。Windows 发布静态库定义集合实测新增 28、移除 0。低层 C ABI 兼容探针接纳 1.20、1.21，拒绝 1.22。 [符号差分](logs/abi-symbol-diff-final.stdout.log) · [C 探针](probe.c) |
| 生成器 28 → 29 | 用 B4B 树生成真实 28 核心，再用仍标为 28 的接线候选逐档对照。同一 B4 源从前端拒绝变为可链接、可执行，LLVM 出现数据 ABI 声明、调用及释放。接线后的 O0/O3 LLVM SHA-256 为 `b440af60cac47277e906f9b60dfb715232a11d5cd72d7a3e8fcde6a81f478b4d`。普通对照源的四份 LLVM 文本逐字一致，SHA-256 为 `5247f7ec03bc2a59c225b498045dafeb709c7f8d1cca2cc1237fedaeb3059bf4`。差分定位到 B4 接线，随后升 29。 [真实 28 构建](logs/build-28.stderr.log) · [接线候选构建](logs/build-native-retry-28.stderr.log) · [接线前拒绝](logs/generator-before28-smoke-O0.stdout.log) · [接线后运行](logs/generator-after28-smoke-O3-run.exit) |
| `.xiaoc` / `.xar` 的容器 1.0、归档索引 1.1 | 既有索引字段足以记录生成器 29、ABI 精确范围、接口 1、规范模块及零能力需求。两份实际 B4 索引都为 1.1，裁定保留该版本。字节码内部格式为 4，新增执行类型编码，产物中的值在运行时构造。 [归档和删源回放](logs/carrier_replays_xiaoc_and_xar-verified.stdout.log) · [索引原件](windows-artifacts.zip) |
| 标准库接口 1、缓存身份 | B4 `.xiaoc` 的既有依赖段携带生成器、intrinsic 声明摘要、标准库接口和两个规范模块的类型化 IR 与导出摘要。归档缓存键纳入同样的依赖。两份 B4 样本均观察到首次物化、重复命中、摘要一致。三版控制样本在同一缓存根分别物化，29 再次命中。 [依赖生成](../../../../../core/rust/crates/xiao-driver/src/data_dependencies.rs) · [缓存与版本回执](compatibility-matrix.json) |

### 27、28、29 实测矩阵

Windows 使用三份真实核心。历史 27 及 B4B 的 28 使用 ABI 1.20，B4C 的 29 使用 ABI 1.21。控制源一致，包含一个需要 Runtime 的时间格式化调用。矩阵中 `通过` 表示 `.xar` 或 `.xiaoc` 实际回放，或 O0/O3 均通过产品校验。54 项保存了请求与响应帧、标准错误、核心退出码和响应内退出码。 [矩阵与二进制摘要](compatibility-matrix.json) · [执行原始日志](logs/compat-verified.stdout.log) · [运行命令](logs/compat-verified-command.json)

| 校验核心 | 27 控制产物 | 28 控制产物 | 29 控制产物 | 29 的 B4 产物 |
| ---: | --- | --- | --- | --- |
| 27 | 全部通过 | `.xiaoc` 通过，归档和两档原生拒绝 | 全部拒绝 | 全部拒绝 |
| 28 | 全部通过 | 全部通过 | 全部拒绝 | 全部拒绝 |
| 29 | 全部拒绝 | 全部拒绝 | 全部通过 | 全部通过 |

拒绝行的响应退出 2，用户事件数为 0。`.xiaoc` 使用 `X11-XIAOC-001`，归档和原生使用 `X17-XAR-007`。27 与 28 的控制 `.xiaoc` 同为 ABI 1.20，可以互放。27 的归档索引上限与原生生成器上限拦截 28。29 按产品既有精确 ABI 门槛拒绝 1.20 产物。 [原始协议帧和版本分流](windows-artifacts.zip)

## 双导入与隔离

| 模块 | 通过的导入与导出 | 移除与隔离 |
| --- | --- | --- |
| JSON | `std.json`、`stdlib.json` 均解析为 `stdlib.json`。覆盖限定、直接选择导入、子模块及函数别名，导出集合为 24 项。 | 移除 `parse` 返回 `X05-MODULE-005`，移除模块返回 `X05-MODULE-004`。 |
| TOML | `std.toml`、`stdlib.toml` 均解析为 `stdlib.toml`。同一测试交换缩写和全写，覆盖限定、选择导入及别名，导出集合为 2 项。 | 移除 `parse` 返回 `X05-MODULE-005`，移除模块返回 `X05-MODULE-004`。 |
| 普通包 | `datapkg.json`、`datapkg.toml` 与两个官方模块同进程加载。包内 `parse()` 各返回 `99`，官方模块继续做 TOML→JSON 映射。 | 应用直接调用内部 `json_parse` 会在静态阶段拒绝。普通包的两个模块保有各自的规范身份。 |

用真实核心覆盖两模块、两种拼写、两种导入方式及完整、移除导出和移除模块三种状态，共 24 个组合。所有缺项组合均退出 1、零用户事件，完整组合加载规范身份。回放对两套拼写分别构建 `.xiaoc` 与 `.xar`。应用源码移出原路径后，包络预检、运行、内容断言和规范模块加载均通过。ZIP 的 `isolation/` 保存精确入口的隔离证据，`replay/` 保存索引、元数据与四种执行回执。 [隔离测试](../../../../../core/rust/crates/xiao-driver/tests/20o_b4_carrier/isolation.rs) · [24 组协议原件](logs/import-removal.json) · [双拼写删源回放](logs/carrier_replays_xiaoc_and_xar-verified.stdout.log) · [原件](windows-artifacts.zip)

## Windows 原生产物与 C ABI

Windows x64 MSVC 目标使用 LLVM 22.1.2 和实际 MSVC 链接器。两套导入拼写各生成 O0、O3。四份 COFF 的产品验证为 `Complete`，声明与观察组件均为 `env`、`json`、`rc`、`toml`、`value`、`weak`，未分类 Runtime 符号为 0。探针对照 VM 的断言程序在四份映像中均退出 0，stdout 与 stderr 均为空。带截止的四次执行报 `X09-DRIVER-002`，取消和截止同到的四次执行先报 `X09-DRIVER-001`，均退出 2、stdout 为空。ZIP 保存映像、map、LLVM、`.xiaomta` 原件和逐档验证 JSON。 [精确原生复跑](logs/carrier_native_matches_vm-verified.stdout.log) · [工具链摘要](logs/toolchain-sha256.json) · [Windows 原件](windows-artifacts.zip) · [逐件摘要](windows-artifact-manifest.json)

| 样本 | 优化档 | COFF 映像 SHA-256 前缀 |
| --- | --- | --- |
| JSON 使用短写的样本 | O0 | `a451a9b4` |
| JSON 使用短写的样本 | O3 | `f4d94706` |
| TOML 使用短写的样本 | O0 | `45717929` |
| TOML 使用短写的样本 | O3 | `87cef4d5` |

独立 C 探针直接链接普通发布 Runtime，覆盖成功 `0`、空槽 `1`、槽重叠 `2`、非法 UTF-8 `4`、索引越界 `5`、类型错误 `6`。错误经现有挂起槽交付，非法 UTF-8 含 `byte_offset=1`、`line=1`、`column=2`，原输出槽可继续读。VM 另断言 JSON 句法和 TOML 日期时间的位置参数。Rust ABI 专项断言跨线程 `X06-RUNTIME-010`、受控分配失败 `X06-RUNTIME-011`、借读、释放及重试。 [C 探针命令](logs/c-probe-final-command.json) · [C 输出](logs/c-probe-final.stdout.log) · [ABI 专项](logs/abi-verified.stdout.log) · [VM 位置与控制](logs/carrier_capabilities_and_run_control-verified.stdout.log)

C 探针从原生运行入口内部设取消标记，再进入 TOML 字节解析入口，返回状态 `8`、原输出槽保留，挂起根错误为 `X09-DRIVER-001`。Fatal 快照的 `exit_code` 字段取既有值 4，`xiao_runtime_error_exit_code()` 返回进程退出码 2。TOML 的整篇宿主解析沿 B4B 裁定在宿主调用前、返回后检查运行控制。 [C 控制输出](logs/c-probe-control-verified.stdout.log) · [进程退出码](logs/c-probe-control-verified.exit) · [安全点裁定](../../../20o-b4-0-freeze.md#八toml-解析安全点)

## 验证门禁

下列日志均保存原始 stdout、stderr 及退出码。Windows 使用 `pwsh`，Rust 通过受控 Cargo `--locked` 执行，测试优化级别 1、关闭调试信息。原生测试使用明确配置的发布 Runtime。首批原生产物在 Windows 实测，维护回归补跑覆盖 Windows 和 WSL Linux。 [维护回归复跑](#维护回归-46761300685)

| 验证 | 结果与原始日志 |
| --- | --- |
| 类型、IR、TAC | `1 passed / 0 failed / 0 ignored`。[stdout](logs/carrier_types_ir_tac-storage.stdout.log) · [stderr](logs/carrier_types_ir_tac-storage.stderr.log) · [退出码](logs/carrier_types_ir_tac-storage.exit) |
| `.xiaoc`、`.xar` 回放 | `1 passed / 0 failed / 0 ignored`。[stdout](logs/carrier_replays_xiaoc_and_xar-verified.stdout.log) · [stderr](logs/carrier_replays_xiaoc_and_xar-verified.stderr.log) · [退出码](logs/carrier_replays_xiaoc_and_xar-verified.exit) |
| 能力与控制 | `1 passed / 0 failed / 0 ignored`。[stdout](logs/carrier_capabilities_and_run_control-verified.stdout.log) · [stderr](logs/carrier_capabilities_and_run_control-verified.stderr.log) · [退出码](logs/carrier_capabilities_and_run_control-verified.exit) |
| 原生及产品校验 | `1 passed / 0 failed / 0 ignored`。[stdout](logs/carrier_native_matches_vm-verified.stdout.log) · [stderr](logs/carrier_native_matches_vm-verified.stderr.log) · [退出码](logs/carrier_native_matches_vm-verified.exit) |
| Runtime ABI | `1 passed / 0 failed / 0 ignored`。[stdout](logs/abi-verified.stdout.log) · [stderr](logs/abi-verified.stderr.log) · [退出码](logs/abi-verified.exit) |
| B3 载体 | 默认 6 项通过、1 项忽略，使用两份发布 Runtime 单独精确执行原生入口，`1 passed / 0 failed / 0 ignored`。[默认 stdout](logs/b3-carrier-verified.stdout.log) · [默认 stderr](logs/b3-carrier-verified.stderr.log) · [默认退出码](logs/b3-carrier-verified.exit) · [原生 stdout](logs/b3-native-verified.stdout.log) · [原生 stderr](logs/b3-native-verified.stderr.log) · [原生退出码](logs/b3-native-verified.exit) |
| B1 回归 | Windows VM、原生各精确 1 项通过，计数守卫 28/28。按 B3 交接名单核对全仓的资源 18/18、契约 9/9。旧性能批次的 721 个历史样本本批未重跑。[VM](logs/b1-vm.stdout.log) · [原生](logs/b1-native.stdout.log) · [守卫](logs/b1-guard.stdout.log) · [名单对账](logs/b1-workspace-audit.stdout.log) |
| workspace | 204 组，1,892 通过、0 失败、71 忽略、26 筛选排除，退出 0。[stdout](logs/workspace-verified.stdout.log) · [stderr](logs/workspace-verified.stderr.log) · [退出码](logs/workspace-verified.exit) |
| Clippy `--all-targets -- -D warnings` | [stdout](logs/clippy-verified.stdout.log) · [stderr](logs/clippy-verified.stderr.log) · [退出码](logs/clippy-verified.exit) |
| Benchmark 锁 | [stdout](logs/bench-lock.stdout.log) · [stderr](logs/bench-lock.stderr.log) · [退出码](logs/bench-lock.exit) |
| `cargo fmt --all --check` | [stdout](logs/fmt-verified.stdout.log) · [stderr](logs/fmt-verified.stderr.log) · [退出码](logs/fmt-verified.exit) |
| docs | [stdout](logs/docs-verified.stdout.log) · [stderr](logs/docs-verified.stderr.log) · [退出码](logs/docs-verified.exit) |
| layout | [stdout](logs/layout-verified.stdout.log) · [stderr](logs/layout-verified.stderr.log) · [退出码](logs/layout-verified.exit) |
| 文档覆盖率 | 公共 API 6,360/6,360（100%），全仓 13,044/14,465（90.18%）。[stdout](logs/coverage-verified.stdout.log) · [stderr](logs/coverage-verified.stderr.log) · [退出码](logs/coverage-verified.exit) |
| Git 差异与边界 | [diff stdout](logs/git-diff-check.stdout.log) · [diff stderr](logs/git-diff-check.stderr.log) · [diff 退出码](logs/git-diff-check.exit) · [保护路径与暂存区](logs/source-audit.stdout.log) |

补录 `planned` 后，B3 的导出与隔离检查、B1 的登记清单检查和两条教程登记检查各精确命中一项通过。交付时 HEAD 为 `8f60be0e`，暂存区为空。共享工作区另有 `tools/gates/b3-module-performance.py` 的性能门禁差分。 [B3](logs/b3-registry-verified.stdout.log) · [B1 清单](logs/b1-registry-contract.stdout.log) · [B1 教程契约](logs/b1-registry-tutorial.stdout.log) · [B1 教程探针](logs/b1-registry-probe.stdout.log) · [路径核对](logs/source-audit.stdout.log)

## 失败与重试

| 首次观察 | 处理与复验 |
| --- | --- |
| `ArchiveIndex` 缺少测试直接序列化所需的 trait。早期导入字典误建值槽，限定及根命名空间拼写的载体检查失败。 | 回执通过索引字段生成 JSON，复用模块身份与加载顺序。重试覆盖两档 TAC、双导入、缺项和隔离。 [首败](logs/carrier-first.stderr.log) · [导入重试](logs/carrier-qualified.stderr.log) · [最终类型入口](logs/carrier_types_ir_tac-storage.stdout.log) |
| 可变参数、擦除型泛型和推断完成前的通用数组可传入数据值。 | 接线拒绝通用容器及擦除类型变量，推断结束后复查相关约束。精确入口保留单态推断正例，负例退出 1、零事件。 [首轮探针](logs/storage-probe-before.stdout.log) · [复跑](logs/carrier_types_ir_tac-storage.stdout.log) |
| 旧的未分配编号与 JSON/TOML 缺失断言失效。LLVM 新接线触发纯模块依赖方向守卫。控制归档测得 1,167 字节，原基线为 1,166。 | 缺失守卫移至空号或缺少官方源码的样本，抽出产物组件映射，沿实测更新归档基线。 [旧断言](logs/workspace-initial.stdout.log) · [依赖方向](logs/workspace-retry.stdout.log) · [体积差分](logs/workspace-delivery.stdout.log) · [全仓复跑](logs/workspace-verified.exit) |
| Windows 并发运行和重链争用同一测试映像，`LNK1104`。删源回放曾按便携目标比对本机缓存 `.xiaoc`。 | 共用 Cargo 构建目录的门禁串行调用，按运行协议的目标三元组比对从缓存反解的 TAC。 [链接首败](logs/workspace-third.stderr.log) · [回放首败](logs/replay-delivery.stderr.log) · [回放复跑](logs/carrier_replays_xiaoc_and_xar-verified.exit) |
| 三核心脚本的参数名与协议 `output` 冲突，初次控制原生缺可校验元数据。C 探针曾混用 Fatal 快照字段和进程退出码。 | 独立写入协议帧，控制源调用 Runtime 以生成可校验元数据，使用真实 1.20 发布库重跑旧版本。C 探针分别断言两个字段。 [协议首败](logs/compat-preview.stderr.log) · [元数据重试](logs/compat-retry.stderr.log) · [C 首败](logs/c-probe-control.stderr.log) · [最终矩阵](logs/compat-verified.stdout.log) · [C 复跑](logs/c-probe-control-verified.stdout.log) |
| 布局首跑缺目录职责和阶段说明，产物校验文件超过行数上限。覆盖率首跑有公共声明缺文档。回执初次检查时部分门禁日志尚未落盘。 | 补齐目录说明及新公开 API 文档，按职责拆分组件映射，待日志全部写入后复跑文档引用。 [布局首败](logs/initial-layout.stdout.log) · [覆盖首败](logs/initial-coverage.stdout.log) · [引用首败](logs/docs-links-first.stdout.log) · [布局复跑](logs/layout-verified.exit) · [覆盖复跑](logs/coverage-verified.exit) |
| registry 首轮核对发现基线缺少两条 `planned` 登记。补录后，一个 B1 用例因过滤名错误命中零项。 | 按实施规划补登记，按源码里的完整名称重跑，B1 入口精确通过。 [首次核对](logs/source-audit-first.stderr.log) · [零命中](logs/b1-registry-contract-filter.stdout.log) · [最终核对](logs/source-audit.stdout.log) · [B1 重试](logs/b1-registry-contract.stdout.log) |

Windows 封存逐件重读核对 386 项。ZIP SHA-256 为 `6c8d850eba7c51561f5e735c45d2082e5ad0d646293fdcefa0bc6dcbe5b0872b`。旧版本二进制和控制产物用于兼容对照，B4 的映像、回放和诊断均来自 B4C 精确入口。 [封存脚本](pack-evidence.py) · [封存日志](logs/pack-evidence.stdout.log) · [逐件清单](windows-artifact-manifest.json)

### 维护回归 46761300685

第 1 次运行的源码为 `0f2fcbbe`。Linux 与 Windows 原生作业失败，macOS 作业取消，Linux 默认 workspace 测试通过。原始日志 ZIP 的 SHA-256 为 `03e451969f6aa0b8b4f6e31fc9d1e14dd15af7e489ea2560c365ba32475d4fe6`。 [CI 运行](https://github.com/Programming-Language-Xiao/Xiao/actions/runs/46761300685) · [原始日志 ZIP](logs/maintenance-46761300685/ci-attempt-1.zip) · [作业状态](logs/maintenance-46761300685/ci-jobs.json)

| 首败 | 同步内容 |
| --- | --- |
| Linux 发布库逐符号链接核对报告 46 项失配。本机 WSL 用相同门禁复现 46 项，退出 101。 | 对 28 个 JSON/TOML 导出和 17 个既有输出槽入口登记 `xiao_runtime_value_release_strong` 的链接依赖。并发入口按观测登记强、弱释放符号。门禁继续逐项核对组件集合相等、依赖存在及零未分类符号。 [WSL 首败](logs/maintenance-46761300685/linux-before-components.stderr.log) · [复跑](logs/maintenance-46761300685/linux-after-components.stdout.log) |
| Windows 与 Linux 的日志配额、运行控制和原生教程共用生成器断言，实测 `29`、期望 `28`。两端本地的配额和运行控制首跑均退出 101。 | 生成器和 ABI 上下界逐项与当前版本常量做精确比较。版本为 ABI 1.21、生成器 29。配额、运行控制、产品组件和 COFF 链接映射继续执行原有断言。 [Windows 首败](logs/maintenance-46761300685/windows-before-quota.stderr.log) · [WSL 首败](logs/maintenance-46761300685/linux-before-control.stderr.log) · [共用断言](../../../../../core/rust/crates/xiao-driver/tests/support/b3_log_native.rs) |
| B3-5E 日志性能步骤以退出 18 拒绝新产物身份。 | 采样和现场审计同步为 ABI 1.21、生成器 29。三平台 B3-5D 历史产物按封存的 ABI 1.20、生成器 28 复核通过，原有九项负例自测通过。 [历史审计](logs/maintenance-46761300685/audit-history-three-platforms.stdout.json) · [负例自测](logs/maintenance-46761300685/audit-history.stdout.json) |
| WSL 的 B3 原生补跑首轮缺少源码快照中的历史清单，编译退出 101。 | 补齐同一源码树的清单后，原入口精确通过。 [首次编译](logs/maintenance-46761300685/linux-after-b3-native.stderr.log) · [重试](logs/maintenance-46761300685/linux-after-b3-native-retry.stdout.log) |

Windows MSVC 与 WSL Ubuntu 26.04 均使用 Rust 1.96.0，Clang 分别为 22.1.2 和 21.1.8。修复前后各自使用同一普通发布库和固定时钟库。下表的精确入口每次均为 1 通过、0 失败、0 忽略，原始 stdout、stderr、命令和退出码同目录保存。两端均通过 Mach-O 组件夹具和 ARM64 对象读取测试。macOS 作业取消，本次无该宿主的原生复跑。 [Windows 工具及库摘要](logs/maintenance-46761300685/windows-toolchain.log) · [WSL 工具及库摘要](logs/maintenance-46761300685/linux-toolchain.log)

| 验证 | Windows MSVC | WSL Linux |
| --- | --- | --- |
| 发布库组件 | LLVM 单元测试 61 通过，含 ELF、COFF、Mach-O 夹具。 [stdout](logs/maintenance-46761300685/windows-after-codegen.stdout.log) | 逐一链接 210 个实际导出，另跑 LLVM 单元测试 61 通过。 [导出](logs/maintenance-46761300685/linux-after-components.stdout.log) · [单元测试](logs/maintenance-46761300685/linux-after-codegen.stdout.log) |
| 日志共享配额、运行控制 | [配额](logs/maintenance-46761300685/windows-after-quota.stdout.log) · [控制](logs/maintenance-46761300685/windows-after-control.stdout.log) | [配额](logs/maintenance-46761300685/linux-after-quota.stdout.log) · [控制](logs/maintenance-46761300685/linux-after-control.stdout.log) |
| 日志教程、能力拒绝及释放 | [教程](logs/maintenance-46761300685/windows-after-tutorial.stdout.log) · [能力](logs/maintenance-46761300685/windows-after-capabilities.stdout.log) | [教程](logs/maintenance-46761300685/linux-after-tutorial.stdout.log) · [能力](logs/maintenance-46761300685/linux-after-capabilities.stdout.log) |
| B3 原生载体 | [stdout](logs/maintenance-46761300685/windows-after-b3-native.stdout.log) | [stdout](logs/maintenance-46761300685/linux-after-b3-native-retry.stdout.log) |
| B4 双导入原生载体 | O0/O3 共四份 COFF `Complete`。 [stdout](logs/maintenance-46761300685/windows-after-b4-native.stdout.log) · [验证回执](logs/maintenance-46761300685/windows-b4-native-verification.json) | O0/O3 共四份 ELF `Complete`。 [stdout](logs/maintenance-46761300685/linux-after-b4-native.stdout.log) · [验证回执](logs/maintenance-46761300685/linux-b4-native-verification.json) |
| B3-5E 日志性能 | 九个组合各五批，采样与审计均退出 0。 [审计](logs/maintenance-46761300685/windows-performance-full-audit.stdout.json) | 九个组合各五批，采样与审计均退出 0。 [审计](logs/maintenance-46761300685/linux-performance-full-audit.stdout.json) |

格式、文档链接、目录、文档覆盖率及工作区差异检查退出 0。 [格式](logs/maintenance-46761300685/fmt.exit) · [文档](logs/maintenance-46761300685/docs.stdout.log) · [目录](logs/maintenance-46761300685/layout.stdout.log) · [文档覆盖率](logs/maintenance-46761300685/coverage.stdout.log) · [差异](logs/maintenance-46761300685/git-diff-check.exit)

## 维护回归 46771912556 的失败与修正

attempt 1/2 的 macOS 作业在 `Run B3-7G module resource tests (macOS)` 失败，根因是
`b3_args_cli_native` 用 `XIAO_B3_1_NATIVE_ARTIFACT`（生成器 23、ABI 1.20）调用
`NativeMetadata::validate`，而该函数要求产物 ABI 等于当前常量；B4C 升到 1.21 后历史夹具被
`X17-XAR-007` 拒绝。

修正：`validate` 的 ABI 判定改为范围语义——产物 `runtime_abi_min/max` 不得高于当前
`ABI_ENCODED_VERSION`，且必须落在调用方给定的 `NativeRuntimeSupport.runtime_abi` 范围内。
当前生成器产物仍以精确 ABI 生成并由 support 约束，历史夹具按其自身版本校验。
`env_abi_fatal` 的 “环境视图锁未中毒” 输出是该用例的预期路径（C ABI 捕获中毒并交付 8），
不是失败。

二次修正：`b3_args_cli_native` 用 `Default::default()`（当前 ABI 1.21）校验历史夹具（声明 1.20），范围检查按语义应拒绝。三次修正：即使换成历史 ABI support，`validate` 仍因 `current_standard_library_identity()` 变化（B4 新增 json/toml）拒绝旧产物——这是兼容矩阵的正确方向（旧核心拒绝新产物，新核心不把旧身份当当前兼容）。测试改断言“旧身份应被拒绝”，保留元数据可读与生成器/指纹可区分两项核心断言。

本地：`xiao-codegen-llvm` 测试与 workspace 全量通过；macOS 原生夹具由维护回归复跑验证。
