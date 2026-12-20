# 23C-R8-WIN-ROOTS 复现命令

从包含 FIX22 的可信检出或工作树的仓库根执行。`prepare.py` 校验 HEAD `b844d8e0f9b5cd6e4601e0c20acc0813c02d4519` 的生产输入，并按 Git blob 绑定复用 [Windows 库存探针](../r8-win-inventory/probe.py) 的工具链预热、进程采样、库存与身份读取逻辑。

```powershell
$assets = 'docs/DevDocs/assets/23c/entry-20261215/r8-win-roots'
$suffix = [Guid]::NewGuid().ToString('N').Substring(0, 8)
$run = "D:/Temp/xiao-r8-win-roots-$suffix"
$capture = "D:/Temp/r8-win-roots-receipt-$suffix"
python -B "$assets/prepare.py" --run-dir $run
if ($LASTEXITCODE -ne 0) { throw "prepare.py exit $LASTEXITCODE" }
[void](New-Item -ItemType Directory -Path $capture -ErrorAction Stop)
python -B "$assets/probe.py" --run-dir $run --receipt $capture
if ($LASTEXITCODE -ne 0) { throw "probe.py exit $LASTEXITCODE" }
python -B "$assets/verify.py" --receipt $capture --raw-capture
if ($LASTEXITCODE -ne 0) { throw "verify.py exit $LASTEXITCODE" }
```

`prepare.py` 执行 `git -c core.autocrlf=false -c core.eol=lf archive --format=tar b844d8e0f9b5cd6e4601e0c20acc0813c02d4519 -- .cargo/config.toml core/rust stdlib`。在同一个隔离快照里依次生成 64 和 65 根候选清单，经 `vcvars64.bat` 串行运行 `cargo +1.96.0-x86_64-pc-windows-msvc build --locked --offline --manifest-path core/rust/Cargo.toml -p xiao-driver --bin xiao-core -j 2`。`CARGO_PROFILE_DEV_OPT_LEVEL=1`，`CARGO_TARGET_DIR=$run/target`。每次 `cargo` 成功后把 core 复制到其独立的 `cores/roots-64` 或 `cores/roots-65` 子目录。 [64 根构建脚本](build-command-64.txt) · [65 根构建脚本](build-command-65.txt)

`probe.py` 预热固定的 LLVM 工具、clang 编译链接和 rustc native-static-libs 探测。`llvm-as`、`llc` 和 `opt` 的版本号位于多行输出中，库存探针从全部输出提取版本，另外保留首行。探针使用 `$run/cli`、隔离 `XIAO_HOME`、`TEMP/TMP=$run/tmp`、固定 Runtime/LLVM 路径和 Bun CLI。真实进程的参数等价于以下命令，清单切换通过 `XIAO_CORE_PATH` 完成。

```text
bun --preload docs/DevDocs/assets/23c/entry-20261215/r8-win-roots/request-id.ts cli/ts/src/main.ts build sub-iterator.xiao -o sub-iterator -O0 -sub --obf-seed 1 --json
```

`summary.json` 为每个用例记录完整的实际命令、预设请求 ID、环境、core 路径、耗时、工作集采样、退出结果和产物状态。`probe.py` 负责删除运行目录，保留独立的收据目录。新采集目录使用 `--raw-capture` 显式核验，此格式 2 阶段只有探针生成文件。发布归档还要求说明、门禁和对应摘要，说明与可信检出逐字节比对。归档候选 core 元数据、Cargo 日志、进程采样和预热记录与 `d10240ba` 核对。新采集即使复用已清理的历史运行目录，也按本次构建、身份及采样记录核验。完整发布收据须使用默认模式，传入 `--raw-capture` 会因文件集合不符被拒绝。

```powershell
python -B "$assets/verify.py"
python -B "$assets/verify-regressions.py"
python -B "$assets/verify.py" --receipt 'docs/DevDocs/assets/23c/entry-20261215/r8-win-inventory' --skip-git-status
```

Windows 上前两条命令验证归档收据和篡改副本。归档核验覆盖 3 个 CLI 用例、30 项产物和 8 项辅助文件，并确认 `offline.status=ok` 和 `live.status=ok`。第三条复用旧版库存核验器的格式 1/2 规则，归档库存格式 1 的实测输出为 `cases=6`、`offline.status=ok`、`live.status=ok`。`--skip-git-status` 仍检查提交与生产输入绑定。

```bash
cd /mnt/d/project/Xiao/Xiao
assets=docs/DevDocs/assets/23c/entry-20261215/r8-win-roots
python3 -B "$assets/verify.py" --skip-git-status
TMPDIR=/mnt/d/Temp python3 -B "$assets/verify-regressions.py"
```

WSL Ubuntu-26.04 使用 `--skip-git-status` 跳过 9p 工作树状态扫描，检查固定提交、归档和离线收据，输出 `offline.status=ok`、`live.status=not_run`。回归脚本在 WSL 调用同一选项。格式 2 收据中的脚本副本须与运行核验器的可信检出逐字节相同。FIX22 回归共 63 项，退出值由脚本逐项输出。可在成功的独立新采集后传 `--receipt <采集目录>` 重放原始采集模式的对照。

```powershell
bun run check:docs
bun run check:usedocs
bun run check:layout
git diff --check
git status --short
$syntax = @'
from pathlib import Path
from tempfile import TemporaryDirectory
import py_compile
import sys

root = Path(sys.argv[1])
with TemporaryDirectory(prefix='xiao-r8-roots-pycompile-', dir='D:/Temp') as cache:
    for name in ('prepare.py', 'probe.py', 'verify.py', 'verify-regressions.py'):
        py_compile.compile(str(root / name), cfile=str(Path(cache) / (name + 'c')), doraise=True)
'@
$syntax | python -B - $assets
```

对尚未跟踪的证据文件另逐一运行 `git -c core.safecrlf=false diff --no-index --check -- NUL <file>`，接受表示文件新增的退出 1，并要求 stdout/stderr 都为空。`py_compile` 将字节码写入临时目录并在退出时删除。门禁原始输出、退出值与 Git 状态由收据索引绑定。 [门禁记录](validation.json)
