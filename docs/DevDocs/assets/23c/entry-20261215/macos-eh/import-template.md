# 23C-MACOS-EH 导入模板

以下字段用于下一次实际运行的导入。历史首跑的结果见 [macos-eh-v1](macos-eh-v1/README.md)。

| 项目 | 导入时的值 |
| --- | --- |
| Workflow / job | `ollvm-macos-eh.yml` / `macos-eh-arm64` |
| Run / attempt / URL | 待填 |
| Commit / ref / trigger | 待填 |
| Runner OS / arch / image / Xcode / SDK | 待填 |
| Artifact、大小及索引复核 | 待填 |
| prepare / build / probe / verify | 待填 |
| 固定基线 / DWARF / SJLJ | 待填 |
| `complete` / `eh_loader_negative_observed` | 待填 |
| CLI code / stage、独立 opt 缺失符号 | 待填 |
| EXE / 缓存 / IR / staging 断言 | 待填 |
| 省略项目、失败或未运行原因 | 待填 |

从已授权的 CI 运行下载 `ollvm-macos-eh-<run>-<attempt>`，解压到新的临时目录。
保留 `ci.json`、`index.json`、`omitted.json`、`verification.json` 和原始日志。先复核当前本地 Git
对象库已有 `ci.json` 对应的提交。核验读取该提交的源和模板字节，Windows CRLF 不影响导入复核。

```bash
eh=docs/DevDocs/assets/23c/entry-20261215/macos-eh
python3 "$eh/macos/verify-macos-eh.py" --repo "$PWD" \
  --receipt "$downloaded_receipt" --artifact --output "$separate_verification"
```

`evidence_valid=true` 时，在本证据目录另建以真实 run 与 attempt 命名的子目录并原样导入收据。
可以在子目录根补一份未索引的 `README.md`，独立核验输出放在索引目录之外。
有效 partial 仍返回 1 和 `complete=false`。校验失败时保留原结果和原因，等待复核。
尚未达到装载阶段的格子记为 `not_run`，实际成功的 SJLJ 保留 `success`。
首跑的临时 push 规则已移除，当前入口为 `workflow_dispatch`。
