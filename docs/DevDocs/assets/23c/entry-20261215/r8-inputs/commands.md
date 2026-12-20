# 23C-R8-INPUTS 复现与核验命令

## 1. 发布归档核验

从仓库根执行。当前 FIX30 检出支持 `b82b3075` 及生产输入等价的后续检出。核验固定源码提交 `9701d688` 的归档，并检查当前提交的快照、CLI、包和样例输入与该提交一致。Windows 运行离线项，WSL 默认复核实盘固定物料。

```powershell
$assets = 'docs/DevDocs/assets/23c/entry-20261215/r8-inputs'
python -B "$assets/verify.py"
wsl.exe -d Ubuntu-26.04 -u root --cd /mnt/d/project/Xiao/Xiao -- python3 -B "$assets/verify.py" --skip-git-status
```

`--skip-git-status` 跳过 WSL 挂载上的工作树扫描，仍比较生产输入提交、重建归档与执行实盘核验。`--offline-only` 仅用于离线对照。直接核验 `b82b3075` 的旧版脚本时，在两个平台都加 `--skip-git-status`，或按下一节在固定源码检出导出原件。

## 2. 固定源码检出与脚本导出

在 WSL Ubuntu-26.04 的 root Bash 中，从 `/mnt/d/project/Xiao/Xiao` 执行。采集要求 HEAD 为 `9701d688`，本批文件首次入库于 `b82b3075`。隔离 LF 检出按 Git 文件清单复制 34 份证据，并逐项核对选定版本的 25 项产物与 8 项支持摘要。默认复制可信工作树中的 FIX30 版本。把 `bundle` 设为 `b82b3075` 可从 Git 原样导出初版，再运行代码块末尾的命令复核初版归档。临时检出放在 `/root/r8-inputs-repro-*`，避开初版核验器扫描的 `/root/xiao-r8-inputs-*`。

```bash
set -euo pipefail
repo=$(pwd -P)
assets=docs/DevDocs/assets/23c/entry-20261215/r8-inputs
scratch=$(mktemp -d /root/r8-inputs-repro-XXXXXXXX)
checkout="$scratch/checkout"
bundle=worktree

git clone --shared --no-checkout -c core.autocrlf=false -c core.eol=lf -- "$repo" "$checkout"
git -C "$checkout" sparse-checkout set --no-cone -- \
  /.cargo/config.toml /core/rust /stdlib /cli/ts /package.json /bun.lock \
  /docs/DevDocs/assets/23c/entry-20261214/semantics/sources/sub-iterator.xiao
git -C "$checkout" switch -C codex/23a-ollvm-probe 9701d688802c2293c3d50499ade447acda4eb783

python3 -B - "$repo" "$checkout" "$assets" "$bundle" <<'PY'
from pathlib import Path
import hashlib
import json
import subprocess
import sys

repo, checkout = map(Path, sys.argv[1:3])
assets, bundle = sys.argv[3:5]
evidence = "b82b30757d536f2513cb6d63311022c724440404"

def git(*args):
    return subprocess.check_output(["git", "-C", str(repo), *args])

names = git("ls-tree", "-r", "--name-only", evidence, "--", assets).decode().splitlines()
data = {name: ((repo / name).read_bytes() if bundle == "worktree" else git("show", f"{bundle}:{name}"))
        for name in names}
summary = json.loads(data[f"{assets}/summary.json"])
index = summary["artifacts"] | summary["supporting_artifacts"]
if len(names) != 34 or set(data) != {f"{assets}/{name}" for name in set(index) | {"summary.json"}}:
    raise RuntimeError("unexpected evidence bundle")
for name, digest in index.items():
    if hashlib.sha256(data[f"{assets}/{name}"]).hexdigest() != digest:
        raise RuntimeError(f"bundle digest differs: {name}")
for name, raw in data.items():
    target = checkout / name
    target.parent.mkdir(parents=True, exist_ok=True)
    target.write_bytes(raw)
PY

python3 -B "$checkout/$assets/verify.py"
```

