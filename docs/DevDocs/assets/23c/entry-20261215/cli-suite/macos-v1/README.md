# 23C-MACOS-CLI-SUITE：macOS arm64 完整 CLI 测试集/typecheck 证据模板

- 分支 `codex/23a-ollvm-probe`，基线 HEAD `98511b0e`（Windows/WSL 完整 CLI 测试集已绿，
  macOS 未运行）。本批只增加独立轻量 CI 工作流、bounded receipt 收尾/复核脚本与本模板，
  不改生产契约/ABI/冻结接口，不改产品代码，不改旧证据。
- **当前状态：`not_run`**。本目录尚未包含本次 macOS run 的 artifact；工作流推送触发后，
  由中枢导入 artifact 到本目录并更新状态、结果表与 `ci.json`/`summary.json`。
- 范围：`bun test cli/ts` 全量（当前 37 文件 / 272 tests）、
  `bun x tsc --noEmit -p tsconfig.json`、parser/index 专项
  （`bun test cli/ts/src/commands/parser.test.ts cli/ts/src/commands/index.test.ts`）、
  文档门禁 `bun run check:docs` / `check:usedocs` / `check:layout`。
- 既有 Windows/WSL 证据（`windows-after-c13.log`、`linux-after-c13.log`、`summary.json` 等）
  位于上级目录 [cli-suite](../README.md)，本批不改写。

## 工作流与触发

- 新工作流 [macos-cli-suite.yml](../../../../../../../.github/workflows/macos-cli-suite.yml)：
  单 job `macos-cli-suite-arm64`，`runs-on: macos-15`（arm64），`timeout-minutes: 60`，
  `permissions: contents: read`，`concurrency` 按 ref 串行不取消在途。
- **临时触发**：保留 `push: branches: [codex/23a-ollvm-probe]` 供中枢推送本分支触发首跑，
  同时保留 `workflow_dispatch`。**导入与复核后由中枢移除 `push` 段**（工作流未进入默认
  分支前不能直接 dispatch；移除 `push` 前使用本分支推送触发，无需 `paths` 过滤以免漏掉
  运行期依赖变更）。
- 步骤顺序：
  1. 初始化隔离路径 `$RUNNER_TEMP/23c-macos-cli-suite-<run_id>-<attempt>/receipt`；
  2. `actions/checkout@v7`；
  3. `oven-sh/setup-bun@v2`，`bun-version: 1.4.5`；
  4. 记录宿主工具版本（`uname -a`、`sw_vers`、`bun`、`python3`、`git`、`bash`/`zsh`/`fish`、
     `clang`、磁盘）到 `setup/tool-versions.txt`；
  5. `bun install --frozen-lockfile`（日志 `logs/install.log`，退出码 `setup/install.exit`）；
  6. `bun test cli/ts`（全量；步骤超时 30min）；
  7. `bun x tsc --noEmit -p tsconfig.json`（10min）；
  8. parser/index 专项（10min）；
  9. `bun run check:docs`（5min）、`bun run check:usedocs`（5min）、`bun run check:layout`（10min）；
  10. `always()` 收尾 `finalize-macos-cli-suite.py`；
  11. `always()` 上传 artifact；
  12. `always()` 运行 `verify-macos-cli-suite.py --require-pass` 作为最终门禁。
- **未安装 Rust 工具链**：CLI 测试不构建也不调用真实 `xiao-core`/`cargo`/`rustc`（核心与
  clang 均为替身或 `process.execPath`），类型检查与测试均只需 Bun 1.4.5 + `bun install` 的
  TypeScript 依赖，因此保持轻量、不增加 Rust 编译时间。
- 6 个运行步骤（全量/typecheck/专项/docs/usedocs/layout）使用 `continue-on-error` 顺序执行并
  各自记录退出码，确保任一失败时其余步骤仍能产出真实日志；最终由 verify 门禁按全部
  `outcome` 与退出码判定 job 红/绿。失败不隐藏、不跳过、不弱化断言。

## Artifact 与目录布局

- 固定名 `macos-cli-suite-<run_id>-<attempt>`，`if: always()`、`if-no-files-found: error`、
  保留 30 天。所有单文件严格 `< 1 MiB`。
