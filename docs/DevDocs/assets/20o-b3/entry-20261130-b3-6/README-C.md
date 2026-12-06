# 20O-B3-6C VM、LLVM 与归档回执

Windows 和 Linux 的 `carrier_replays_xiaoc_and_xar` 均精确通过 1 项，失败 0、忽略 0。
六模块混合程序经源码 VM、删源后的 `.xiaoc` 和真实 `.xar` 得到一致的输出、事件和错误码。
Windows 两档的 28 份原生产物均通过产品级 COFF `Complete`。Linux 的 28 份 ELF 产物均通过产品验证。
macOS arm64 缺本地宿主，回执由维护回归 `46419904872`（提交 `dad64111`）补齐：三平台各跑五个 carrier 入口与原生载体入口，六个作业全部成功。本批原件供 Windows 和 Linux 复核。
[Windows 回放](logs/c/carrier-c-final.stdout.log) · [Linux 回放](logs/c/linux-carrier-final.stdout.log) ·
[逐件原生回执](logs/c/native-products.json)

## 入口身份

从已含 A、B 批的 `541e1cfce812fc962c5fda4ac1ad3ccfbb65c570` 开始，
tree 为 `4d62a056d027fc40dc88ca391373f90af4cf903c`。普通 Windows release 核心和两平台静态库先从该入口构建。
测试期间工作区前进到 `c54474138f983ac7653f0e4adc599ff7d9ff6137`，tree 为 `544bb607e372e90d24f23cec6be06ecc03d420ee`。
其增量是 22C 子 VM 的共享事件缓冲修复和历史诊断资料。封存的回放及原生矩阵在新 HEAD 上运行。
本批工作区包含集成测试和取证资料。
Rust 固定为 1.96.0，Windows 记录由 PowerShell 7.6.10 捕获。使用独立的 Cargo target、Runtime、
应用 cwd、Xiao 缓存和产物目录。两份 Cargo 锁和冻结夹具摘要已复算。
[Git 入口](logs/c/entry-identity.stdout.log) · [工具与夹具摘要](logs/c/windows-tool-hashes.json) ·
[最终 HEAD](logs/c/head-identity.stdout.log) · [变更路径](logs/c/head-history.stdout.log) ·
[HEAD 切换时间](logs/c/head-reflog.stdout.log) ·
[受保护路径检查](logs/c/protected-diff.json) · [A 批](README-A.md) · [B 批](README-B.md) ·
[B3-6 计划](../../../20o-b3-6-carrier-plan.md)

混合夹具从 `std.time`、`stdlib.args`、`std.cli`、`stdlib.fs`、`std.env`、`stdlib.log`
调用全部 16 个导出，带固定时钟、合成 argv/env 和独立的 `demo` 目录。
B 入口和 C 的两个入口对该夹具运行相同的双宽度生产 TAC 检查。Windows 的三份结果分别在
`Leb128` 和 `FixedU16` 下得到相同的 TAC SHA-256。C 的原生驱动把构建返回的前端 IR 与本次 VM
所用的 IR 逐字对账。跨任务比较仅归一化应用模块路径，混合归档入口 TAC 仅将目标切到 `portable`。
[B 回归](logs/c/carrier-b-final.stdout.log) · [C 回放原件](logs/c/replays.zip) ·
[同源及原件复核脚本](logs/c/seal.py)

## 入口矩阵

下表为 Windows 和 Linux 各自完成的场景。冻结教程分别使用 `std.*` 和 `stdlib.*` 两条导入，
每条源码 VM 和删源回放均核对 UTF-8/LF 黄金。原生使用实际传入的程序路径核对 `args.program_name`。
time 和 log 教程链接启用 `test-failpoints` 的 release Runtime 以使用固定时钟。
[冻结黄金](../entry-20261124-b3-0e/tutorials.json) · [回放原件](logs/c/replays.zip)

