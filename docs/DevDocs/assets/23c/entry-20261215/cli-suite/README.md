# 23C-CLI-SUITE：完整 CLI 测试集遗留失败定位与修复（2026-12-17）

- 分支 `codex/23a-ollvm-probe`，基线 HEAD `21cf343f`。
- 范围：`cli/ts` 完整测试集（37 文件 / 270 项）、`bun x tsc --noEmit -p tsconfig.json`、
  `commands/index.test.ts` + `commands/parser.test.ts` 专项、文档门禁
  `check:docs` / `check:usedocs` / `check:layout`。
- 未修改协议、ABI、冻结契约；未修改 `crypto-cli/checks/` 等旧证据；未 commit/push。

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

## 残余与环境说明

- 本批未修改协议/ABI/冻结接口；`git.ts` 的 Windows 启动方式变更保持原诊断码与解析输出。
- WSL 的 `check:layout` 仍以 Windows 结果为准（历史上 WSL `/mnt/d` 全仓扫描不等待完成）。
- 未在 macOS 执行本批检查；未改动任何旧证据文件。
