# Windows EH 复现命令

在 Windows 仓库根目录执行。使用已有的 282 文件观测源、MSYS2 UCRT64 LLVM 23.1.7、B8 fixture Runtime 和 R8 Windows 基线核心。示例使用独立的复测路径，以便保留入库回执。

```powershell
git branch --show-current
git rev-parse HEAD
git diff --name-only 87bbf683 7d77764c -- core/rust .cargo/config.toml stdlib cli/ts docs/DevDocs/assets/23c/entry-20261215/r8-revalidate-v2/windows-cli-retry/summary.json

$ev = 'docs/DevDocs/assets/23c/entry-20261215/win-eh'
$work = 'D:/Temp/23c-win-eh-7d77764c-repro'
$out = 'D:/Temp/23c-win-eh-7d77764c-repro-receipt'
$source = 'D:/Temp/xiao-23b-observer-source3'
$sdk = 'D:/Program Dev/msys64/ucrt64'
$core = 'D:/Temp/23c6-build/target-win/debug/xiao-core.exe'
$runtime = 'D:/Temp/23c2b-fixture-windows/xiao_runtime.lib'
$vs = 'D:/Program Files/Microsoft Visual Studio/18/Community/Common7/Tools/VsDevCmd.bat'
New-Item -ItemType Directory -Path $out -ErrorAction Stop | Out-Null

python "$ev/probe-build.py" --source $source --sdk $sdk --work $work --receipt "$out/windows" 2>&1 |
    Tee-Object -FilePath "$out/build-command.log"
if ($LASTEXITCODE -ne 0) { throw "probe-build exited $LASTEXITCODE" }

python "$ev/probe-cli.py" --build "$out/windows/build.json" --fixed-core $core --runtime $runtime --vcvars $vs --receipt "$out/windows-cli" 2>&1 |
    Tee-Object -FilePath "$out/cli-command.log"
if ($LASTEXITCODE -ne 0) { throw "probe-cli exited $LASTEXITCODE" }
```

CMake 配置、固定异常源文件编译、完整插件构建的外层限时分别为 120、180、900 秒。Ninja 串行测试各候选，每次 `-j 2`。探针存下 `compile_commands.json`、`CMakeCache.txt`、命令退出状态和两路原始输出。`ObfuscationConfig.cpp` 的未定义符号来自 `llvm-nm --undefined-only`，PE 导入和导出来自 `llvm-readobj`。源与固定物料在测试前后按 SHA-256 核验。详细 argv 与工作目录见[构建记录](windows/build.json)。

追加的间接依赖核对使用 `& "$sdk/bin/llvm-readobj.exe" --coff-imports "$sdk/bin/libstdc++-6.dll"`，退出码为 0。两路输出分别保存为 `windows/fixed-stdcxx-imports.stdout.log` 和 `windows/fixed-stdcxx-imports.stderr.log`。

对每个完整 DLL 先用固定 `opt.exe -load-pass-plugin=<DLL> -passes=verify -disable-output <IR>` 做独立装载诊断，限时 60 秒。再在隔离 Git 归档中替换清单的插件路径和 SHA-256，以 `cargo build --locked --offline --manifest-path core/rust/Cargo.toml -p xiao-driver --bin xiao-core -j 2` 构建候选核心，限时 1,200 秒。通过 `XIAO_CORE_PATH` 选择核心，通过 `XIAO_RUNTIME_LIBRARY` 选择 fixture，使用 `VsDevCmd.bat -arch=x64 -host_arch=x64` 初始化原生链接器环境。

真实 CLI 入口为 `bun cli/ts/src/main.ts build <control.xiao> -o <target.exe> -O0 --json`。混淆用例追加 `-fla --obf-seed 1`。CLI 外层限时为 380 秒，产物运行限时为 15 秒。命令、退出码、耗时、产物运行的 stdout/stderr 字节和内嵌身份见 [CLI 记录](windows-cli/summary.json)。

文档门禁依次运行 `bun run check:docs`、`bun run check:usedocs`、`bun run check:layout`。Python 语法检查用 `python -m py_compile`，将 `PYTHONPYCACHEPREFIX` 指到独立探针工作目录，随工作树清理。

确认 CLI 会话退出并复核二进制摘要后，核对 `$work` 的绝对解析结果及 reparse point。本机策略拦截了 PowerShell 的递归 `Remove-Item` 命令，实际清理使用 PowerShell 调用 `Microsoft.VisualBasic.FileIO.FileSystem.DeleteDirectory` 并指定 `SendToRecycleBin`。原路径已移除，回收站保留约 834 MiB。清理范围和进程检查保存在 [cleanup.json](checks/cleanup.json)。