| 样本 | 源码 VM | 删源 `.xiaoc` | 删源 `.xar` | 原生 O0/O3 正向 | 黄金字节数 |
| --- | ---: | ---: | ---: | ---: | ---: |
| time 双路径 | 2 | 2 | 2 | 4 | 80 |
| args 双路径 | 2 | 2 | 2 | 4 | 54 |
| cli 双路径 | 2 | 2 | 2 | 4 | 58 |
| fs 双路径 | 2 | 2 | 2 | 4 | 32 |
| env 双路径 | 2 | 2 | 2 | 4 | 55 |
| log 双路径 | 2 | 2 | 2 | 4 | 103 |
| 六模块混合 | 2 种运行输入及 1 个错误场景 | 同左 | 同左 | 4，普通发布及固定钟各两档 | 见夹具及事件原件 |

各教程的两条路径均退出 0，归档按规范闭包登记。time 另需 `stdlib.text`，fs 另需 `stdlib.os`。
源码 VM 对部分教程内联助手函数，归档通过宿主加载，因此教程对账用户输出、加载与错误事件。
混合程序对账全部事件，首条入口加载名随载体为 `main`、宿主目标或 `portable`。
在固定时钟下，三种载体的默认输入、替换 argv/env、未捕获错误分别得到 293、298、304 条事件，丢弃数均为 0。
前两组退出 0，负时长组在已交付预期输出后报 `X06-RUNTIME-012`，退出 3。各轮结束后 `demo` 为空。
[三路协议事件及输出](logs/c/replays.zip)

两平台另外用普通 release 核心各执行 39 次协议运行，覆盖 13 份样本的源码、`.xiaoc` 和 `.xar`，均退出 0。
time 教程保持冻结输出，log 与混合程序使用实际墙钟并核对日志正文和时间格式。
[Windows 命令](logs/c/windows-vm-release-head.json) · [Linux 命令](logs/c/linux-vm-release.json) ·
[Windows 发布核心协议原件](logs/c/windows-vm-release-head.zip) ·
[Linux 协议及 Windows 首轮原件](logs/c/release-vm.zip) · [最新发布摘要](logs/c/head-release-manifest.json)

## 缓存与归档

| 观察 | 实测 |
| --- | --- |
| 源码 VM 物化缓存 | 空根返回 `written / cache_miss`，重复请求返回 `hit / cache_hit_verified`。将缓存路径暂置为普通文件触发 `fallback / cache_unavailable`，验证位为 false，仍交付相同的 VM 输出和事件。恢复后重新物化，摘要一致。 |
| 删源 `.xiaoc` | 从对象库按摘要读取并完整校验。用 `encode_xiaoc` 从同源 TAC 和解码元数据复编码，与物化字节相同。删源后 `RunXiaoc` 返回 `hit / artifact_verified`。 |
| 真实 `.xar` | `build_archive` 初次物化应用入口，重复构建命中。可移植档切到 O3 后另建对象，重复 O3 命中。索引各登记一条请求键。 |
| 规范闭包 | 混合 ZIP 只有索引与应用入口对象。索引记录 `stdlib.args`、`stdlib.cli`、`stdlib.env`、`stdlib.fs`、`stdlib.log`、`stdlib.time` 各一次，由宿主加载官方函数体。 |
| 运行输入与授权 | 更换 argv/env 后分别比对黄金、完整事件与对象摘要，`.xiaoc` 和 `.xar` 字节均一致。归档要求 `0xA7`。给 `0x7F` 时预检报缺少 `environment` 的 `X06-RUNTIME-026`，退出 2、零事件。 |

混合 O0 归档在 Windows 和 Linux 的 SHA-256 同为
`e73d4c7e0cac375c1fa85b8065555e27f137611540f07b0e2705a55d2822c647`。
两平台当前宿主目标的裸 `.xiaoc` 摘要分别为
`98c904173531a6666ae069b687d9a31cf3265cf1aa1ee2946e72d31d44b18af4` 和
`fb890e572cbb5a584f4905a2c4858efe16fab88bc6051d1ce97b34d030ab6b69`。
原件包包含每个样本的 `index.pb`、归档缓存观察、运行请求输入、产物及协议响应。
[归档与缓存原件](logs/c/replays.zip) · [对象及索引摘要](logs/c/evidence.json)

