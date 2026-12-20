# 复现命令

在 `codex/23a-ollvm-probe` 分支使用包含 FIX16 的检出或工作树，从仓库根目录执行。
`d9ef20cb` 提供归档收据和初版脚本，复跑时使用 FIX16 的四份脚本。`23fb94a5` 固定生产快照，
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

探针先以防超时预热固定工具（`clang`/`llvm-as`/`llc`/`opt`/`lld-link`/`rustc` 及
clang 编译链接、rustc native-static-libs 探测），随后用真实 Bun CLI
`bun cli/ts/src/main.ts build sub-iterator.xiao -o sub-iterator -O0 -sub --obf-seed 1 --json`
依次运行 `baseline-miss`、`baseline-hit`、`inventory-entries`、`inventory-depth`、
`inventory-bytes`、`entries-depth-admit`。环境覆盖固定为
`XIAO_CORE_PATH=$run/target/debug/xiao-core.exe`、
`XIAO_RUNTIME_LIBRARY=D:/Temp/23c2b-fixture-windows/xiao_runtime.lib`、
`XIAO_CLANG`/`XIAO_LLVM_AS`/`XIAO_LLC`/`XIAO_OPT` 取 `windows.json` 固定路径、
`XIAO_HOME` 位于隔离工作目录，`TEMP`/`TMP` 指向 `$run/tmp`。探针要求 `$capture` 是运行根以外的空目录。
探针负责清理传入的隔离运行根，包括预检失败。进入用例记录阶段后，探针还写出 `cleanup.json`。
新收据采用格式 2，记录实际 `checkout_head`、每例 CLI 请求 ID 和进程数量，并复制及索引四份执行脚本。
既有回执目录请直接传给 `verify.py --receipt`。仓库内的格式 1 已归档收据可按下一节直接核验。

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
历史工作树清单摘要按原记录校验，当前清单可采用与固定 blob 等价的 LF 或 CRLF 字节。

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
tmp=$(mktemp -d)
python3 -B -c 'import py_compile,sys; [py_compile.compile(f, cfile=sys.argv[1]+"/"+f.replace("/","_")+".pyc", doraise=True) for f in sys.argv[2:]]' \
  "$tmp" "$receipt/probe.py" "$receipt/prepare.py" "$receipt/verify.py" "$receipt/verify-regressions.py"
rm -rf "$tmp"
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
# py_compile 通过 cfile 写入临时目录后删除，标准输出/错误为空
python -B -c 'import py_compile; [py_compile.compile(f, cfile="D:/Temp/xiao-pycheck.pyc", doraise=True) for f in ["docs/DevDocs/assets/23c/entry-20261215/r8-win-inventory/probe.py", "docs/DevDocs/assets/23c/entry-20261215/r8-win-inventory/prepare.py", "docs/DevDocs/assets/23c/entry-20261215/r8-win-inventory/verify.py", "docs/DevDocs/assets/23c/entry-20261215/r8-win-inventory/verify-regressions.py"]]'
```

本轮输出以 LF 归档。离线核验按收据索引逐文件检查，并用 `d9ef20cb` 的 Git 原件复核旧回归日志及对应的 CLI 回执。
[Windows 核验](verify-fix16-windows.log) · [WSL 核验](verify-fix16-wsl.log) ·
[Windows 回归](verify-fix16-regressions-windows.log) · [WSL 回归](verify-fix16-regressions-wsl.log) ·
[语法与门禁](verify-fix16-gates.log)