## 3. WSL 实际采集与 raw 核验

使用上节按 `bundle=worktree` 导出的 FIX30 脚本。将指定版本的 Ubuntu 包解包进隔离临时目录。采集和核验以暂存相对路径、解包来源、文件摘要及完整版本输出绑定 strace。

```bash
mkdir "$scratch/packages" "$scratch/strace"
(
  cd "$scratch/packages"
  apt-get download strace=6.19+ds-0ubuntu5 libunwind8=1.8.3-0ubuntu1
)
dpkg-deb -x "$scratch/packages/strace_6.19+ds-0ubuntu5_amd64.deb" "$scratch/strace"
dpkg-deb -x "$scratch/packages/libunwind8_1.8.3-0ubuntu1_amd64.deb" "$scratch/strace"
libs="$scratch/strace/usr/lib/x86_64-linux-gnu"
/lib64/ld-linux-x86-64.so.2 --library-path "$libs" "$scratch/strace/usr/bin/strace" -V
```

Cargo 在隔离 `<run>/target` 中以 `-j 2`、opt-level 1、`--locked --offline` 构建，只有该 Cargo 调用使用 2,400 s 上限。`cargo --version`、`rustc -vV` 和准备时的 `strace -V` 各自使用 30 s 上限。探针预热每条调用上限 60 s，随后串行运行四个 Bun 用例。每次采集使用新的运行根和空收据目录。

```bash
run="/root/xiao-r8-inputs-$(python3 -B -c 'from uuid import uuid4; print(uuid4().hex[:8])')"
receipt="$scratch/receipt"
mkdir -m 700 "$receipt"
python3 -B "$checkout/$assets/prepare.py" --run-dir "$run" --strace-root "$scratch/strace"
python3 -B "$checkout/$assets/probe.py" --run-dir "$run" --receipt "$receipt"
python3 -B "$checkout/$assets/verify.py" --receipt "$receipt" --raw-capture
```

`--raw-capture` 使用 24 项采集产物、四份采集支持文件和 `summary.json`。实际检出路径用于核对 `checkout_path` 及两组 CLI 参数。采集结束后探针删除收据所指的 run。外部临时收据和隔离检出保存在 `$scratch`，查阅后可删除该 `mktemp` 创建的目录。

## 4. 回归

```powershell
python -B "$assets/verify-regressions.py"
wsl.exe -d Ubuntu-26.04 -u root --cd /mnt/d/project/Xiao/Xiao -- python3 -B "$assets/verify-regressions.py"
```

回归对临时收据重新计算相关摘要并检查预期诊断。FIX30 在 Windows 和 WSL 分别为 295、300 项，包含固定检出路径重绑、statx、线程和时窗、描述符和读取、采后 core、ELF 与缓存、暂存 strace、RSS、独立版本时限及 WSL 并行清理。新增对照覆盖复现目录前缀、嵌套 statx 字段、逐 PID 峰值和 detached 后的事件。终端列出各用例及 `temporary_removed`。

## 5. 语法、文档门禁与状态检查

```powershell
$assets = 'docs/DevDocs/assets/23c/entry-20261215/r8-inputs'
@'
from pathlib import Path
from tempfile import TemporaryDirectory
import py_compile
import sys

with TemporaryDirectory(prefix="xiao-r8-inputs-pyc-") as folder:
    for name in ("prepare.py", "probe.py", "verify.py", "verify-regressions.py"):
        py_compile.compile(str(Path(sys.argv[1]) / name), cfile=str(Path(folder) / (name + "c")), doraise=True)
'@ | python -B - $assets
if ($LASTEXITCODE -ne 0) { throw "py_compile exited $LASTEXITCODE" }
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
git status --short
```

WSL 语法检查可在 `python3 -B` 标准输入执行同一 Python 块，`TemporaryDirectory` 会删除编译缓存。逐文件 `git diff --no-index --check` 的通过口径为 exit 1、诊断为空。归档门禁记录见 [validation.json](validation.json)。
