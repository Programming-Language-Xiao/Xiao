# 23C-R8-WIN-BYTES 命令与核验

## Windows 实际运行

在包含 FIX27 的可信工作树根目录执行。`prepare.py` 和 `probe.py` 要求 HEAD 为 `6a03dfda`，本批脚本最早随证据提交 `ba08eea7` 入库。下面在 D 盘的隔离克隆检出固定源码，在原相对路径写入脚本字节，并验证所选版本的辅助索引。默认取可信工作树的 FIX27 脚本。将 `$scriptSource` 设为 `ba08eea7` 可经 `git show` 提取归档时的脚本并用同版本核验器验证。克隆内使用 `codex/23a-ollvm-probe` 分支名，供采集收据记录。

~~~powershell
$repo = (Get-Location).Path
$assets = 'docs/DevDocs/assets/23c/entry-20261215/r8-win-bytes'
$suffix = [Guid]::NewGuid().ToString('N').Substring(0, 8)
$checkout = "D:/Temp/xiao-r8-bytes-checkout-$suffix"
$run = "D:/Temp/xiao-r8-win-bytes-$suffix"
$capture = "D:/Temp/xiao-r8-bytes-receipt-$suffix"
$scriptSource = 'worktree'  # Use 'ba08eea7' to reproduce with the archived scripts.

git clone --shared --no-checkout -- $repo $checkout
if ($LASTEXITCODE -ne 0) { throw "git clone exited $LASTEXITCODE" }
git -C $checkout -c core.autocrlf=false -c core.eol=lf switch -C codex/23a-ollvm-probe 6a03dfda744bb80205af922130cb3cdec94069c3
if ($LASTEXITCODE -ne 0) { throw "git switch exited $LASTEXITCODE" }

$exportScripts = @'
from pathlib import Path
import hashlib
import json
import subprocess
import sys

repo, checkout = map(Path, sys.argv[1:3])
assets, source = sys.argv[3:5]

def read_bundle(name):
    path = f"{assets}/{name}"
    if source == "worktree":
        return (repo / path).read_bytes()
    return subprocess.check_output(["git", "-C", str(repo), "show", f"{source}:{path}"])

index = json.loads(read_bundle("summary.json"))["supporting_artifacts"]
destination = checkout / assets
destination.mkdir(parents=True)
for name in (".gitattributes", "prepare.py", "probe.py", "request-id.ts", "verify.py", "verify-regressions.py"):
    data = read_bundle(name)
    if hashlib.sha256(data).hexdigest() != index[name]:
        raise RuntimeError(f"script SHA-256 differs: {name}")
    (destination / name).write_bytes(data)
'@
$exportScripts | python -B - $repo $checkout $assets $scriptSource
if ($LASTEXITCODE -ne 0) { throw "script export exited $LASTEXITCODE" }
~~~

用新随机后缀创建的隔离 run 和空 receipt 执行实际采集。probe 清除 run，收据保存在克隆之外。

~~~powershell
Push-Location -LiteralPath $checkout
try {
    [void](New-Item -ItemType Directory -Path $capture -ErrorAction Stop)
    python -B "$assets/prepare.py" --run-dir $run
    if ($LASTEXITCODE -ne 0) { throw "prepare.py exited $LASTEXITCODE" }
    python -B "$assets/probe.py" --run-dir $run --receipt $capture
    if ($LASTEXITCODE -ne 0) { throw "probe.py exited $LASTEXITCODE" }
    python -B "$assets/verify.py" --receipt $capture --raw-capture
    if ($LASTEXITCODE -ne 0) { throw "verify.py exited $LASTEXITCODE" }
} finally {
    Pop-Location
}
~~~

原始归档的 Cargo exit 0，859.891 s。probe 四次实际 CLI 的输出如下。

~~~text
bytes-exact: exit 0 in 48.078 s
bytes-exact-hit: exit 0 in 31.375 s
bytes-over: exit 2 in 22.797 s
bytes-over-locked: exit 2 in 23.11 s
~~~

实际 CLI、cwd 和环境逐项保存于 summary。预加载脚本绑定实际 build 请求 ID，`XIAO_CORE_PATH` 指向隔离候选。工具版本、clang 编译/链接探针、rustc native-static-libs 预热的完整命令、cwd、stdout/stderr 和耗时也记录在 summary。 [命令收据](summary.json)

