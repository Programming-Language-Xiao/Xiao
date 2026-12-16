# 23C-CLI-SUITE：完整 CLI 测试集遗留失败定位与修复（2026-12-17）

- 分支 `codex/23a-ollvm-probe`，基线 HEAD `21cf343f`。
- 范围：`cli/ts` 完整测试集（37 文件 / 270 项）、`bun x tsc --noEmit -p tsconfig.json`、
  `commands/index.test.ts` + `commands/parser.test.ts` 专项、文档门禁
  `check:docs` / `check:usedocs` / `check:layout`。
- 原 CLI 全集修复已由中枢提交为 `a643582d`；后续 C13 进程树修复由中枢提交为 `6ef29489`；未修改协议/ABI/冻结契约；未修改 `crypto-cli/checks/` 等旧证据。

## 原始失败清单（旧日志）

旧日志位于 `docs/DevDocs/assets/23c/entry-20261215/tls-cancel/crypto-cli/checks/`：

- Windows `ts-tests.log`：264 pass / 5 skip / 1 fail。失败项：
  `冷进程首次探测及时返回真实无上游分支`（`cli/ts/src/ui/git.test.ts`，
  `Expected: 0` / `Received: 143`，2280.89ms，被 2000ms 期限杀死）。
- WSL `linux-ts-tests.log`：255 pass / 6 skip / 9 fail。失败项：
  1. `CLI 入口 > --inLF 执行完整缓冲区时沿用 CLI 核心注入`（`main.test.ts`）
  2. `raw mode 保留真实多行、剔除 !outLF!，Ctrl+C 恢复状态并返回新提示符码`（5000ms 超时）
  3. `括号粘贴中以换行结束的控制行按 Enter 语义剔除`（5000ms 超时）
  4. `同一输入块中的第二个 Enter 不得绕过可见确认态`
  5. `确认后调用完整源码并恢复覆盖模式、剪贴板和光标`
  6. `执行期 SIGINT 只取消本次运行，缓冲区和光标可继续编辑`（5000ms 超时）
  7. `确认态尺寸变化重画标题，输出期间不重排历史内容`
  8. `核心执行失败仍结束输出段并保留编辑状态`
  9. `Kitty 所有按键确认后 Shift+Enter 进入确认态`

本次复现：

- Windows（PowerShell 执行策略为 Restricted，未设环境变量）：
  `windows-before-restricted-policy.log` 为 252 pass / 5 skip / 13 fail =
  1 项 Git 冷启动 + 12 项 Shell 激活测试（`powershell.exe -File` 被执行策略拒绝）。
- Windows（沿用旧基线的 `PSExecutionPolicyPreference=Bypass`）：
  `windows-before.log` 为 264 pass / 5 skip / 1 fail，与旧日志一致。
- WSL Ubuntu-26.04（`/mnt/d` 仓库，bun 1.4.5）：`linux-before.log` 为
  256 pass / 6 skip / 8 fail；旧日志第 9 项 `确认态尺寸变化重画标题` 本次因时序偶发通过，
  与其余 8 项同一根因（固定短延时竞态），说明该失败是时序 flaky。

## 根因

### 1. Windows Git 冷启动 1 项（产品 CLI + 测试夹具的环境 spawn 路径）

- 本机实测（见 `root-cause-evidence.txt`）：在 Bun 进程中直接 spawn `git.exe`/`where.exe`/
  `bun.exe` 会偶发/集中阻塞约 10 秒（即使清理 PATH），而经 `cmd.exe` 启动同一命令约
  0.1~0.2 秒；旧夹具只检测 `mingw64\bin` 并放宽时限，对当前 `ucrt64` 安装无效。
- 产品 `cli/ts/src/ui/git.ts` 的 `readGitStatus` 原先直接用 `node:child_process.spawn("git")`。
  子进程内首次探测因此阻塞超过 `probeGitSummary` 的 250ms 期限，返回
  `X11-REPL-GIT-001 timeout`（与旧证据 `crypto-cli/checks/ts-git-msys-path.stderr.log` 一致）；
  测试外层也在 2000ms 期限杀死未完成子进程（exit 143）。修复前本机带
  `[CLI] git = { summary = true }` 的真实 CLI 冷启动实测约 20.8s 并报 timeout。
- 测试夹具 `Bun.spawn(bun.exe)` 本身在本机同样偶发阻塞约 10s，需在 Windows 经 cmd
  启动冷子进程，否则运行时建子进程开销进入计时。

### 2. WSL main/REPL 多行 9 项（测试夹具时序）

