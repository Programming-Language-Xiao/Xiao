# 23C-R8 输入身份边界复验

基线为 `codex/23a-ollvm-probe` 的 `4475b14ded6b0bdaff0fb40e82d96b209466e3aa`，测试使用本批重建的 Windows 和 WSL core。
128×、64 MiB、300 s、1 GiB 继续使用 `23c-128x-64MiB-300s-1GiB-v1`。
复审仍以 R8 `partially_closed` 为依据。[既有独立复审](../../../23b/entry-20261213/review/review.json)

| 边界 | 每次链接身份计算的上限 | 超限诊断 |
| --- | --- | --- |
| SDK/CRT 搜索库存 | 64 个根，20,000 个条目含文件、目录和别名，深度 16，累计读取 2 GiB | `OBF-007/identity-resource-budget`，深度为 `OBF-007/identity-directory-depth` |
| 直接输入与递归引用 | 4,096 个展开节点含重复引用，512 MiB，65,536 次路径查找 | `OBF-007/identity-resource-budget` |
| 脚本深度或循环 | 32 层含首节点，规范路径活动集合判环 | 既有 `OBF-003/link-script-depth` 或 `OBF-003/link-script-cycle` |
| GNU 脚本、TBD | 单文件 1 MiB，GNU 单脚本 16,384 个令牌和 4,096 个引用 | `OBF-007/link-text-size`、`OBF-007/link-script-token-budget` 或 `OBF-007/identity-resource-budget` |
| 规范路径逃逸 | 链接搜索和脚本引用只使用清单搜索根，独立显式原生输入可位于各自目录 | `OBF-003/link-input-outside-manifest-roots`，显式 TBD 保留 `OBF-003/tapi-outside-manifest-roots` |

目录文件数包含在 20,000 条上限内。读取前用文件长度筛查，实际读取按块计费，SHA-256 和原生格式检查共用读取到的字节。
根内别名按原相对名和内容入身份，目录符号链接不展开。固定 GCC 15 的 `liblto_plugin.so` 与 `/usr/libexec/gcc/x86_64-linux-gnu/15/liblto_plugin.so`
这一对路径只保留既有库存 SHA。链接搜索和脚本准入不使用这个配对。正常输入的排序、字段和摘要口径沿用旧实现。

Rust 测试在临时目录生成小文件、17 层目录、循环和 12 层二叉引用图。二叉图只有 13 个文件，展开会超过 4,096 个节点。
小预算覆盖单次和累计字节、条目、路径查找及已过期的 deadline，实物层数和脚本上限另有断言。Unix 专项也覆盖根内文件别名、
同前缀兄弟目录逃逸、目录别名和 FIFO。Windows 的实际 CLI 探针另行测到文件别名逃逸。

[实际 CLI 探针](probe-cli.py) 使用既有 `sub-iterator.xiao`、`-O0 -sub --obf-seed 1`、固定 LLVM 23.1.7 物料和现有 B8 夹具 Runtime 归档。
旧 core 使用 v6 保留副本，新 core 由 `cargo build -p xiao-driver --bin xiao-core` 以 `CARGO_PROFILE_DEV_OPT_LEVEL=1` 构建。
三次成功构建分别为旧 core、新 core 和新 core 重复。比较完整 `runtime_link_inputs`，其中包含库存排序、库摘要和脚本引用，
缓存验证使用同一新 core 的 miss → hit，完整身份另含各自的 `core_sha256`。三个产物均输出 `1\n`、stderr 为空、退出 0。

拒绝用例将 `XIAO_RUNTIME_LIBRARY` 指向大一字节的 1 MiB 文本或指向目录外合成归档的符号链接。
检查旧 EXE SHA、运行结果和已有成功缓存逐文件 SHA，无新增 IR/BC 或 staging 残留。临时目录、合成原料和 EXE 在探针结束时清理。
日志和身份均单文件小于 1 MiB。[Windows CLI 摘要](windows-cli/summary.json) · [WSL CLI 摘要](wsl-cli/summary.json)
Windows 的额外 core 副本和 Python 缓存留在 `D:/Temp/23c-r8-bounds`，删除命令被自动审批拦截。

| 平台 | Rust 混淆专项 | 新旧链接输入身份 | 新 core 缓存 | 拒绝与保旧 |
| --- | --- | --- | --- | --- |
| Windows | 42 通过，3 忽略 | 一致，四根分别 162、8、480、15 个文件 | miss → hit | 文本超限和别名逃逸均退出 2，保旧及清理断言通过 |
| WSL | 45 通过，4 忽略，固定 lld 用例另跑 1 项通过 | 一致，两根分别 2,328、226 个文件 | miss → hit | 同上 |

两平台限定 CLI 测试各 38 通过、1 个环境门控跳过。rustfmt、两平台相关 clippy、Python 语法，以及 `check:docs`、`check:usedocs`、
`check:layout` 的结果均登记在汇总中。实现涉及 `identity_budget.rs`、`inputs.rs`、`link_text.rs`、`tools.rs` 和混淆目录说明。

复现时在本地固定工具环境运行 `python probe-cli.py --core <new-core> --baseline-core <v6-core> --runtime <fixture-runtime> --manifest <host-manifest> --receipt <new-dir>`。
完整构建命令与检查退出码见 [summary.json](summary.json)，Rust 专项和工具日志存于本目录。两平台均串行执行，Rust 使用 `-j 2`。

后续 macOS arm64 实际 CLI 已在 [macos-r8-v1/README.md](macos-r8-v1/README.md) 复验（run `50019163439`/`d79697f1`：SDK usr/lib 指向同一 `.sdk` 根的 34 个文件符号链接获限域允许），最终逐搜索根别名代码又在 [macos-r8-v2/README.md](macos-r8-v2/README.md) 复验（run `50044828607`/`b29bac96`）；另一批 Windows/WSL 实际 CLI 配额拒绝见 [../r8-cli-quota/README.md](../r8-cli-quota/README.md)。单个原生链接文件仍保存在 `Vec` 中，工具身份等其他路径仍有整输入读取。
截止检查在目录项、路径查找、读取块、解析与归档成员之间协作执行。阻塞的文件系统调用可能跨过截止时间，规范路径检查与
实际打开、链接之间仍有 TOCTOU 窗口。这里没有实测编译器 RSS 硬上界，资源边界验收仍待独立复审。
