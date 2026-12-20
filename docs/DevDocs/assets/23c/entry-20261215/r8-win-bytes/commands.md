# 23C-R8-WIN-BYTES 命令与核验

## Windows 实际运行

在仓库根目录的 PowerShell 中执行。run 名须符合脚本的 D 盘路径约束，receipt 为已创建的空目录。本次有效运行已经完成，run 由 probe 清除。

~~~powershell
python -B docs/DevDocs/assets/23c/entry-20261215/r8-win-bytes/prepare.py --run-dir D:/Temp/xiao-r8-win-bytes-23c80001
python -B docs/DevDocs/assets/23c/entry-20261215/r8-win-bytes/probe.py --run-dir D:/Temp/xiao-r8-win-bytes-23c80001 --receipt D:/Temp/xiao-r8-bytes-final-receipt-23c80001
~~~

prepare 的 Cargo exit 0，859.891 s。probe 四次实际 CLI 的输出如下。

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

原始采集模式使用固定四个采集脚本及 32 个采集文件，另含 summary.json。它与归档模式共用内容和状态断言。归档模式增加文档、核验脚本与门禁，并核对原始采集摘要。

~~~powershell
python -B docs/DevDocs/assets/23c/entry-20261215/r8-win-bytes/verify.py --receipt D:/Temp/xiao-r8-bytes-final-receipt-23c80001 --raw-capture
~~~

Windows live 成功输出包含 `"status": "ok"`、`"fixed_files_hashed": 665`、`"materials_hashed": 95` 和 `"cleanup_verified": true`。原始收据、回归副本和 pyc 放在 D 盘临时路径，归档完成后清除。

Windows 发布核验、旧库存格式 1 和 roots 格式 2 核验均 exit 0。Windows 与 WSL 回归各 exit 0，其摘要如下。完整 checks 名称由脚本在终端输出。

~~~json
{"status":"ok","cases":97,"temporary_removed":true}
~~~

## WSL 可移植核验

~~~powershell
wsl -d Ubuntu-26.04 -- python3 -B /mnt/d/project/Xiao/Xiao/docs/DevDocs/assets/23c/entry-20261215/r8-win-bytes/verify.py --skip-git-status
wsl -d Ubuntu-26.04 -- python3 -B /mnt/d/project/Xiao/Xiao/docs/DevDocs/assets/23c/entry-20261215/r8-win-bytes/verify-regressions.py
~~~

WSL 主机使用 Python 3.14.4。离线检查输出 `"status": "ok"`，Windows live 输出 not_run。Windows 工作区全检单独通过，WSL 的 Git 工作区扫描曾触发 180 s 超时，因此以上 WSL 命令显式跳过该项。WSL 启动器产生的 localhost 代理提示与 verifier JSON 分别显示于终端，没有混入采集证据。

## 仓库门禁

~~~powershell
bun run check:docs
bun run check:usedocs
bun run check:layout
git diff --check
~~~

每个新证据文件另执行 `git -c core.safecrlf=false diff --no-index --check -- /dev/null <file>`。本批全部 Python 文件调用 py_compile.compile，将 cfile 放在 D 盘临时目录。Windows 和 WSL 各编译一次，临时目录随后清除。门禁命令说明、实际 stdout/stderr 与 exit 记入 validation。 [门禁收据](validation.json)

核验脚本和门禁通过终端输出结果，README、commands.md 逐字节比对可信检出，归档支持文件均列入 summary 索引。
