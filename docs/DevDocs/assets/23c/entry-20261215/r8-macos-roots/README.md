# 23C-R8-MACOS-ROOTS 准备合同与首跑收据

已有实际 CLI 对照见 [WSL 搜索根探针](../r8-admit/README.md)、[Windows 搜索根探针](../r8-win-roots/README.md) 和 [macOS 库存探针](../r8-macos-inventory/README.md)。

## 首跑记录（run 50807949487）

- 提交 `7f7bd905`（源快照 `6abf4c8c`）临时 push 触发 `OLLVM 23 macOS arm64 R8 search roots probe` run `50807949487` attempt 1，`macos-15` arm64，job `macos-r8-roots-arm64` success，六步 outcomes 均 success，`verification.json.complete=true`。
- artifact `ollvm-macos-r8-roots-50807949487-1`（id `17441765562`，digest `sha256:045b5b6864abbb355dde4c5626fe7fe81835c79b626a1a1159533dfed8840ab8`，127,045 B）已导入 [macos-v1](macos-v1/index.json)（43 文件，439,852 B，单件最大 138,198 B < 1 MiB）；`index.json` SHA-256 `58e210b271c0890d04155a075d9ab10b4537e29cbf192584046bd1070a4879f6`。
- 结果待独立复审确认：`roots-64` miss、`roots-64-hit` hit、`roots-65` exit2 `X11-CLI-OBF-007/identity-resource-budget`；该次收据按受信索引/CI 上下文核验通过。
- 临时 `push` 触发已移除，工作流保留 `workflow_dispatch`。

## 构建与用例

[工作流](../../../../../../.github/workflows/ollvm-macos-r8-roots.yml) 使用 `macos-15` arm64 和 120 分钟上限。工作流从 `6abf4c8cfbeaa0b49aa42529fa9f8d93bd688f26` 导出 canonical-LF Git 快照。沿用固定的 [macOS 工具链配方](../../../23b/entry-20261213/prepare-macos-product.py) 验证 Homebrew 依赖闭包、准备 LLVM/LLD 23.1.7 并构建 observer plugin。Rust 固定为 1.96.0，Bun 固定为 1.4.5。

工具链配方生成一个固定 SDK 根 `<SDK>/usr/lib`。本批沿用库存基线的空夹具根 `work/fixture`，再分别前置 62、63 个真实空目录。候选之间只调整 `link_directories`，SDK 根始终居末。两次 Cargo 构建复用同一快照和 target 目录，分别保存 arm64 Mach-O core 并核对各自嵌入的清单，随后恢复配方生成的清单并构建一次原生 arm64 Runtime。独立工位中的 Bun CLI 用例均执行以下构建命令。

```text
build sub-iterator.xiao -o sub-iterator -O0 -sub --obf-seed 1 --json
```

| 用例 | CLI 使用的根 | 预期 |
| --- | --- | --- |
| `roots-64` | 62 个新增空根、库存基线空根、SDK 根 | 退出 0，cache miss，发布 arm64 EXE，运行输出 `1\n` |
| `roots-64-hit` | 同一 64 根 core、输入及输出路径 | 退出 0，cache hit，发布相同字节和身份。EXE inode 更换，mtime 可相同，缓存内容和元数据保持一致 |
| `roots-65` | 63 个新增空根、库存基线空根、SDK 根 | 退出 2，`X11-CLI-OBF-007` / `identity-resource-budget`。前后 EXE、身份与缓存完整快照一致，旧 EXE 仍输出 `1\n` |

探针在调用前后验证空目录并扫描 CLI 工位和其中的临时目录，检查 `.ll`、`.bc` 和 `.xiao-obf-*` 残留。65 根用例临时将新增目录的父目录设为 `000`，用同一 runner 用户在 CLI 前后对首个根执行 `stat` 和目录枚举，均应得到 `EACCES`。采集结束恢复权限并复核空目录。[长度守卫源码](../../../../../../core/rust/crates/xiao-codegen-llvm/src/obfuscation/inputs.rs#L33) 在路径校验、规范化和库存枚举前返回。收据 `setup/root-guard.json` 记录固定源码摘要与行号，逐例日志绑定请求 ID、所用 core、用时、RSS 与访问对照。这个访问对照是对源码顺序的实跑验证。RSS 来自按 PID/PPID 构建的进程树，50 ms 为两次扫描间的休眠时间，采样峰值是下界。

## 自检与交接

收据使用 schema 3，逐节点校验 inode、纳秒 mtime、纳秒 ctime 和文件尺寸。核验器校验严格 JSON、固定物料、Rust 工具链、两个 core 构建日志、SDK 库存及 CLI 响应。成功件使用 LF。raw 核验与打包分块扫描完整日志，校验 Cargo 编译和完成记录并记录原始摘要。长日志保留首尾摘录及必需记录的原始字节偏移。归档回验将这些台账与已验证的下载索引和 CI 上下文绑定。白名单内每个上传文件小于 1 MiB。失败件保留实际步骤状态与诊断日志，可保留原始 CR/CRLF，不能作为成功收据导入。

中枢提交并推送准备文件后，限 `codex/23a-ollvm-probe` 和列出的工作流及采集脚本路径触发采集。成功后校验下载包及收据，追加导入到本目录的 `macos-v1/`，随后移除临时 `push` 并保留 `workflow_dispatch`。具体命令见 [本地检查和中枢交接](commands.md)。
