# 复现命令

全部命令在仓库 `D:/project/Xiao/Xiao`（分支 `codex/23a-ollvm-probe`，HEAD
`23fb94a53fcea5f853c281175b1baee39d0b54e9`）执行。复现时请使用新的
`D:/Temp/xiao-r8-win-inventory-<8hex>` 临时目录，不要复用本批已清理的目录。

## 1. 隔离快照与候选 core 构建（Windows x64）

```powershell
$run = 'D:/Temp/xiao-r8-win-inventory-7bfb8d0c'   # 复现时替换为新目录
$env:PYTHONDONTWRITEBYTECODE = '1'
python -B docs/DevDocs/assets/23c/entry-20261215/r8-win-inventory/prepare.py --run-dir $run
```

`prepare.py` 用 `git -c core.autocrlf=false -c core.eol=lf archive --format=tar HEAD -- .cargo/config.toml core/rust stdlib`
生成 canonical LF 快照到 `$run/source`，只把 `$run/fixture` 前置到候选拷贝
`core/rust/crates/xiao-codegen-llvm/src/obfuscation/windows.json` 的顶层 `link_directories`，
校验快照逐文件与归档一致；随后经 `vcvars64.bat` 调用
`cargo +1.96.0-x86_64-pc-windows-msvc build --locked --offline --manifest-path core/rust/Cargo.toml -p xiao-driver --bin xiao-core -j 2`
（`CARGO_TARGET_DIR=$run/target` 隔离、`CARGO_PROFILE_DEV_OPT_LEVEL=1`、`CARGO_BUILD_JOBS=2`），
日志写入 `$run/windows-core-build.raw.log`，结果写入 `$run/build-result.json`。仓库内清单、产品代码、
限额和固定物料均不修改。

## 2. 实际 Bun CLI 用例

```powershell
$run = 'D:/Temp/xiao-r8-win-inventory-7bfb8d0c'
$receipt = 'docs/DevDocs/assets/23c/entry-20261215/r8-win-inventory'
$env:PYTHONDONTWRITEBYTECODE = '1'
python -B "$receipt/probe.py" --run-dir $run --receipt $receipt
```

探针先以防超时预热固定工具（`clang`/`llvm-as`/`llc`/`opt`/`lld-link`/`rustc` 及
clang 编译链接、rustc native-static-libs 探测），随后用真实 Bun CLI
`bun cli/ts/src/main.ts build sub-iterator.xiao -o sub-iterator -O0 -sub --obf-seed 1 --json`
依次运行 `baseline-miss`、`baseline-hit`、`inventory-entries`、`inventory-depth`、
`inventory-bytes`、`entries-depth-admit`。环境覆盖固定为
`XIAO_CORE_PATH=$run/target/debug/xiao-core.exe`、
`XIAO_RUNTIME_LIBRARY=D:/Temp/23c2b-fixture-windows/xiao_runtime.lib`、
`XIAO_CLANG`/`XIAO_LLVM_AS`/`XIAO_LLC`/`XIAO_OPT` 取 `windows.json` 固定路径、
`XIAO_HOME` 位于隔离工作目录，`TEMP`/`TMP` 指向 `$run/tmp`。探针在正常或异常退出时删除
`$run` 并写入 `cleanup.json`。

注意：Windows Bun CLI 对 `-o sub-iterator` 原样写入 `sub-iterator`（不追加 `.exe`），产物是
PE32+ x86_64 可执行文件；旧证据 r8-revalidate-v2 的探针用 `-o ...candidate.exe`。本批按要求命令
使用 `-o sub-iterator`，记录与运行对象为工作目录下的 `sub-iterator`。

## 3. 离线/实盘核验与反例

```powershell
$receipt = 'docs/DevDocs/assets/23c/entry-20261215/r8-win-inventory'
python -B "$receipt/verify.py"
python -B "$receipt/verify-regressions.py"
```

`verify.py` 在 Windows 上重算 Git 归档/清单/固定根实际库存（668 节点、665 文件、955,074,140 B）、
95 个固定物料、Runtime 与 665 个固定文件 SHA-256，并确认临时运行目录已删除；在 WSL 上运行时，
这些 Windows 本机实盘检查显式报告 `live.status=not_run`，其余离线检查照常执行。

WSL Ubuntu-26.04（在 `/mnt/d/project/Xiao/Xiao`）执行离线核验与语法检查。实测 WSL 的
`git status`/`git diff` 在该 9p `/mnt/d` 工作树上超过 90 s 未返回，因此 WSL 使用
`--skip-git-status` 跳过工作树扫描；`git rev-parse`、`git show` 与两次 `git archive` 仍正常重算
（约 1–2 s），`live` 固定根实盘检查显式报告 `not_run`。`verify-regressions.py` 在非 Windows 自动
给每个子核验加该标志。Python 3.14.4、git 2.53.0。

```bash
cd /mnt/d/project/Xiao/Xiao
receipt=docs/DevDocs/assets/23c/entry-20261215/r8-win-inventory
python3 -B "$receipt/verify.py" --skip-git-status
python3 -B "$receipt/verify-regressions.py"
tmp=$(mktemp -d)
python3 -B -c 'import py_compile,sys; [py_compile.compile(f, cfile=sys.argv[1]+"/"+f.replace("/","_")+".pyc", doraise=True) for f in sys.argv[2:]]' \
  "$tmp" "$receipt/probe.py" "$receipt/prepare.py" "$receipt/verify.py" "$receipt/verify-regressions.py"
rm -rf "$tmp"
```

## 4. 门禁与日志归一

```powershell
cd D:/project/Xiao/Xiao
$assets = 'docs/DevDocs/assets/23c/entry-20261215/r8-win-inventory'
# 门禁输出经 Python 归一为 LF 写入 $assets/check-*.log、diff-check.log、git-head.log、git-status.log
bun run check:docs
bun run check:usedocs
bun run check:layout
git -c core.safecrlf=false diff --check
git rev-parse HEAD
git status --short
# py_compile 通过 cfile 写入临时目录后删除，标准输出/错误为空
python -B -c 'import py_compile; [py_compile.compile(f, cfile="D:/Temp/xiao-pycheck.pyc", doraise=True) for f in ["docs/DevDocs/assets/23c/entry-20261215/r8-win-inventory/probe.py", "docs/DevDocs/assets/23c/entry-20261215/r8-win-inventory/prepare.py", "docs/DevDocs/assets/23c/entry-20261215/r8-win-inventory/verify.py", "docs/DevDocs/assets/23c/entry-20261215/r8-win-inventory/verify-regressions.py"]]'
```

`verify.py` 与 `verify-regressions.py` 的标准输出分别由 Python 捕获并以 LF 写入
`verify-windows.log`、`verify-wsl.log`、`verify-regressions-windows.log`、
`verify-regressions-wsl.log`。所有用例日志（Windows 重定向的 CRLF）由探针归一为 LF；
`verify.py` 拒绝任何含 CR 的证据文件、任何 `__pycache__`、任何不小于 1 MiB 的文件以及任何未索引的产物。