- 起点 `$RUNNER_TEMP/23c-macos-cli-suite-<run_id>-<attempt>/receipt`：

  ```text
  ci.json                运行/平台/工具/outcomes/exit_codes/材料摘要/omitted/problems
  summary.json           结构化真实结果：pass/skip/fail/expect、退出码、overall_passed/status
  index.json             全部 artifact 文件（不含 index.json 自身）字节数与 SHA256
  omitted.json           仅当发生日志截断或隔离时出现（不含被截断内容）
  setup/
    tool-versions.txt, install.exit, cli-tests.exit, typecheck.exit,
    focused.exit, docs.exit, usedocs.exit, layout.exit
  logs/
    install.log, cli-tests.log, typecheck.log, focused.log, docs.log,
    usedocs.log, layout.log
  ```

- **bounded 日志**：单文件 `>= 1 MiB` 的日志/文本在收尾时截断为头部 256 KiB + 尾部
  512 KiB，中间插入 ASCII 截断标记（原字节数、原 SHA256、保留字节数、删去中段字节数），
  原始字节数与 SHA256 记入 `omitted.json` 与 `ci.json.omitted`；最终文件仍严格 `< 1 MiB`。
  非日志文件超限、包含私钥/常见 GitHub token 模式（`BEGIN ... PRIVATE KEY-----`、
  `ghp_`/`github_pat_`/`gh[osur]_` 长 token）时移出 receipt 隔离并记录 problem，收尾退出非零，
  但 artifact 仍上传 bounded 内容。
- 已入库模板文件（`README.md`、`finalize-macos-cli-suite.py`、`verify-macos-cli-suite.py`）
  不属于 CI artifact；导入 artifact 到本目录后，`verify-macos-cli-suite.py` 允许这 3 个模板
  文件存在且不要求出现在 `index.json` 中。

## 预期结果与判定

- 参照 Windows C13 后（267 pass / 5 skip / 0 fail / 1353 expect）与 WSL C13 后
  （264 pass / 8 skip / 0 fail / 1343 expect）的真实结果，macOS 预期：
  - 全量 `bun test cli/ts`：37 文件 272 tests，`fail=0`、退出码 0，`pass/skip/expect` 以
    macOS 真机实际解析值为准（skip 数随平台工具可用性变化：macOS 自带 `zsh`，预计 zsh
    用例会实际运行；`fish` 默认不在 runner 上，可能 skip；2 个 Windows-only 用例、PowerShell
    专属用例与需 `XIAO_TOOLCHAIN_SMOKE=1` 的用例预期 skip；不预设固定 skip 断言）。
  - parser/index 专项：预期 30 pass / 0 fail / 316 expect，退出码 0。
  - `bun x tsc --noEmit -p tsconfig.json`：退出码 0。
  - `check:docs` / `check:usedocs` / `check:layout`：退出码 0（layout 在 Windows 已绿；
    macOS 首次实测，若 10min 步骤超时会在 summary 记为 failure）。
- `summary.json.overall_passed=true` 当且仅当 7 个步骤 `outcome=success` 且退出码均为 0，
  且全量/专项解析到 `fail_count=0`、`pass_count` 非空；`status` 为 `passed` 或 `failed`。
  `verify-macos-cli-suite.py --require-pass` 按此判定 workflow 门禁。
- 首跑若出现真实失败：完整失败日志保留在 artifact（不隐藏）；能本地判定为测试平台假设
  （如路径/换行/Shell 工具差异）的可在后续批次最小修复并保留断言，禁止删除/跳过/弱化断言；
  产品 bug 保留失败与证据、不在本批盲改。

## 导入步骤（中枢推送触发后）

以下命令均为文本记录：

```text
# 1. 推送本分支触发（临时 push 段），等待 macOS run 完成
git push origin codex/23a-ollvm-probe
gh run list --workflow macos-cli-suite.yml --branch codex/23a-ollvm-probe --limit 5
gh run view <run_id> --json status,conclusion,headSha,jobs

# 2. 下载固定名 artifact 到临时目录
gh run download <run_id> --name macos-cli-suite-<run_id>-<attempt> --dir <temp-dir>

# 3. 将 artifact 内容（ci.json/index.json/summary.json/setup/logs/omitted.json 等）
#    复制到本目录，保留 README.md 与两个 .py 脚本不覆盖；
#    若首个 artifact 失败或需复跑，把旧 run 文件归档到本目录之外的同级目录
#    （如同级 macos-run-<old_run_id>/），保持本目录只含当前 receipt + 3 个模板文件，
#    不覆盖历史。

# 4. 本地复核结构与真实结果（默认不要求全绿；全绿时加 --require-pass）
python3 docs/DevDocs/assets/23c/entry-20261215/cli-suite/macos-v1/verify-macos-cli-suite.py \
  --receipt docs/DevDocs/assets/23c/entry-20261215/cli-suite/macos-v1
python3 docs/DevDocs/assets/23c/entry-20261215/cli-suite/macos-v1/verify-macos-cli-suite.py \
  --receipt docs/DevDocs/assets/23c/entry-20261215/cli-suite/macos-v1 --require-pass

# 5. 更新本 README 状态/结果表/日志链接，并由中枢移除 workflow 的 push 段后提交证据。
```

