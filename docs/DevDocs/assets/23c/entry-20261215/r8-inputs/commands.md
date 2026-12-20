# 23C-R8-INPUTS 复现与核验命令

以下命令在仓库根目录 `D:/project/Xiao/Xiao`（WSL `/mnt/d/project/Xiao/Xiao`）执行，使用全新临时路径，不覆盖归档证据，不改产品代码/清单/限额。旧证据只读。`prepare.py`/`probe.py` 要求 WSL x86_64 root；`verify.py`/`verify-regressions.py` 要求关闭 Python 优化（拒绝 `-O`）。

## 1. WSL 夹具工具：固定 strace 6.19

宿主 WSL 未安装 `/usr/bin/strace`。本批从 Ubuntu `resolute` 的 `strace_6.19+ds-0ubuntu5_amd64.deb` 与 `libunwind8_1.8.3-0ubuntu1_amd64.deb` 解包并临时放置于 `/root/r8-inputs-strace`；归档后已删除，仅保留证据收据中的文件来源/大小/SHA-256 与版本输出。

```bash
MSYS_NO_PATHCONV=1 wsl.exe -d Ubuntu-26.04 -u root -- bash -c '
  set -e
  mkdir -p /root/r8-inputs-strace
  # 将上述两个 .deb 放到 /root 后：
  dpkg-deb -x /root/strace_6.19+ds-0ubuntu5_amd64.deb /root/r8-inputs-strace
  dpkg-deb -x /root/libunwind8_1.8.3-0ubuntu1_amd64.deb /root/r8-inputs-strace
  /lib64/ld-linux-x86-64.so.2 --library-path /root/r8-inputs-strace/usr/lib/x86_64-linux-gnu \
    /root/r8-inputs-strace/usr/bin/strace -V | head -1
'
```

## 2. 隔离构建、实际 Bun CLI 采集与原始核验（WSL）

`prepare.py` 只从 HEAD `9701d688...` 的 canonical-LF `git archive` 解包，合并收据目录仅把快照副本 `linux.json` 的 `link_directories` 改为 `<run>/link-root` 并复制 7 个固定原生文件；构建使用隔离 `<run>/target`、`-j 2`、opt-level 1、`--locked --offline`，上限 2400 s（含版本探测与 Cargo）。`probe.py` 要求收据目录已存在且为空，预热后串行运行四个用例（真正调用 Bun CLI），最后删除整个 `<run>` 并写入 `cleanup.json`。

```bash
MSYS_NO_PATHCONV=1 wsl.exe -d Ubuntu-26.04 -u root -- bash -c '
  set -e
  run=/root/xiao-r8-inputs-23c00001
  receipt=/root/r8-inputs-receipt-23c00001
  test ! -e "$run"
  test ! -e "$receipt" && mkdir -m 700 "$receipt"
  assets=/mnt/d/project/Xiao/Xiao/docs/DevDocs/assets/23c/entry-20261215/r8-inputs
  PYTHONDONTWRITEBYTECODE=1 PYTHONPYCACHEPREFIX=/root/r8-inputs-pycache \
    python3 -B "$assets/prepare.py" --run-dir "$run" --strace-root /root/r8-inputs-strace
  PYTHONDONTWRITEBYTECODE=1 PYTHONPYCACHEPREFIX=/root/r8-inputs-pycache \
    python3 -B "$assets/probe.py" --run-dir "$run" --receipt "$receipt"
  PYTHONDONTWRITEBYTECODE=1 python3 -B "$assets/verify.py" \
    --receipt "$receipt" --raw-capture --offline-only --skip-git-status
  PYTHONDONTWRITEBYTECODE=1 python3 -B "$assets/verify.py" --receipt "$receipt" --raw-capture
'
```

原始收据模式要求 `prepare.py`、`probe.py`、`request-id.ts`、`.gitattributes` 与 24 个采集产物（候选清单、构建日志、原生前缀、身份、成功缓存、四组流/运行日志、两份 trace、清理收据）和 `summary.json`；`--raw-capture` 与发布模式互斥。采集输出（本批归档值）：

```text
baseline-miss: exit 0 in 27.804 s
baseline-hit: exit 0 in 24.867 s
standalone-over: exit 2 in 23.565 s
script-over: exit 2 in 27.282 s
```

实际 CLI 命令形态：

```text
/root/23b2-tools/bun-linux-x64/bun --preload <repo>/docs/DevDocs/assets/23c/entry-20261215/r8-inputs/request-id.ts \
  <repo>/cli/ts/src/main.ts build sub-iterator.xiao -o sub-iterator -O0 -sub --obf-seed 1 --json
```