## 原生与静态链接

| 平台 | 工具与实际优化档 | 产品验证与运行 |
| --- | --- | --- |
| Windows `x86_64-pc-windows-msvc` | Clang / LLVM 22.1.2，MSVC LINK 14.51.36256.0。实际 Clang `-cc1` 和链接命令均逐件核对。 | 14 份 O0 和 14 份 O3 均为 COFF `Complete`，声明组件等于观察组件，未分类符号为零。每份比对 PE、同次链接 map 和 Runtime 摘要。 |
| Linux `x86_64-unknown-linux-gnu` | Ubuntu 26.04 WSL，Clang / LLVM 21.1.8。实际 `-O0`、`-O3` 和系统链接器参数均保存。 | 14 份 O0 和 14 份 O3 均为 ELF `Complete`。使用 Linux 本地文件系统核对 `fs` 原子提交。 |
| macOS `aarch64-apple-darwin` | 原生入口及两份 Runtime 构建命令见下文。 | 维护回归 `46419904872` 成功；本地宿主缺证，以 CI 回执为准。 |

两平台各有 28 次成功运行，stderr 为空。混合程序的固定时钟产物逐字匹配 VM，普通发布产物按 UTC 毫秒格式核对真实时间戳并逐字核对其余输出。
两档固定时钟产物均复现未捕获的 `X06-RUNTIME-012`、退出 3、保留报错前的黄金输出。
混合生成文本逐项核对 49–63 的 15 个 C ABI 调用、参数及输出槽数、`i64 167` 能力掩码和状态分派前逆序释放的输入槽。
CLI 使用语言数组构造，并与 args 一起经运行入口捕获 argv。每档 Runtime 及工具链指纹记录在产物回执中。
[Windows 构建及 map](logs/c/windows-native.zip) · [Linux 构建及链接命令](logs/c/linux-native.zip) ·
[Linux 工具](logs/c/linux-tools.stdout.log) · [逐件验证](logs/c/native-products.json)

## 生成差分与建议

建议中枢维持生成器 **28**、归档索引 **1.1**、Runtime ABI **1.20**、标准库接口 **1**。
以同一混合源码、Clang、MSVC 工具链和本期普通 release Runtime 比较 B3-5C 的真实 28 核心与本期 release 核心。
O0/O3 的 LLVM 文本、元数据节与工具链指纹分别一致。PE 原件在 COFF 文件头和调试目录的链接时间戳字段存在差异，
将这些字段归零后两档分别逐字相同。两核心在同一缓存根的构建依次为 `written → hit → hit`，归档和索引原件逐字相同。
索引字段 17 仍写入生成器 28，ABI 最低与最高字段均为 65556，能力字段为 167。源码差异检查覆盖生成器、Runtime、索引、标准库与两份锁文件。
[实际差分](logs/c/version-diff-head.json) · [只读路径核对](logs/c/protected-diff.json) ·
[原始兼容矩阵与协议帧](logs/c/compatibility-head.zip) · [B3-5C 回执](../entry-20261128-b3-5/REPORT-C.md)

| 工具 × 原件 | 实际结果 |
| --- | --- |
| 本期 28 × B3-5 合法 27/1.0 与 28/1.1 | 旧归档回放均退出 0 并输出 Epoch 黄金。两套 O0/O3 原生均经 `Verify` 接纳。 |
| B3-5 28 × 本期混合归档、`.xiaoc` 和 O0/O3 | 原生验证及 CLI 退出 0。两种便携产物删源回放均退出 0、293 条事件。普通 release VM 核对实际墙钟和其余黄金字节。 |
| B3-5 真实 27 × 本期混合归档 | 协议和 CLI 均退出 2，`X17-XAR-007`，零用户事件。 |
| 本期 28 × 从 `e79fab3c` 重建的 ABI 1.19/22 原件 | 原工具接纳本身原件。当前原生和归档均以 `X17-XAR-007` 拒绝，`.xiaoc` 为 `X11-XIAOC-001`，三者退出 2、零事件。以同一源码重建 ABI 1.20 归档后退出 0，输出 `21`。 |
| 本期 28 × 生成器 29 或缺字段 17 的 1.1 测试归档 | 分别为 `X17-XAR-007` 和 `X17-XAR-011`，归档预检退出 2、零事件。 |
| 本期 28 × 目标平台或标准库接口失配 | 分别为 `X17-XAR-008` 和 `X17-XAR-007`，归档预检退出 2、零事件。 |