- 已提供 `finalize-macos-cli-suite.py`（workflow `always()` 收尾：截断/隔离、解析 Bun 计数、
  生成 ci/summary/index/omitted）与 `verify-macos-cli-suite.py`（本地/门禁独立复核：平台
  `macOS/ARM64`、文件 `<1MiB`、无敏感模式、index 哈希、退出码与解析计数一致、真实状态）；
  下载 artifact 使用 `gh run download` 单条命令，无需额外 fetch 脚本。
- `verify` 不运行产品/测试，本机复核不代表 macOS 真机执行证据；macOS 证据只来自该 workflow
  的 runner artifact。

## 未覆盖与风险

- 未在 macOS 运行完整 Rust 构建、LLVM 产品构建或真实 `xiao-core` 集成测试；本批只覆盖
  TypeScript CLI 全量/typecheck/专项与文档门禁。
- 风险：
  - runner 容量/排队可能导致 run 延迟或取消（`concurrency` 串行不取消，需重新触发）；
  - `bun x tsc` 依赖 workspace 的 `typescript`（`tools/doc-coverage`）经 `bun install` 安装，
    若 lockfile/解析变化可能导致命令异常，日志会记录；
  - macOS 平台差异：`tmpdir()` 位于 `/var/folders/...`（指向 `/private/var`）；`zsh` 真实
    用例首次在 macOS 运行；`fish` 可能缺失导致 skip；Git 冷探测 2000ms 预算；`/bin/bash`
    向量测试；这些均在首跑日志中如实记录，不预先跳过；
  - 60min job 上限：全量测试窗口 30min，typecheck 10min，专项 10min，docs/usedocs/layout
    各 5/5/10min；若环境异常慢可能触发步骤/整体超时，超时步骤记为 failure 且 artifact
    仍由 `always()` 收尾上传（已产生的部分日志会保留）；
  - 单文件日志超 1MiB 会截断头尾并记录原 SHA256/字节数，中段内容不进入 artifact；
  - 临时 `push` 触发段必须在首跑与导入后由中枢移除，避免后续每次推送重复消耗 macOS 分钟数；
  - 工作流未进入默认分支前无法直接 `workflow_dispatch`，需本分支推送或合并后使用。

## 本地门禁（2026-12-17，Windows）

本批新增/修改文件在 Windows 本地完成门禁（macOS 部分未执行，状态仍 `not_run`）：

- `actionlint`（本地 `.codex-tmp/actionlint.exe` v1.7.7）：新 workflow 退出 0。
- YAML 合同检查：`macos-15`、`timeout-minutes: 60`、Bun `1.4.5`、`bun install --frozen-lockfile`、
  全量/typecheck/专项/docs/usedocs/layout 命令、临时 `push` 分支 + `workflow_dispatch`、
  artifact 固定名、`always()` 收尾/上传/verify 均存在（脚本断言退出 0）。
- Python `py_compile`：`finalize-macos-cli-suite.py`、`verify-macos-cli-suite.py` 退出 0。
- `bun run check:docs`、`bun run check:usedocs`、`bun run check:layout`：退出 0。
- 临时目录自测 `finalize`/`verify`：全绿、单步骤失败（默认结构 verify 通过、`--require-pass`
  拒绝）、`>1MiB` 日志截断（<1MiB 且记录原 SHA256/字节数）、私钥模式隔离与 `problems` 非零、
  导入后模板文件放行均符合预期；本机为 Windows，verify 平台校验拒绝把本地 receipt 当作
  macOS 证据（符合设计）。
- 未 commit/push/dispatch。