~~~text
bun --preload <repo>/docs/DevDocs/assets/23c/entry-20261215/r8-win-bytes/request-id.ts <repo>/cli/ts/src/main.ts build sub-iterator.xiao -o sub-iterator -O0 -sub --obf-seed 1 --json
~~~

## Windows 核验入口

~~~powershell
python -B docs/DevDocs/assets/23c/entry-20261215/r8-win-bytes/verify.py
python -B docs/DevDocs/assets/23c/entry-20261215/r8-win-bytes/verify-regressions.py
python -B docs/DevDocs/assets/23c/entry-20261215/r8-win-bytes/verify.py --receipt docs/DevDocs/assets/23c/entry-20261215/r8-win-inventory
python -B docs/DevDocs/assets/23c/entry-20261215/r8-win-bytes/verify.py --receipt docs/DevDocs/assets/23c/entry-20261215/r8-win-roots
~~~

上节在同一隔离检出执行 `verify.py --receipt $capture --raw-capture`。原始采集模式使用四份采集支持文件及 32 个采集产物，另含 `summary.json`。它与归档模式共用内容和状态断言。归档模式增加文档、核验脚本与门禁。发布摘要从 `ba08eea7` 取采集时脚本摘要核对，收据中的修复版脚本另与可信检出逐字节比对。

Windows live 成功输出包含 `"status": "ok"`、`"fixed_files_hashed": 665`、`"materials_hashed": 95` 和 `"cleanup_verified": true`。原始收据、回归副本和 pyc 放在 D 盘临时路径，归档完成后清除。

Windows 发布核验、旧库存格式 1 和 roots 格式 2 核验均 exit 0。Windows 与 WSL 回归各 exit 0，其摘要如下。完整 checks 名称由脚本在终端输出。C80 用 `--raw-capture` 核验临时副本，其中将外层耗时改为 0.001 s、保留 `14m 14s` 完成行的反例须退出 1。C81 对照中，同一完成行的 885.002 s、889.891 s、900.000 s 和 2,400.000 s 外层耗时均通过，2,400.001 s 和 852.998 s 均退出 1。原 C80 的超时反例使用 2,401 s。C82 模拟子进程成功退出，准备脚本在 2,400.000 s 写入构建记录，在 2,400.0004 s 拒绝并清理。raw 副本的构建耗时改为 2,400.0004 s 后退出 1。

~~~json
{"status":"ok","cases":126,"temporary_removed":true}
~~~

## WSL 可移植核验

~~~powershell
wsl -d Ubuntu-26.04 -- python3 -B /mnt/d/project/Xiao/Xiao/docs/DevDocs/assets/23c/entry-20261215/r8-win-bytes/verify.py --skip-git-status
wsl -d Ubuntu-26.04 -- python3 -B /mnt/d/project/Xiao/Xiao/docs/DevDocs/assets/23c/entry-20261215/r8-win-bytes/verify-regressions.py
~~~

WSL 主机使用 Python 3.14.4。离线检查输出 `"status": "ok"`，Windows live 输出 not_run。Windows 工作区全检单独通过，WSL 的 Git 工作区扫描曾触发 180 s 超时，因此以上 WSL 命令显式跳过该项。WSL 启动器产生的 localhost 代理提示与 verifier JSON 分别显示于终端，没有混入采集证据。

## 仓库门禁

~~~powershell
$assets = 'docs/DevDocs/assets/23c/entry-20261215/r8-win-bytes'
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
~~~

逐文件空白检查与 `/dev/null` 比较。Git for Windows 实测 42 份文件各 exit 1，stdout/stderr 均为空，附加尾随空格的对照 exit 3 并产生诊断。`validation.json` 更正该项的命令和退出值。普通 `git diff --check` 仍为 exit 0。本批全部 Python 文件调用 `py_compile.compile`，将 `cfile` 放在临时目录。Windows 和 WSL 各编译一次，临时目录随后清除。 [门禁收据](validation.json)

核验脚本和门禁通过终端输出结果，README、commands.md 逐字节比对可信检出，归档支持文件均列入 summary 索引。
