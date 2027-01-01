# 23C-R8-MACOS-ROOTS 检查与交接命令

以下命令从仓库根执行。示例使用 Bash，Windows 可以使用 Git Bash；如果本机 Python 命令为 `python3`，替换示例中的 `python`。自检需要 Python 3.12+、PyYAML、Git 与 Bash。

## 本地检查

```bash
assets=docs/DevDocs/assets/23c/entry-20261215/r8-macos-roots
workflow=.github/workflows/ollvm-macos-r8-roots.yml
python -B "$assets/check-contracts.py"
python -B -c 'import pathlib, py_compile, sys, tempfile
with tempfile.TemporaryDirectory() as output:
    for script in pathlib.Path(sys.argv[1]).glob("*.py"):
        py_compile.compile(str(script), cfile=str(pathlib.Path(output) / (script.name + "c")), doraise=True)' "$assets"
actionlint "$workflow"
bun run check:docs
bun run check:usedocs
bun run check:layout
git diff --check
```

合同自检涵盖 REVIEW-49 反例、合法 SDK 增项、无 fetch 的本地快照、完整日志和摘录的归档往返。构建与采集测试在临时目录执行脚本函数，模拟外部进程及权限边界，不运行真实 macOS CLI。

自检从 23C 固定导入提交读取首跑 `macos-v1/`。仅克隆 `main` 时，先执行 `git fetch --no-tags origin codex/23a-ollvm-probe`。浅克隆使用同一命令并加上 `--unshallow`。

旧的 Windows 检出可能仍有 CRLF 工作流。自检只在内存中将整份 YAML 的一致 CRLF 转为 LF，仍拒绝混合行尾、孤立 CR 和成功收据内的 CR。已有检出可直接自检。如需刷新为 LF，先核对 `git status --short -- "$workflow"` 为空，再执行以下命令，仅从索引刷新该文件。

```bash
git -c core.autocrlf=false -c core.eol=lf checkout-index --force -- "$workflow"
git ls-files --eol -- "$workflow"
python -B "$assets/check-contracts.py"
```

## 首跑回验（已结束）

[首跑 50807949487](https://github.com/Programming-Language-Xiao/Xiao/actions/runs/50807949487) 的收据已导入 23C 专题分支，临时 `push` 触发已移除，工作流仅保留 `workflow_dispatch`。以下参数来自 REVIEW-49 独立复核的下载索引和 GitHub 上下文。在含首跑收据的专题分支检出中执行。

```bash
python -B "$assets/verify-macos-roots.py" --repo . --receipt "$assets/macos-v1" \
  --trusted-index-sha256 58e210b271c0890d04155a075d9ab10b4537e29cbf192584046bd1070a4879f6 \
  --trusted-run-id 50807949487 --trusted-run-attempt 1 \
  --trusted-sha 7f7bd905e45d61c11045d215d5ce86fd1d075512 \
  --trusted-ref refs/heads/codex/23a-ollvm-probe --trusted-event push
```

## 后续重采条件

1. C121 在默认分支 `main` 收录工作流且合同自检通过后可关闭。重采需经授权后使用 `workflow_dispatch`，发布状态为 `release_authorized=false`。记录 run URL、ID、attempt、SHA、branch、event 和各步结论。
2. 从已确认的 run 获取指定 artifact 的 ID 和 GitHub 公布的 `sha256:` 摘要。先校验原始 ZIP，再提取 `index.json` 的 SHA-256。下面的 `run_id`、`run_attempt`、`artifact_id`、`archive_digest`、`run_sha`、`run_ref` 和 `run_event` 使用这一步独立确认的值。

   ```bash
   repo=Programming-Language-Xiao/Xiao
   gh api "repos/$repo/actions/runs/$run_id/attempts/$run_attempt" \
     --jq '[.id,.run_attempt,.head_sha,.head_branch,.event,.path,.conclusion] | @tsv'
   gh api "repos/$repo/actions/runs/$run_id/artifacts" --paginate \
     --jq '.artifacts[] | [.name,.id,.digest] | @tsv'
   download="$(mktemp -d)"
   gh api "repos/$repo/actions/artifacts/$artifact_id/zip" > "$download/bundle.zip"
   printf '%s  %s\n' "${archive_digest#sha256:}" "$download/bundle.zip" | sha256sum -c -
   ```

   摘要校验通过后执行提取及收据核验。

   ```bash
   python -m zipfile -e "$download/bundle.zip" "$download/receipt"
   index_sha="$(sha256sum "$download/receipt/index.json" | cut -d' ' -f1)"
   python -B "$assets/verify-macos-roots.py" --repo . --receipt "$download/receipt" \
     --trusted-index-sha256 "$index_sha" --trusted-run-id "$run_id" \
     --trusted-run-attempt "$run_attempt" --trusted-sha "$run_sha" \
     --trusted-ref "$run_ref" --trusted-event "$run_event"
   ```
3. 核对 artifact 名为 `ollvm-macos-r8-roots-${run_id}-${run_attempt}`、GitHub 结论为 `success`、六个采集和核验步骤均为 `success` 且 `verification.json.complete=true`。把核验通过的白名单收据另存新批次，登记 artifact ID、ZIP 摘要和索引摘要，保留 `macos-v1/` 原件。失败时保留诊断件与实际步骤状态并登记失败结果。
