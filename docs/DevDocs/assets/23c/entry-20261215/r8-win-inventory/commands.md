# 复现命令

在 `codex/23a-ollvm-probe` 分支使用包含 FIX19 的检出或工作树，从仓库根目录执行。
`d9ef20cb` 提供原始收据，`a0a101b4` 和 `497c232c` 分别提供 FIX16 和 FIX17 的归档日志。`23fb94a5` 固定生产快照，
候选 core 始终由该提交归档构建。当前提交与收据中的 `checkout_head` 都须通过固定生产输入的 Git 差异检查。

## 1. 隔离快照与候选 core 构建（Windows x64）

```powershell
$scripts = 'docs/DevDocs/assets/23c/entry-20261215/r8-win-inventory'
$suffix = [Guid]::NewGuid().ToString('N').Substring(0, 8)
$run = "D:/Temp/xiao-r8-win-inventory-$suffix"
$capture = "D:/Temp/r8-win-inventory-receipt-$suffix"
python -B "$scripts/prepare.py" --run-dir $run
if ($LASTEXITCODE -ne 0) { throw "prepare.py exited $LASTEXITCODE" }
```

`prepare.py` 用 `git -c core.autocrlf=false -c core.eol=lf archive --format=tar 23fb94a5 -- .cargo/config.toml core/rust stdlib`
生成 canonical LF 快照到 `$run/source`，只把 `$run/fixture` 前置到候选拷贝
`core/rust/crates/xiao-codegen-llvm/src/obfuscation/windows.json` 的顶层 `link_directories`，
校验快照逐文件与归档一致；随后经 `vcvars64.bat` 调用
`cargo +1.96.0-x86_64-pc-windows-msvc build --locked --offline --manifest-path core/rust/Cargo.toml -p xiao-driver --bin xiao-core -j 2`
（`CARGO_TARGET_DIR=$run/target` 隔离、`CARGO_PROFILE_DEV_OPT_LEVEL=1`、`CARGO_BUILD_JOBS=2`），
日志写入 `$run/windows-core-build.raw.log`，结果写入 `$run/build-result.json`。仓库内清单、产品代码、
限额和固定物料均不修改。

## 2. 实际 Bun CLI 用例

```powershell
[void](New-Item -ItemType Directory -Path $capture -ErrorAction Stop)
python -B "$scripts/probe.py" --run-dir $run --receipt $capture
if ($LASTEXITCODE -ne 0) { throw "probe.py exited $LASTEXITCODE" }
python -B "$scripts/verify.py" --receipt $capture
```

探针先预热固定工具（`clang`/`llvm-as`/`llc`/`opt`/`lld-link`/`rustc` 及
clang 编译链接、rustc native-static-libs 探测），随后用真实 Bun CLI 依次运行
`baseline-miss`、`baseline-hit`、`inventory-entries`、`inventory-depth`、
`inventory-bytes`、`entries-depth-admit`。环境覆盖固定为
`XIAO_CORE_PATH=$run/target/debug/xiao-core.exe`、
`XIAO_RUNTIME_LIBRARY=D:/Temp/23c2b-fixture-windows/xiao_runtime.lib`、
`XIAO_CLANG`/`XIAO_LLVM_AS`/`XIAO_LLC`/`XIAO_OPT` 取 `windows.json` 固定路径、
`XIAO_HOME` 位于隔离工作目录，`TEMP`/`TMP` 指向 `$run/tmp`。探针要求 `$capture` 是运行根以外的空目录。
探针负责清理传入的隔离运行根，包括预检失败。进入用例记录阶段后，探针还写出 `cleanup.json`。
新收据采用格式 2。探针在启动 Bun 前按运行目录后缀和用例名生成请求 ID，并通过 `request-id.ts`
预加载脚本将它写入实际发出的构建请求。探针记录实际 `checkout_head`、预设请求 ID 和进程数量，
并复制和索引所用脚本。`verify.py --receipt` 可核验带这些记录的格式 2 收据，脚本副本及摘要须与
运行核验器的可信检出一致。可信检出中脚本一致更新后生成的新收据按此规则核验。
仓库内的格式 1 归档收据沿用原始 CLI stdout，可按下一节直接核验。

以下 PowerShell 示例对应探针的 `baseline-miss` 子命令。运行时须已准备好 `$run/cli` 中的源码、
空夹具和上述工具环境，并使用第 1 节的 `$suffix` 和 `$scripts`。

```powershell
$case = 'baseline-miss'
$preload = (Resolve-Path -LiteralPath "$scripts/request-id.ts").Path
$cli = (Resolve-Path -LiteralPath 'cli/ts/src/main.ts').Path
$previousRequestId = $env:XIAO_R8_INVENTORY_REQUEST_ID
Push-Location -LiteralPath "$run/cli"
try {
    $env:XIAO_R8_INVENTORY_REQUEST_ID = "build-$suffix-$case"
    bun --preload "$preload" "$cli" build sub-iterator.xiao -o sub-iterator -O0 -sub --obf-seed 1 --json
} finally {
    $env:XIAO_R8_INVENTORY_REQUEST_ID = $previousRequestId
    Pop-Location
}
```