[逐项请求与退出码](logs/c/compatibility-head.json) · [对照脚本](logs/c/compare_versions.py) ·
[旧 ABI 核心构建](logs/c/abi119-core-build.json) · [索引版本单测](logs/c/index-schema.json)

## 命令与门禁

Cargo 命令在 `core/rust` 执行，仓库门禁在根目录执行。发行档与固定钟档分别运行下列命令，目标和隔离目录
取对应平台的值。将 `XIAO_RUNTIME_LIBRARY`、`XIAO_FIXED_RUNTIME_LIBRARY` 指向两份静态库，
并显式设置 `XIAO_TARGET_TRIPLE`、`XIAO_CLANG`、`XIAO_LLVM_AS`、`XIAO_LLC`。
`XIAO_B3_6C_EVIDENCE` 指定该平台保留原件的目录，可用 `CC_PRINT_OPTIONS=1` 和
`CC_PRINT_OPTIONS_FILE` 保存实际编译及链接命令。

```text
cargo +1.96.0 build --locked --release --target <triple> -p xiao-runtime --target-dir <release>
cargo +1.96.0 build --locked --release --target <triple> -p xiao-runtime --features test-failpoints --target-dir <fixed>
cargo +1.96.0 build --locked --release -p xiao-driver --bin xiao-core
cargo +1.96.0 test --locked -p xiao-driver --test 20o_b3_carrier -- carrier_replays_xiaoc_and_xar --exact --nocapture
cargo +1.96.0 test --locked -p xiao-driver --test 20o_b3_carrier -- carrier_native_matches_vm --exact --nocapture --ignored
```

| 执行 | 退出码及证据 |
| --- | --- |
| A 精确入口 `carrier_imports_exports_and_isolation` | 0，1 通过、0 失败、0 忽略。[命令](logs/c/carrier-a-final.json) · [stdout](logs/c/carrier-a-final.stdout.log) |
| B 精确入口 `carrier_types_ir_tac` | 0，1 通过、0 失败、0 忽略。[命令](logs/c/carrier-b-final.json) · [stdout](logs/c/carrier-b-final.stdout.log) |
| C 精确回放与原生 | Windows 和 Linux 四次均为 0，各 1 通过、0 失败、0 忽略。[Windows 回放](logs/c/carrier-c-final.json) · [Windows 原生](logs/c/windows-native-final.json) · [Linux 回放](logs/c/linux-carrier-final.json) · [Linux 原生](logs/c/linux-native-final.json) |
| `cargo +1.96.0 test --locked --workspace` | 0，共 201 组，1,858 通过、0 失败、70 忽略、26 筛选。[命令与退出码](logs/c/workspace-head.json) · [stdout](logs/c/workspace-head.stdout.log) |
| `cargo +1.96.0 clippy --locked --workspace --all-targets -- -D warnings`、`cargo +1.96.0 fmt --check` | 均为 0。[Clippy](logs/c/clippy-head.json) · [格式](logs/c/fmt-head.json) |
| `bun run check:docs`、`bun run check:layout`、`bun run check:coverage` | 均为 0，覆盖率 12,614/13,997（90.12%），公共 API 6,277/6,277。[文档命令](logs/c/docs-verified.json) · [目录命令](logs/c/layout-sealed.json) · [覆盖率](logs/c/coverage-head.stdout.log) |
| `cmd /c git diff --check` 和临时索引的 `git diff --cached --check` | [工作区](logs/c/diff-check.stdout.log) · [含新增文件](logs/c/diff-check-candidate.stdout.log) |

