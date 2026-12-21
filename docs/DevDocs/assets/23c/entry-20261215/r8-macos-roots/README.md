# 23C-R8-MACOS-ROOTS 准备合同与首跑收据

已有实际 CLI 对照见 [WSL 搜索根探针](../r8-admit/README.md)、[Windows 搜索根探针](../r8-win-roots/README.md) 和 [macOS 库存探针](../r8-macos-inventory/README.md)。

## 首跑记录（已结束）

- [首跑 50807949487](https://github.com/Programming-Language-Xiao/Xiao/actions/runs/50807949487) 由 `codex/23a-ollvm-probe` 的临时 `push` 触发，提交 `7f7bd905`，源快照 `6abf4c8c`，attempt 1。[macos-r8-roots-arm64 作业](https://github.com/Programming-Language-Xiao/Xiao/actions/runs/50807949487/job/156798402736) 在 `macos-15` arm64 上完成，六步均成功，`verification.json.complete=true`。
- artifact `ollvm-macos-r8-roots-50807949487-1`（id `17441765562`，digest `sha256:045b5b6864abbb355dde4c5626fe7fe81835c79b626a1a1159533dfed8840ab8`，127,045 B）已导入 [macos-v1](macos-v1/index.json)（43 文件，439,852 B，单件最大 138,198 B < 1 MiB）；`index.json` SHA-256 `58e210b271c0890d04155a075d9ab10b4537e29cbf192584046bd1070a4879f6`。
- REVIEW-49 已采纳为 23C 受限证据。`roots-64` 未命中缓存，`roots-64-hit` 命中缓存，`roots-65` 以退出码 2 报告 `X11-CLI-OBF-007/identity-resource-budget`。R8 保持 `partially_closed`，macOS 精确库存准入、查找边界和整构建资源仍待验证。
- 首跑收据已在 `6127f8e1` 导入，临时 `push` 触发已移除，工作流只保留 `workflow_dispatch`。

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

## 核验范围

收据使用 schema 3，逐节点校验 inode、纳秒 mtime、纳秒 ctime 和文件尺寸。核验器校验严格 JSON、固定物料、Rust 工具链、两个 core 构建日志、SDK 库存及 CLI 响应。成功件使用 LF。raw 核验与打包分块扫描完整日志，校验 Cargo 编译和完成记录并记录原始摘要。长日志保留首尾摘录及必需记录的原始字节偏移。归档回验将这些台账与已验证的下载索引和 CI 上下文绑定。白名单内每个上传文件小于 1 MiB。失败件保留实际步骤状态与诊断日志，可保留原始 CR/CRLF，不能作为成功收据导入。

首跑的非空快照各有六个不同的 inode，原件没有设备号。首跑只记录了空残留列表，无法追溯每个目录是否都可读。后续采集逐节点核对同卷，目录读取失败会中止采集。

核验器将 SDK 库存与三个启动对象的探测结果、`libresolv.tbd` 配置双向核对，并检查 `-lSystem`、`-lc`、`-lm` 的同级库摘要冲突。库存不记录别名的规范路径，摘要相同不能独立证明两个名称指向同一文件。

两次 core 与一次 Runtime 的 Cargo 用时合计不得超过构建步骤的 40 分钟。首跑的 Runtime 日志没有内联物料记录，仅兼容该日志的原始摘要与对应的 35,613,080 B arm64 归档记录。后续构建将尺寸、架构和摘要写入现有 `setup/runtime-build.log`，与 `setup/runtime.json` 及采集摘要对账。

## 后续重采条件

C121 仍部分关闭。REVIEW-49 记录默认分支 `main` 未识别这个工作流，单独推送当前分支不会触发重采。手动重采需先由默认分支识别工作流。若经授权临时恢复 `push`，仅限 `codex/23a-ollvm-probe` 及合同列出的工作流和脚本路径，采集结束后撤除。

按[本地检查和中枢交接](commands.md)核对并记录每次重采的 run URL、attempt、提交、分支、事件、步骤结论、artifact ID、ZIP 和索引摘要。通过核验的收据另存新批次，保留 `macos-v1/` 原件。
