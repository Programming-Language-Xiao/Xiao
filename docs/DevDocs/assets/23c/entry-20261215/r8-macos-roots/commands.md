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

合同自检对完整原始日志、受信索引和归档上下文做往返校验。反例包括根数量和顺序错误、候选/core 错配、拒绝阶段错误、同 inode 的伪命中、状态或残留变化、请求 ID 错绑、错误 CI 上下文、重复 JSON 键、非法行尾、跨块 Cargo 错误、诊断打包及清理越界。

## 中枢推送与导入

1. 将本目录的准备文件与 `$workflow` 提交并推送到 `codex/23a-ollvm-probe`，记录准备提交 SHA。等候该工作流结束，记录 GitHub run ID、attempt、SHA、branch、event 与结论。若中枢选择手动采集，GitHub 需要先在默认分支识别这个工作流。
2. 从已确认的 run 获取指定 artifact 的 ID 和 GitHub 公布的 `sha256:` 摘要。先校验原始 ZIP，再提取 `index.json` 的 SHA-256。下面的 `run_id`、`run_attempt`、`artifact_id`、`archive_digest`、`run_sha`、`run_ref` 和 `run_event` 使用这一步独立确认的值。推送采集的 `run_ref` 为 `refs/heads/codex/23a-ollvm-probe`。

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
3. 核对 artifact 名为 `ollvm-macos-r8-roots-${run_id}-${run_attempt}`、GitHub 结论为 `success`、六个采集/核验步骤均为 `success` 且 `verification.json.complete=true`。将通过核验的白名单收据追加导入 `$assets/macos-v1/`，登记 run URL、提交、attempt、ZIP 摘要和索引摘要。若运行失败，保留诊断件与实际步骤状态，按失败结果登记该次运行。
4. 成功收据导入后从 `$workflow` 移除临时 `push` 块及其注释，保留 `workflow_dispatch`，在中枢的导入提交前重跑本地自检和 `actionlint`。