[Windows 普通 Runtime](logs/c/runtime-release.json) · [Windows 固定钟 Runtime](logs/c/runtime-fixed.json) ·
[Windows 普通 release 核心](logs/c/windows-core-release-head.json) · [Linux Runtime](logs/c/linux-runtime-build-retry.json) ·
[Linux 普通 release 核心](logs/c/linux-core-release-build.json) · [证据封存](logs/c/seal-attempt1.json)

在 `c5447413` 上再次执行 A、B、C 和两平台原生精确入口，各自通过 1 项。
[A](logs/c/carrier-a-head.json) · [B](logs/c/carrier-b-head.json) · [C Windows](logs/c/carrier-c-head.json) ·
[C Linux](logs/c/linux-carrier-head.json) · [原生 Windows](logs/c/windows-native-head.json) · [原生 Linux](logs/c/linux-native-head.json)

## 失败与重试

- Windows 回放首七次退出 101。首轮编译与新增原生文件写入重叠，第二轮修正 `RunArguments` 导入。
  第三轮对齐协议输入的实际目标，第四轮确认生成器上限已在归档写端生效，并改用单独的真实读端夹具。
  第五轮移除同一模块的重复选择导入，保留六模块的两种拼写。第六、七轮发现 `time` 长路径源码 VM
  会内联助手函数，修正教程的可观察事件断言。混合程序继续逐条对比完整事件。第八轮和最终复跑通过。
  [首轮](logs/c/carrier-c-attempt1.stderr.log) · [次轮](logs/c/carrier-c-attempt2.stderr.log) ·
  [目标对齐](logs/c/carrier-c-attempt3.stderr.log) · [写端版本检查](logs/c/carrier-c-attempt4.stderr.log) ·
  [重复绑定](logs/c/carrier-c-attempt5.stderr.log) · [教程 TAC](logs/c/carrier-c-attempt6.stderr.log) ·
  [教程事件](logs/c/carrier-c-attempt7.stderr.log) · [第八轮](logs/c/carrier-c-attempt8.json)
- WSL 首次 Runtime 构建被命令参数引用拦下，改用独立脚本后通过。Linux 回放首轮的挂载盘原子提交返回
  `FS_UNSUPPORTED`，将运行根移到 Linux 本地文件系统。下一轮复现相同的教程事件差异，修正测试断言后通过。
  [Runtime 首轮](logs/c/linux-runtime-build.stderr.log) · [回放首轮](logs/c/linux-carrier-attempt1.stderr.log) ·
  [Linux 本地文件系统次轮](logs/c/linux-carrier-attempt2.stderr.log) · [Linux 复跑](logs/c/linux-carrier-attempt3.json)
- 兼容取证首轮对全节原始字节断言过严，定位差异为 PE 的两个链接时间戳后检查其余完整字节。
  第二轮的负例 ZIP 带 Python 写入的权限字段，校验先报 `X17-XAR-009`。移除权限字段后命中预期预检错误，
  第三轮全矩阵通过。Windows release 核心从最终 HEAD 重建后再次通过，并追加平台和接口失配。
  [首轮](logs/c/compat-attempt1.stderr.log) · [次轮](logs/c/compat-attempt2.stderr.log) ·
  [三轮](logs/c/compat-attempt3.json) · [首轮通过的原件](logs/c/compatibility.zip) · [最终矩阵](logs/c/compat-head.json)
- 目录门禁首轮报告测试目录 README 缺少职责说明，补齐后复跑。MSVC 版本探针 `link /?` 输出版本并退出 1100，
  产物构建使用 Clang 驱动的实际链接返回值及产品验证结果。
  [目录首轮](logs/c/layout-first.stdout.log) · [LINK 原始输出](logs/c/msvc-link.stdout.log) ·
  [探针退出码](logs/c/msvc-link.json)
- 文档门禁首轮报告回执缺少主题入链，在 B3-6 计划补入 C 回执链接后退出 0。
  [首轮](logs/c/docs-final.stdout.log) · [复跑](logs/c/docs-verified.json)
- 临时索引首轮在目录门禁仍写日志时读到 Windows 文件锁，`git add` 退出 128。
  等所有取证命令关闭日志文件后重试。
  [首轮终端记录](logs/c/diff-stage-attempt1.json)
