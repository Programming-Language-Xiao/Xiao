# 复现命令

两平台串行执行。构建复用既有 Cargo target，`-j 2`，无额外 feature。`--receipt` 使用尚不存在的目录。
`windows-core-build.log` 与 `wsl-core-build.log` 是本批 HEAD `2de36230` 重建 core 时的日志，已记录 HEAD 与 core SHA-256。

Windows PowerShell，在仓库根目录执行。

```powershell
$env:CARGO_TARGET_DIR = 'D:/Temp/23c6-build/target-win'
$env:CARGO_PROFILE_DEV_OPT_LEVEL = '1'
$env:CARGO_BUILD_JOBS = '2'
$receipt = 'docs/DevDocs/assets/23c/entry-20261215/r8-cli-quota'
cargo build --locked --offline --manifest-path core/rust/Cargo.toml -p xiao-driver --bin xiao-core -j 2 *> "$receipt/windows-core-build.log"
python "$receipt/probe.py" --core "$env:CARGO_TARGET_DIR/debug/xiao-core.exe" --runtime D:/Temp/23c2b-fixture-windows/xiao_runtime.lib --manifest core/rust/crates/xiao-codegen-llvm/src/obfuscation/windows.json --small-leaf els.lib --large-leaf libcmt.lib --receipt "$receipt/windows"
```

WSL Ubuntu-26.04，在仓库根目录执行。

```bash
export PATH=/root/23b2-tools/bun-linux-x64:/root/.cargo/bin:$PATH
export CARGO_TARGET_DIR=/root/23c6-build/target CARGO_PROFILE_DEV_OPT_LEVEL=1 CARGO_BUILD_JOBS=2
receipt=docs/DevDocs/assets/23c/entry-20261215/r8-cli-quota
cargo build --locked --offline --manifest-path core/rust/Cargo.toml -p xiao-driver --bin xiao-core -j 2 > "$receipt/wsl-core-build.log" 2>&1
python3 "$receipt/probe.py" --core "$CARGO_TARGET_DIR/debug/xiao-core" --runtime /root/23c2b-fixture-linux/libxiao_runtime.a --manifest core/rust/crates/xiao-codegen-llvm/src/obfuscation/linux.json --small-leaf libdl.a --large-leaf libc.a --receipt "$receipt/wsl"
```

语法检查将 `PYTHONPYCACHEPREFIX` 设在临时目录后运行 `python -m py_compile`，覆盖 `probe.py` 与 `verify.py`，
输出分别记入 `python-syntax-windows.log` 与 `python-syntax-wsl.log`。Windows 另用 `cmd /c` 保留 UTF-8 原文输出，
执行 `bun run check:docs`、`bun run check:usedocs`、`bun run check:layout` 与
`git -c core.safecrlf=false diff --check`，日志分别为 `check-docs.log`、`check-usedocs.log`、`check-layout.log`、
`diff-check.log`；`git rev-parse HEAD` 与 `git status --short` 记入 `git-head.log`、`git-status.log`。

收据核验在 Windows 与 WSL 各执行一次，输出记入 `verify-windows.log`、`verify-wsl.log`：

```powershell
python "$receipt/verify.py" > "$receipt/verify-windows.log"
```

```bash
python3 "$receipt/verify.py" > "$receipt/verify-wsl.log"
```
