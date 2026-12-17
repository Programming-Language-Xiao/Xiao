# 23C-R8 最终代码 Windows 与 WSL 实际 CLI 复验

Windows 和 WSL 各完成 5 条实际 Bun CLI 记录，两平台均以 `87bbf683a1b3c31bed6d058ca668ba03e7d21a94`
的编译输入重建 core。分支在构建前已前进到 `b29bac96`，与指定提交的跟踪文件差异只有 macOS CI
触发配置。两平台复用了固定 LLVM 23.1.7、SDK 清单与 B8 fixture Runtime。
[源码对照](source-check.log) · [复现命令](commands.md)

| 平台 | 本批 core SHA-256 | SDK/CRT 各根文件数 | 旧 core 基线 / 新 core miss / 新 core hit |
| --- | --- | --- | --- |
| Windows | `2b1d2148f10d889334b152d3312716e82a17c401cfd33e3783e15d5aca173b46` | 162、8、480、15 | 49.016 s / 46.094 s / 27.938 s |
| WSL | `f3d96a3950a4ef4ce4c195ee42f3c1d582649972f9d0efab0056a03ea0b2ed38` | 2,328、226 | 37.034 s / 34.912 s / 31.314 s |

三次成功构建都使用 `sub-iterator.xiao -O0 -sub --obf-seed 1`。产物均输出 `1\n`、stderr 为空、
退出 0。新 core 的 miss 和 hit 完整嵌入身份与 EXE SHA-256 一致。旧 core 与新 core 在同一台机器上的
`runtime_link_inputs` 逐项相同。完整身份包含 core 自身 SHA，跨版本比较使用链接输入子树。
[Windows 收据](windows-cli-retry/summary.json) · [WSL 收据](wsl-cli/summary.json)

两平台都与较新的 `r8-cli-quota` 归档的完整链接输入身份一致。与更早的 `r8-bounds` 对照时，
Windows 完全一致。WSL 第一根有 22 项 SHA 发生变化，文件名、顺序、文件数、第二根及其余链接输入字段一致。
22 项新摘要均与实际文件匹配，包记录显示相关 binutils 和 Pango 物料于 2026-12-17 更新。
WSL 新产物的库存包含 `libasan.so`、`libatomic.so` 等 12 个跨已配置根的文件别名。逐项读取规范目标所得
SHA 均与产物身份一致。GCC 的 `liblto_plugin.so` 库存例外单独记录。
[逐项摘要与别名](summary.json) · [包归属及更新记录](wsl-package-inventory.log)

| 用例 | 实际诊断（两平台退出 2） | Windows / WSL 耗时 |
| --- | --- | --- |
| 1,048,577 B 文本 | `X11-CLI-OBF-007/link-text-size` | 21.375 s / 21.203 s |
| 根外符号链接 | `X11-CLI-OBF-003/link-input-outside-manifest-roots` | 21.281 s / 19.884 s |

拒绝后旧 EXE SHA 相同，继续运行输出 `1\n` 并退出 0。成功缓存逐文件 SHA 保持，无新增 IR/BC 或
staging 残留。Windows 首次尝试在旧 core 基线处收到通用 CLI 预检错误 `X11-CLI-OBF-003`，退出 70，
无 phase。单独运行工具发现和 rustc 链接库预检均通过，原始触发原因未确定。同一 core 和探针在新临时目录完整通过。
WSL 首次源码全树对照在 `/mnt/d` 阻塞，构建尚未启动。结束该检查后，使用 Windows 源码对照结果重跑成功。
[Windows 初次尝试](windows-cli/summary.json) · [WSL 初次检查](wsl-initial-source-check.log)

汇总记录 Windows 文档门禁与两平台 Python 语法、收据核验的退出码。目录包含构建日志、实际 CLI 与产物运行的
原始 stdout/stderr、身份 JSON、历史对照和清理记录。临时工作目录中的合成输入、EXE 和成功缓存已清理，重建
core 留在既有 Cargo target。[核验脚本](verify.py) · [清理记录](cleanup.json)

本批复验了正常构建和两类拒绝。累计 512 MiB、图节点及令牌限额的实跑结果来自较早提交。库存耗尽、
查找和独立引用配额、阻塞 I/O 与整构建 RSS 硬上界仍待验证，R8 维持部分关闭。[配额回执](../r8-cli-quota/README.md)

本批的实测平台为 Windows 和 WSL。执行期间分支新增了独立的 macOS arm64 SDK 与 HTTP/TLS 回执
（`2335a6c3`），构建和历史对照用到的源码与记录均保持一致。[macOS 真机回执](../r8-bounds/macos-r8-v2/README.md)