注意：Windows Bun CLI 对 `-o sub-iterator` 原样写入 `sub-iterator`（不追加 `.exe`），产物是
PE32+ x86_64 可执行文件；旧证据 r8-revalidate-v2 的探针用 `-o ...candidate.exe`。本批按要求命令
使用 `-o sub-iterator`，记录与运行对象为工作目录下的 `sub-iterator`。

## 3. 离线/实盘核验与反例

```powershell
$scripts = 'docs/DevDocs/assets/23c/entry-20261215/r8-win-inventory'
python -B "$scripts/verify.py"
python -B "$scripts/verify-regressions.py"
```

`verify.py` 在 Windows 上重算 Git 归档/清单/固定根实际库存（668 节点、665 文件、955,074,140 B）、
95 个固定物料、Runtime 与 665 个固定文件 SHA-256，并确认临时运行目录已删除；在 WSL 上运行时，
这些 Windows 本机实盘检查显式报告 `live.status=not_run`，离线核验结果单独记录为 `offline.status=ok`。
格式 1 的历史工作树 CRLF 清单摘要与 `d9ef20cb` 中的记录逐值比对。当前检出可采用
与固定 blob 等价的 LF 或 CRLF 字节。

WSL Ubuntu-26.04（在 `/mnt/d/project/Xiao/Xiao`）执行离线核验与语法检查。实测 WSL 的
`git status`/`git diff` 在该 9p `/mnt/d` 工作树上超过 90 s 未返回，因此 WSL 使用
`--skip-git-status` 跳过工作树扫描。当前及收据检出提交的生产输入差异、`git show` 和两次 `git archive`
仍核验，`live` 固定根实盘检查显式报告 `not_run`。`verify-regressions.py` 在非 Windows 自动
给每个子核验加该标志。Python 3.14.4、git 2.53.0。

```bash
cd /mnt/d/project/Xiao/Xiao
receipt=docs/DevDocs/assets/23c/entry-20261215/r8-win-inventory
python3 -B "$receipt/verify.py" --skip-git-status
python3 -B "$receipt/verify-regressions.py"
python3 -B - "$receipt" <<'PY'
from pathlib import Path
from tempfile import TemporaryDirectory
import py_compile
import sys

root = Path(sys.argv[1])
with TemporaryDirectory(prefix="r8-win-fix17-pycompile-") as cache:
    for name in ("probe.py", "prepare.py", "verify.py", "verify-regressions.py"):
        py_compile.compile(str(root / name), cfile=str(Path(cache) / (name + "c")), doraise=True)
PY
```

## 4. 门禁与日志归一

```powershell
cd D:/project/Xiao/Xiao
$assets = 'docs/DevDocs/assets/23c/entry-20261215/r8-win-inventory'
bun run check:docs
bun run check:usedocs
bun run check:layout
git -c core.safecrlf=false diff --check
git rev-parse HEAD
git status --short
$syntax = @'
from pathlib import Path
from tempfile import TemporaryDirectory
import py_compile
import sys

root = Path(sys.argv[1])
with TemporaryDirectory(prefix="r8-win-fix17-pycompile-", dir="D:/Temp") as cache:
    for name in ("probe.py", "prepare.py", "verify.py", "verify-regressions.py"):
        py_compile.compile(str(root / name), cfile=str(Path(cache) / (name + "c")), doraise=True)
'@
$syntax | python -B - $assets
if ($LASTEXITCODE -ne 0) { throw "py_compile exited $LASTEXITCODE" }
```

两平台的语法检查均将字节码写入临时目录并自动清理。离线核验在收据目录中读取文件并重用同一份字节
进行摘要和内容检查。格式 1 收据的 FIX16 和 FIX17 日志分别与 `a0a101b4` 和 `497c232c` 的 Git 原件逐字节比对。
格式 1 的历史脚本使用 Git 原件，说明文档与回归脚本使用核验器内固定的摘要。格式 2 的脚本字节及摘要
与可信检出逐项比对。收据中的 `verify.py` 副本与实际运行的核验器比对。请从包含 FIX19 的可信检出运行核验器。
FIX19 的回归结果由脚本输出，预期为 `76 cases met their expected results`。其中 C67 在隔离 LF 检出中
分别修改 `prepare.py`、`verify-regressions.py`，核验一致的模拟格式 2 收据，并拒绝脚本或摘要不一致的
收据以及格式 1 改写。以下链接是 FIX17 的 58 项归档结果。
[Windows 核验](verify-fix17-windows.log) · [WSL 核验](verify-fix17-wsl.log) ·
[Windows 回归](verify-fix17-regressions-windows.log) · [WSL 回归](verify-fix17-regressions-wsl.log) ·
[语法与门禁](verify-fix17-gates.log)