`runMultilineSession` 启动后先异步解析 `resolveEffectiveLocale`（在 WSL 访问 `/mnt/d`
时约 25ms 才进入 raw mode 并挂上输入监听），而失败测试在启动后只固定等待
`setTimeout 0/5/10/20ms` 就写入多段输入或调用 `input.end()`：

- 多段写入在未挂监听前进入流缓冲，随后被合并为一个数据块；同一块里的第二个 Enter 按产品
  规则被丢弃，确认态不出现，测试等待确认或超时。
- 部分测试在监听建立前 `input.end()`，`data` 与 `end` 同批到达时 `onEnd` 先置
  `finished=true`，排队的 `consume` 看到 `finished` 直接返回，整块输入被丢弃。
- 这是测试夹具对“会话就绪”和“确认态可见/执行完成”的固定短延时假设，在慢文件系统上不稳健；
  其余同类测试已用 `waitFor` 同步所以一直通过。

### 3. Windows Shell 激活 12 项（本次复现额外发现的环境依赖）

`activation.test.ts` 生成临时 `hook.ps1` 后以 `powershell.exe -NoProfile -NonInteractive -File`
运行；本机执行策略为 Restricted 时 12 项 PowerShell 用例被拒绝（旧基线通过
`PSExecutionPolicyPreference=Bypass` 环境变量绕过）。属于测试夹具环境依赖。

## 修复

- 产品 `cli/ts/src/ui/git.ts`：Windows 下经 `cmd.exe /d /s /c git status --porcelain=v2 --branch`
  启动（`/d /s` 关闭 AutoRun 与引号语义变化）；`cmd` 报告带引号的 `git` 未找到时映射为
  `ENOENT`，保持 `unavailable` 诊断；输出解析、超时中止、退出码和诊断契约不变。
- 测试 `cli/ts/src/ui/git.test.ts`：Windows 经 cmd 启动冷子进程（脚本写入临时
  `probe.ts`），隔离测试运行时的子进程创建开销；保留既有 mingw64 时限放宽；冷子进程仍
  全新加载 `git.ts` 并首次调用 `probeGitSummary`，全部断言保留。
- 测试 `cli/ts/src/repl/multiline.test.ts`：8 个失败用例把固定 `setTimeout` 替换为 `waitFor`：
  等待 raw mode 与数据监听就绪；等待确认态可见后再发确认/中断；等待输出/错误渲染完成或
  raw mode 恢复后再 `input.end()`；断言全部保留。
- 测试 `cli/ts/src/main.test.ts`：`--inLF` 用例同样等待就绪、确认态与执行输出后再结束输入。
- 测试 `cli/ts/src/environments/activation.test.ts`：为测试临时生成的 `hook.ps1` 子进程增加
  `-ExecutionPolicy Bypass`，使 Restricted 策略机器也能运行真实 PowerShell hook，不改断言。

## 修复前后结果

| 平台 | 修复前 | 修复后 | 日志 |
| --- | --- | --- | --- |
| Windows | 264 pass / 5 skip / 1 fail（Restricted 策略下 13 fail） | 265 pass / 5 skip / 0 fail | `windows-before.log`、`windows-before-restricted-policy.log`、`windows-after.log` |
| WSL | 255 pass / 6 skip / 9 fail（旧证据）；本次复现 8 fail | 264 pass / 6 skip / 0 fail | `linux-before.log`、`linux-after.log` |
| Windows typecheck | 通过 | exit 0 | `windows-typecheck.log` |
| WSL typecheck | 通过 | exit 0 | `linux-typecheck.log` |
| Windows parser/index 专项 | 30 pass / 0 fail / 316 expect | 30 pass / 0 fail / 316 expect | `windows-focused.log` |
| WSL parser/index 专项 | 30 pass / 0 fail / 316 expect | 30 pass / 0 fail / 316 expect | `linux-focused.log` |

真实 CLI 复验（Windows，`[CLI] git = { summary = true }`，空 stdin 退出）：修复前约 20841ms
并输出 `X11-REPL-GIT-001: Git 摘要已降级（timeout）`；修复后约 877ms，仅提示符输出、无降级诊断。
文档门禁 `check:docs` / `check:usedocs` / `check:layout` 均通过（`docs.log`、`usedocs.log`、`layout.log`）。

完整命令与工作目录、环境变量见 `commands.txt`；结构化汇总见 `summary.json`。

## C13 修复（Windows 经 cmd 代理的进程树终止）

复审 C13 low：`a643582d` 在 Windows 经 `cmd.exe` 启动 Git 后，超时/中止/64KiB 输出上限仍只
`child.kill()`，只杀 `cmd.exe` 而可能遗留 `git.exe` 孙子进程。

