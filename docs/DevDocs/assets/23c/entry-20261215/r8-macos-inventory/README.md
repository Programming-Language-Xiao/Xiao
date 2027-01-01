# 23C-R8-MACOS-INVENTORY 准备合同与首跑收据

本批合同覆盖 `macos-15` arm64 上的 R8 库存超限用例，对照用例来自 23C 专题分支的 WSL 和 Windows R8 库存探针。

## 首跑记录（run 50727279833）

- 提交 `d817fddd`（基于源提交 `aa34571e`）临时 push 触发 `OLLVM 23 macOS arm64 R8 inventory probe` run `50727279833` attempt 1，`macos-15` arm64，`snapshot/prepare/build/probe/cleanup/verify` 均 `success`，`verification.json.complete=true`。
- 产物 `ollvm-macos-r8-50727279833-1` 已导入 23C 专题分支的 `macos-v1/`，共 49 文件、403,218 B，单件小于 1 MiB。核验器绑定 run 50727279833、attempt 1 和原始索引摘要。目录的 `.gitattributes` 为 `macos-v1/**` 关闭行尾转换，`core.autocrlf=true` 的检出也保留原始字节。
- 实际 CLI 结果：`baseline-miss`/`baseline-hit` exit 0（缓存 miss→hit）；`inventory-entries`（20,001 空文件）exit 2 `X11-CLI-OBF-007/identity-resource-budget`；`inventory-depth`（17 层）exit 2 `X11-CLI-OBF-007/identity-directory-depth`；`inventory-bytes`（2,147,483,649 B 稀疏文件）exit 2 `X11-CLI-OBF-007/identity-resource-budget`；身份 SHA-256 `07e61dc8…a733`，EXE SHA-256 `17ba44d6…342c`。
- 核验复跑可在含首跑收据的 23C 专题分支检出中，从仓库根运行 `python -B docs/DevDocs/assets/23c/entry-20261215/r8-macos-inventory/verify-macos-r8.py --repo . --receipt docs/DevDocs/assets/23c/entry-20261215/r8-macos-inventory/macos-v1`。
- 临时 `push` 触发已移除，工作流保留 `workflow_dispatch`。

升级含首跑收据且使用 `core.autocrlf=true` 的历史检出后，先用下方 `git ls-files --eol` 命令检查收据。如果仍有 `w/crlf`，从仓库根执行前两条比较。两条均退出 0 后，移除该目录的索引记录并从当前 `HEAD` 恢复，以应用新行尾规则。最后确认 49 份收据的工作树行尾均为 `w/lf` 或 `w/none`，再复跑核验。

```text
git diff --cached --exit-code HEAD -- docs/DevDocs/assets/23c/entry-20261215/r8-macos-inventory/macos-v1
git diff --exit-code --ignore-cr-at-eol HEAD -- docs/DevDocs/assets/23c/entry-20261215/r8-macos-inventory/macos-v1
git rm --cached -r -- docs/DevDocs/assets/23c/entry-20261215/r8-macos-inventory/macos-v1
git restore --source=HEAD --staged --worktree -- docs/DevDocs/assets/23c/entry-20261215/r8-macos-inventory/macos-v1
git ls-files --eol -- docs/DevDocs/assets/23c/entry-20261215/r8-macos-inventory/macos-v1
```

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

首跑归档通过固定请求 ID 核对五条 CLI 响应，发布保护依据内容摘要。新版采集在发起请求前以 `--preload` 设置用例 ID，在构建日志中记录 core 的 SHA-256、尺寸、嵌入清单和完整 `rustc -vV`。schema 3 快照记录 EXE 与缓存节点的类型、inode、纳秒 mtime 和 ctime，以及文件尺寸，拒绝符号链接。hit 要求同字节 EXE 的 inode 更换，允许保留 mtime，且缓存快照须保持一致。拒绝前后 EXE 和缓存的完整快照必须相同。

首跑未采集 core 尺寸、inode 或这些时间戳。父版 54c7629f 的 schema 2 收据只有 mtime，沿用命中时 mtime 前进的历史规则。含 inode 和 ctime 的 schema 2 收据按 inode 核验命中。首跑 SDK 库存固定为 1,030 项，schema 2 和 3 按名称、排序、摘要和链接身份校验库存。

## 自检与交接

- 自检需要 Python 3.12+、Git、PATH 中的 Bash（Windows 可用 Git Bash）以及 Python 环境中的 PyYAML。可在所用 Python 环境运行 `python -m pip install PyYAML`。从仓库根运行 `python -B docs/DevDocs/assets/23c/entry-20261215/r8-macos-inventory/check-contracts.py`。WSL 使用 python3 执行上述 Python 命令。合同和核验入口均拒绝 Python `-O`/`-OO`。仓库门禁需要 Bun，工作流检查使用 `actionlint`。 [本地合同](check-contracts.py)
- 自检从 23C 固定导入提交读取首跑 `macos-v1/`，在临时目录验证原始摘要和反例。仅克隆 `main` 时，先执行 `git fetch --no-tags origin codex/23a-ollvm-probe`。浅克隆使用同一命令并加上 `--unshallow`。两套自检还会逐字节比较工作树中的固定配方、清单和样例与各自的 Git 快照。
- 工作流仅保留 `workflow_dispatch`。由默认分支 `main` 识别后，经授权可手动重采。运行总时限为 120 分钟，发布状态为 `release_authorized=false`。 [工作流](../../../../../../.github/workflows/ollvm-macos-r8.yml) · [GitHub 手动触发条件](https://docs.github.com/en/actions/reference/workflows-and-actions/events-that-trigger-workflows#workflow_dispatch)
- 成功时 `ci.json` 的六个步骤均为 `success`，`verification.json` 的 `complete` 为 `true`。登记新收据时，先从 GitHub 核对 run、提交、attempt、采集分支及 artifact ZIP 的可信摘要。新版接受合法的 `refs/heads/<branch>`。从已验 ZIP 的 `index.json` 取得 SHA-256，再运行下列命令。失败运行按实际状态和日志登记。

  ```text
  python -B docs/DevDocs/assets/23c/entry-20261215/r8-macos-inventory/verify-macos-r8.py --repo . --receipt <下载目录> --trusted-index-sha256 <已验证的索引摘要>
  ```

- 成功收据的 raw 核验、打包和归档核验均拒绝 CRLF 和单独的 CR。失败运行的诊断件保留日志字节和步骤状态，长日志按原有大小限制摘录。成功核验入口会根据步骤状态拒绝将失败件登记为完整收据。raw 核验和打包分块扫描完整日志，检查必需行、错误诊断并计算原始摘要。普通进度行可跨多个读取块。超过 128 KiB 的准备日志保留首尾摘录和必需行的原始字节偏移，即使这些行落在中段。归档核验依据受信索引核对 CI 与核验台账、摘录摘要和必需行。仅保留旧摘录、缺少完整扫描台账的归档，需要使用保留的原始日志重新核验和打包。清理步骤删除本次快照、候选 core、Runtime、夹具和 CLI 缓存，由中枢追加导入已核验的收据。
