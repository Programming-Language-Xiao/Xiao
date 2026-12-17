# 复现命令

在仓库根目录按 Windows、WSL 顺序执行。复现输出写到新的临时目录。旧探针与二进制基线沿用
`r8-bounds` 所用版本。

```powershell
$source = '87bbf683a1b3c31bed6d058ca668ba03e7d21a94'
git -c core.safecrlf=false diff --quiet $source -- .cargo/config.toml core/rust cli package.json bun.lock tsconfig.json docs/DevDocs/assets/23b/entry-20261213/probe-cli.py docs/DevDocs/assets/23c/entry-20261215/r8-bounds/probe-cli.py docs/DevDocs/assets/23c/entry-20261214/semantics/sources/sub-iterator.xiao
if ($LASTEXITCODE -ne 0) { throw 'Compiler or probe inputs differ from the requested source' }
$r8Run = Join-Path $env:TEMP "xiao-r8-reproduce-$([guid]::NewGuid())"
New-Item -ItemType Directory -Path $r8Run | Out-Null
$env:CARGO_TARGET_DIR = 'D:/Temp/23c6-build/target-win'
$env:CARGO_PROFILE_DEV_OPT_LEVEL = '1'
$env:CARGO_BUILD_JOBS = '2'
$env:PYTHONDONTWRITEBYTECODE = '1'
$assets = 'docs/DevDocs/assets/23c/entry-20261215'
$manifests = 'core/rust/crates/xiao-codegen-llvm/src/obfuscation'
cargo build --locked --offline --manifest-path core/rust/Cargo.toml -p xiao-driver --bin xiao-core -j 2 *> "$r8Run/windows-core-build.log"
if ($LASTEXITCODE -ne 0) { throw 'Core build failed' }
Get-FileHash -Algorithm SHA256 "$env:CARGO_TARGET_DIR/debug/xiao-core.exe"
python "$assets/r8-bounds/probe-cli.py" --core "$env:CARGO_TARGET_DIR/debug/xiao-core.exe" --baseline-core D:/Temp/23c6-build/xiao-core.exe --runtime D:/Temp/23c2b-fixture-windows/xiao_runtime.lib --manifest "$manifests/windows.json" --receipt "$r8Run/windows-cli"
```

WSL Ubuntu-26.04 使用既有 root 工具路径。共享源码的 Git 对照在 Windows 侧执行。

```bash
set -eu
cd /mnt/d/project/Xiao/Xiao
r8_run=$(mktemp -d)
export PATH=/root/23b2-tools/bun-linux-x64:/root/.cargo/bin:$PATH
export CARGO_TARGET_DIR=/root/23c6-build/target CARGO_PROFILE_DEV_OPT_LEVEL=1 CARGO_BUILD_JOBS=2 PYTHONDONTWRITEBYTECODE=1
assets=docs/DevDocs/assets/23c/entry-20261215
manifests=core/rust/crates/xiao-codegen-llvm/src/obfuscation
cargo build --locked --offline --manifest-path core/rust/Cargo.toml -p xiao-driver --bin xiao-core -j 2 > "$r8_run/wsl-core-build.log" 2>&1
sha256sum "$CARGO_TARGET_DIR/debug/xiao-core"
python3 "$assets/r8-bounds/probe-cli.py" --core "$CARGO_TARGET_DIR/debug/xiao-core" --baseline-core /root/23c6-build/xiao-core --runtime /root/23c2b-fixture-linux/libxiao_runtime.a --manifest "$manifests/linux.json" --receipt "$r8_run/wsl-cli"
```

原始 `build` argv、工具覆盖和耗时保存在各平台 `summary.json`。在本批证据目录运行
`python verify.py` 核验归档，在对应 WSL SDK 上用 `python3 verify.py --wsl-sdk` 另读实际文件。
语法检查用 `py_compile.compile(..., cfile=..., doraise=True)` 编译旧探针和本批核验脚本，
字节码写入自动清理的临时目录。Windows 执行 `bun run check:docs`、`bun run check:usedocs`、
`bun run check:layout` 和 `git -c core.safecrlf=false diff --check`。
