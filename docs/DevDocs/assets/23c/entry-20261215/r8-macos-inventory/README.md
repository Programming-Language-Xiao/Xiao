# 23C-R8-MACOS-INVENTORY 准备合同与首跑收据

目标是采集 `macos-15` arm64 上 R8 库存超限的实际 Bun CLI 证据。对照用例来自 [WSL R8 库存](../r8-inventory/README.md) 和 [Windows R8 库存](../r8-win-inventory/README.md)。

## 首跑记录（run 50727279833）

- 提交 `d817fddd`（基于源提交 `aa34571e`）临时 push 触发 `OLLVM 23 macOS arm64 R8 inventory probe` run `50727279833` attempt 1，`macos-15` arm64，`snapshot/prepare/build/probe/cleanup/verify` 均 `success`，`verification.json.complete=true`。
- 产物 `ollvm-macos-r8-50727279833-1` 已导入 [macos-v1](macos-v1/index.json)（49 文件，403,218 B，全部 <1 MiB；`index.json` 绑定摘要；台账 `ci.json` 记录 push/run/attempt）。
- 实际 CLI 结果：`baseline-miss`/`baseline-hit` exit 0（缓存 miss→hit）；`inventory-entries`（20,001 空文件）exit 2 `X11-CLI-OBF-007/identity-resource-budget`；`inventory-depth`（17 层）exit 2 `X11-CLI-OBF-007/identity-directory-depth`；`inventory-bytes`（2,147,483,649 B 稀疏文件）exit 2 `X11-CLI-OBF-007/identity-resource-budget`；身份 SHA-256 `07e61dc8…a733`，EXE SHA-256 `17ba44d6…342c`。
- 核验复跑：`python docs/DevDocs/assets/23c/entry-20261215/r8-macos-inventory/verify-macos-r8.py --repo . --receipt docs/DevDocs/assets/23c/entry-20261215/r8-macos-inventory/macos-v1`（已通过）。
- 临时 `push` 触发已移除，工作流保留 `workflow_dispatch`。

## 构建与用例

工作流从 `aa34571e367ba20d34ca2524cdcd64e3fc25f1f3` 导出 canonical-LF Git 快照。快照包括 Rust、CLI、标准库、`sub-iterator.xiao` 和固定工具链配方。使用 Rust `1.96.0` 和 Bun `1.4.5`。在快照内复用 [macOS 工具链准备脚本](../../../23b/entry-20261213/prepare-macos-product.py)，由该脚本核对 LLVM/LLD `23.1.7`、Homebrew 运行时依赖闭包并构建 observer plugin。以配方产出的固定清单为基准，候选 `macos.json` 仅在 `link_directories` 首位追加实验夹具根。采集时检查 arm64 Mach-O core 确实嵌入该候选清单，通过 `XIAO_CORE_PATH` 运行快照内的 `cli/ts/src/main.ts`。

```text
bun cli/ts/src/main.ts build sub-iterator.xiao -o sub-iterator -O0 -sub --obf-seed 1 --json
```

| 用例 | 夹具 | 预期 |
| --- | --- | --- |
| `baseline-miss` | 空根 | 退出 `0`，缓存 miss，发布 arm64 EXE，运行输出 `1\n` |
| `baseline-hit` | 空根 | 退出 `0`，缓存 hit，EXE、嵌入身份和成功缓存逐文件摘要与 miss 一致 |
| `inventory-entries` | 20,001 个扁平空文件 | 退出 `2`，`X11-CLI-OBF-007` / `identity-resource-budget` |
| `inventory-depth` | 17 层嵌套目录，根为第 0 层 | 退出 `2`，`X11-CLI-OBF-007` / `identity-directory-depth` |
| `inventory-bytes` | `truncate` 产生 2,147,483,649 B 的稀疏文件，记录 `st_size` 和 `st_blocks × 512` | 退出 `2`，`X11-CLI-OBF-007` / `identity-resource-budget`。固定源码在打开文件前检查元数据长度 |

拒绝用例复用基线输出路径。每次记录运行前后的 EXE、嵌入身份 SHA-256、缓存目录和逐文件摘要，并执行旧 EXE。收据同时检查 `.ll`、`.bc` 与 `.xiao-obf-*` 残留，记录夹具创建和 CLI 墙钟时间、夹具清理，以及 `/bin/ps` 按 PID/PPID 采集的进程树 RSS 样本。50 ms 是两次扫描间的休眠时间。采样峰值是下界，短命进程和瞬时峰值可能落在采样间隙。覆盖范围为基线和三项超限。64 搜索根、65,536 次查找和条目/深度边界的允许侧沿用各自已有证据。

## 自检与交接

- [本地合同](check-contracts.py) 校验 workflow、Shell 语法、固定源码预算和临时合成收据。合成收据在临时目录内销毁。另运行 Python `py_compile`、`actionlint`、`bun run check:docs`、`bun run check:usedocs`、`bun run check:layout` 和 `git diff --check`。
- 中枢提交并推送 `codex/23a-ollvm-probe` 后触发 [ollvm-macos-r8.yml](../../../../../../.github/workflows/ollvm-macos-r8.yml) 的临时 `push`。运行超时为 120 分钟。成功时 `ci.json` 的各步骤均为 `success`，`verification.json` 的 `complete` 为 `true`。如工具准备、core 构建或探针失败，查看 `ci.json` 的步骤状态和对应日志，按实际结果记录。
- 下载 `ollvm-macos-r8-<run_id>-<run_attempt>` 后，从仓库根对下载目录重跑以下命令。`index.json` 绑定所有归档文件。归档使用文件白名单，逐文件小于 1 MiB，构建日志过长时保留标注的首尾摘录，并检查私钥标记。

  ```text
  python docs/DevDocs/assets/23c/entry-20261215/r8-macos-inventory/verify-macos-r8.py --repo . --receipt <下载目录>
  ```

- 核验通过后由中枢登记 run ID、attempt 和提交，追加导入对应收据，移除临时 `push` 配置并保留 `workflow_dispatch`。runner 清理步骤删除包含快照、候选 core、Runtime、夹具和 CLI 缓存的工作目录。待导入材料以实际上传收据为准。