### 修复

- 基线 HEAD `a643582d` 工作树，修改 `cli/ts/src/ui/git.ts`：统一 `terminate()` 逻辑，
  超时（`controller.abort` → `onAbort`）与 64KiB 输出上限都走同一路径，`terminate` 与
  `finish` 均幂等；非 win32 仍直接 `child.kill()`，原行为不变。
- Windows 下以固定参数经 `cmd /d /s /c <SystemRoot>\System32\taskkill.exe /PID <pid> /T /F`
  终止整棵进程树（`PID` 为数字，无 shell 拼接/用户输入；`stdio: "ignore"` 不阻塞探针返回）。
  本环境 Bun 直接 spawn `.exe` 实测约 10 秒、经 cmd 约 0.1 秒，故与 `git` 启动方式一致经
  cmd 调系统 taskkill。等 taskkill 退出/失败后再 `child.kill()` 兜底，避免先杀 `cmd.exe`
  导致 `/T` 找不到孙子进程。
- 解析、诊断码（`X11-REPL-GIT-001` / `unavailable` / `not-repository` / `timeout` /
  `failed` / `no-branch`）、250ms 默认期限、64KiB 输出上限与退出码契约不变。

### 回归测试（`cli/ts/src/ui/git.test.ts`，保留全部既有断言）

- 新增两个 Windows-only 用例：临时假 `git.cmd` 启动长期存活的 Bun 孙子进程并写 PID，
  分别覆盖探测超时（3000ms）与 70KiB 输出超限（`failed` 诊断）；断言结果契约后，经
  cmd 包装的 `tasklist` 轮询确认该 PID 在 10 秒内消失。WSL 跳过分平台用例。
- Windows `git.test.ts`：6 pass / 0 fail / 22 expect（`windows-git-c13.log`）；旧用例断言未改。

### 手动孤儿进程检查（`c13-orphan-check.log`）

命令（pwsh，仓库根目录）：

```powershell
pwsh -NoProfile -Command 'Set-Location D:\project\Xiao\Xiao; bun D:\project\Xiao\.xiao-orchestrator\tmp\c13-orphan-check.ts'
```

脚本经真实 `git.ts` 的 `probeGitSummary` 路径运行临时假 `git.cmd` 启动 `ping -n 30` 孙子进程：

- 修复前（仅 `child.kill()`）：`before-fix during` 见 `PING.EXE` PID 43548；
  `child.kill()` 后 1.2 秒仍为同一 PID 43548（孤儿存活）。
- 修复后（`git.ts` 超时路径，`timeoutMs=2500`）：探测中见 `PING.EXE` PID 56316；
  探针 2520ms 返回 `X11-REPL-GIT-001 timeout`；探针返回 1.5 秒后 `tasklist` 已无 `PING.EXE`。

### C13 复跑结果（新日志，旧日志保持原样）

| 项 | 结果 | 日志 |
| --- | --- | --- |
| Windows `bun test cli/ts` | 267 pass / 5 skip / 0 fail / 1353 expect（37 文件，89.04s） | `windows-after-c13.log` |
| WSL `bun test cli/ts` | 264 pass / 8 skip / 0 fail / 1343 expect（37 文件，29.92s；新增 2 项 Windows-only 跳过） | `linux-after-c13.log` |
| Windows `tsc --noEmit` | exit 0 | `windows-typecheck-c13.log` |
| WSL `tsc --noEmit` | exit 0 | `linux-typecheck-c13.log` |
| Windows parser/index 专项 | 30 pass / 0 fail / 316 expect | `windows-focused-c13.log` |
| WSL parser/index 专项 | 30 pass / 0 fail / 316 expect | `linux-focused-c13.log` |
| Windows `check:docs` / `check:usedocs` / `check:layout` | 全部 exit 0 | `docs-c13.log`、`usedocs-c13.log`、`layout-c13.log` |

## 残余与环境说明

- 本批未修改协议/ABI/冻结接口；`git.ts` 的 Windows 启动方式变更保持原诊断码与解析输出。
- WSL 的 `check:layout` 仍以 Windows 结果为准（历史上 WSL `/mnt/d` 全仓扫描不等待完成）。
- 未在 macOS 执行本批检查；未改动任何旧证据文件。
- 后续 23C-MACOS-CLI-SUITE 已在 macos-15 arm64 真机补跑（run `49919449201`，HEAD `0e81e79c`）：265 pass/7 skip/0 fail/1453 expect、typecheck/专项/docs/usedocs/layout 均 success，见 [macos-v1/README.md](macos-v1/README.md)。