环境与路径精确记录于 `summary.json` 的 `records[*].env`/`argv`/`launched_argv` 与 `prepare.json`/`summary.json` 的 `warmup`。拒绝用例分别经 `XIAO_RUNTIME_LIBRARY` 绑定 >512MiB 稀疏原生文件（standalone-over）或引用 512MiB+1 叶子的 GNU 脚本（script-over）。隔离 run 在探针结束时删除；临时 strace 解包目录、备份、原始 receipt 副本与 pyc 缓存在归档核验后删除。

## 3. 归档 / 发布模式收据

发布目录即本证据目录，在原始采集产物基础上包含 `README.md`、`commands.md`、`verify.py`、`verify-regressions.py` 与 `validation.json`；`summary.json` 的 `artifacts` 增加 `validation.json` 哈希，`supporting_artifacts` 增加四份文档/核验脚本哈希，原始 `CAPTURE_SHA256` 仅覆盖采集产物与四份采集支持脚本。归档目录内核验（WSL 含 live 固定物料哈希；Windows 与其它平台 live 记为 not_run）：

```bash
MSYS_NO_PATHCONV=1 wsl.exe -d Ubuntu-26.04 -u root -- bash -c \
  'PYTHONDONTWRITEBYTECODE=1 python3 -B /mnt/d/project/Xiao/Xiao/docs/DevDocs/assets/23c/entry-20261215/r8-inputs/verify.py'
```

```powershell
python -B docs/DevDocs/assets/23c/entry-20261215/r8-inputs/verify.py --offline-only
```

核验器入口读取收据内扁平 UTF-8/LF 文件（全部 <1MiB），重建 canonical archive、候选清单、私有根、固定物料、strace 证据、预热、嵌入身份、成功缓存、逐用例响应/快照/保护、夹具、trace 语义、清理与状态链，并比对 `validation.json`、可信捕获摘要与可信检出文档/脚本。`--receipt <dir>` 可核验外部副本，`--skip-git-status` 跳过工作区扫描（WSL 上 Git 状态改用宿主 `git.exe`），`--offline-only` 跳过 live 哈希，`--raw-capture` 核验原始格式。

## 4. 正反例回归（Windows 与 WSL）

```powershell
python -B docs/DevDocs/assets/23c/entry-20261215/r8-inputs/verify-regressions.py
```

```bash
MSYS_NO_PATHCONV=1 wsl.exe -d Ubuntu-26.04 -u root -- bash -c \
  'PYTHONDONTWRITEBYTECODE=1 python3 -B /mnt/d/project/Xiao/Xiao/docs/DevDocs/assets/23c/entry-20261215/r8-inputs/verify-regressions.py'
```

脚本在 `D:/Temp`（WSL 为 `/mnt/d/Temp`）临时复制收据，逐项修改并重算索引后调用核验器，覆盖重复键、路径/平台/HEAD、未绑定文件、LF/大小、候选清单、归档/Cargo 日志与耗时、strace、固定物料、预热、身份、成功缓存、逐用例响应/环境/RSS/快照/保护、夹具、trace 语义反例、validation、可信检出绑定、捕获摘要与原始/发布模式互斥；WSL 另测非空收据/采集失败清理与 `prepare.clean_run`。临时目录结束时删除；两端均输出 `status=ok`、`temporary_removed=true` 与本平台检查项数。

## 5. 语法、文档门禁与状态检查

```powershell
$assets = 'docs/DevDocs/assets/23c/entry-20261215/r8-inputs'
New-Item -ItemType Directory -Force D:/Temp/r8-inputs-pyc | Out-Null
@'
from pathlib import Path
import py_compile, sys
out = Path("D:/Temp/r8-inputs-pyc")
for name in ("prepare.py", "probe.py", "verify.py", "verify-regressions.py"):
    py_compile.compile(str(Path(sys.argv[1]) / name), cfile=str(out / (name + ".pyc")), doraise=True)
'@ | python -B - $assets
Remove-Item -Recurse -Force D:/Temp/r8-inputs-pyc
bun run check:docs
bun run check:usedocs
bun run check:layout
git diff --check
foreach ($file in (Get-ChildItem -LiteralPath $assets -Force -File)) {
    $diagnostics = @(git -c core.safecrlf=false diff --no-index --check -- /dev/null $file.FullName 2>&1)
    if ($LASTEXITCODE -ne 1 -or $diagnostics.Count -ne 0) {
        throw "Whitespace check failed for $($file.Name): $diagnostics"
    }
}
git rev-parse HEAD
git status --short
```

WSL 语法检查使用 `PYTHONPYCACHEPREFIX=/tmp/r8-inputs-pyc` 并在检查后删除，或与上面一样将 `cfile` 放在 `/tmp` 后清理。`git status --short` 预期仅 `?? .codex-tmp/` 与 `?? docs/DevDocs/assets/23c/entry-20261215/r8-inputs/`。本批未 commit/push。
