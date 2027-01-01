# macOS arm64 运行回执

## 运行身份

| 字段 | 值 |
| --- | --- |
| Workflow | `.github/workflows/archive-macos.yml` |
| Run | `53137724913` |
| Attempt | `2` |
| HEAD | `4fbde493cb52d0ef8e8f23bbd24fa53ab53d6fd3` |
| Artifact | `archive-macos-53137724913-2` |
| 生成时间 | `2027-01-01T12:43:47.758554+00:00` |
| 平台 | Darwin 24.6.0，arm64，macOS 15 runner |
| Rust | `rustc/cargo 1.96.0` |
| LLVM | Homebrew LLVM 21.1.8，目标 `arm64-apple-darwin24.6.0` |
| Python | `3.15.3` |

Run 页面保留在 GitHub Actions 中。[run 53137724913](https://github.com/Programming-Language-Xiao/Xiao/actions/runs/53137724913)

## 下载与校验

先用 API 确认 run 的 artifact 名称，再下载固定 run 的 artifact。artifact 名称包含 attempt，因此这里使用 `archive-macos-53137724913-2`。

```text
gh api repos/Programming-Language-Xiao/Xiao/actions/runs/53137724913/artifacts
gh run download 53137724913 --repo Programming-Language-Xiao/Xiao --name archive-macos-53137724913-2 --dir <staging>
```

下载后把 `<staging>/archive-macos-53137724913-2/` 的内容复制到本目录，未重新生成或规范化原始 JSON、日志和夹具。逐文件摘要使用 SHA-256 计算，清单中的路径相对于本目录。

```text
Get-ChildItem -Recurse -File <evidence-dir> |
  Sort-Object FullName |
  ForEach-Object { Get-FileHash -Algorithm SHA256 $_.FullName }
```

清单 [SHA256SUMS.txt](SHA256SUMS.txt) 覆盖 artifact 的全部 20 个原始文件。`README.md`、`RUN.md` 和清单文件属于归档说明，不纳入该 payload 清单以避免自引用。

## 交叉核对

`summary.json` 列出 10 项检查，其中版本身份为 `recorded`，其余 9 项为 `passed`。`checklist.json` 的 10 个 ID 与 summary 的检查 ID 一一对应。日志复核结果如下。

| 检查 | 日志事实 |
| --- | --- |
| Runtime 归档筛选 | `45 passed; 0 failed; 0 ignored`，与 summary 的 `runtime-archive-unit-and-rss` 一致 |
| Runtime RSS 与进程预算 | `process_private_budget=256MiB`，`calls_held=268435456`，`partial_rejected=true` |
| Runtime 64 MiB RSS | `baseline_current=447152128`，`baseline_peak=447168512`，`after_write_peak=448856064`，`after_extract_peak=448856064`，`after_current=448299008`，`write_delta=1687552`，`total_delta=1687552` |
| Runtime 并发 RSS | `concurrent=4`，`member=4MiB`，`baseline_peak=448856064`，`peak=448856064`，`current=448249856`，`delta=0` |
| 独立 64 MiB RSS | `baseline_peak=3358720`，`after_write_peak=7340032`，`after_extract_peak=7553024`，`total_delta=4194304` |
| 独立并发 RSS | `baseline_peak=8355840`，`peak=9191424`，`current=8880128`，`delta=835584` |
| 独立进程预算 | `process_private_budget=256MiB`，`calls_held=268435456`，`partial_rejected=true` |
| `26_archive` | `5 passed; 0 failed; 1 ignored`。被 ignored 的 O0/O3 用例由独立日志记录为 `1 passed; 0 failed` |
| codegen 归档组件 | `1 passed; 0 failed` |
| Python 夹具重建 | 9 个文件的摘要同时出现在 summary 的 `fixture_rebuild.files` 和 `versions.fixture_sha256`，与 `fixture-rebuild/` 文件逐一匹配 |
| release Runtime | `cargo build ... -p xiao-runtime` 退出码 0 |

因此 macOS 实跑计数为 Runtime 45、`26_archive` 5、独立原生 O0/O3 1、codegen 1，夹具 9/9，独立 RSS 三项均通过。

## 复现边界

该 run 只代表 macOS arm64 runner 和当前 head。跨代历史密码、HTTP、数据库指纹矩阵，覆盖率引导 fuzz，宿主持续删除失败后的残留，文件期限在阻塞系统调用中的观察时机仍按 [26-archive.md](../../../26-archive.md) 的残余风险记录。
