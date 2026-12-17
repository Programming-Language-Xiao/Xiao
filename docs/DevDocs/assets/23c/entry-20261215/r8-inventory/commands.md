# 复现命令

以下为本次实际执行命令。复现时建议把收据写到临时目录再与归档比较，勿覆盖已归档日志；探针支持
`--receipt <dir>`，不指定时写入脚本所在目录。所有命令在仓库根目录 `D:/project/Xiao/Xiao` 或其 WSL
路径 `/mnt/d/project/Xiao/Xiao` 下执行。

## 探针（WSL Ubuntu-26.04）

实际执行（收据直接写入本目录）：

```bash
wsl -d Ubuntu-26.04 -- bash -c 'python3 /mnt/d/project/Xiao/Xiao/docs/DevDocs/assets/23c/entry-20261215/r8-inventory/probe.py'
```

复现到隔离收据目录：

```bash
MSYS_NO_PATHCONV=1 wsl -d Ubuntu-26.04 -- bash -c \
  'python3 /mnt/d/project/Xiao/Xiao/docs/DevDocs/assets/23c/entry-20261215/r8-inventory/probe.py --receipt /root/r8-inventory-repro'
```

探针内部执行的候选 core 构建命令（工作目录为临时快照 `/root/xiao-r8-inventory-aarnolvi/xiao`）：

```text
cargo build --locked --offline --manifest-path /root/xiao-r8-inventory-aarnolvi/xiao/core/rust/Cargo.toml -p xiao-driver --bin xiao-core -j 2
```

环境：`CARGO_PROFILE_DEV_OPT_LEVEL=1`、`CARGO_BUILD_JOBS=2`、`CARGO_TARGET_DIR=/root/23c6-build/target`，
`PATH` 前置 `/root/.cargo/bin` 与 `/root/23b2-tools/bun-linux-x64`。探针末尾删除临时工作树并写
`cleanup.json`。

实际 CLI 形态（探针内每个用例调用一次）：

```text
/root/23b2-tools/bun-linux-x64/bun /mnt/d/project/Xiao/Xiao/cli/ts/src/main.ts build <cli>/sub-iterator.xiao -o <cli>/sub-iterator -O0 -sub --obf-seed 1 --json
```

环境覆盖：`XIAO_CORE_PATH=<快照构建的候选 core>`、`XIAO_RUNTIME_LIBRARY=/root/23c2b-fixture-linux/libxiao_runtime.a`、
`XIAO_CLANG`/`XIAO_LLVM_AS`/`XIAO_LLC`/`XIAO_OPT` 取固定清单路径、`XIAO_HOME=<临时 home>`、`NO_COLOR=1`。
三个拒绝夹具依次为：夹具根内 20,001 个扁平空文件；17 层嵌套目录 `d01/…/d17`；
`sparse-2gib.bin`（`ftruncate` 至 2 GiB + 1 B，稀疏，元数据长度快速拒绝）；基线为空的夹具根。

## 语法检查

Windows（Git Bash 下用 D 盘缓存前缀，避免向 C 盘写缓存）：

```bash
PYTHONPYCACHEPREFIX=D:/Temp/r8inv-pycache-win python -m py_compile \
  docs/DevDocs/assets/23c/entry-20261215/r8-inventory/probe.py \
  docs/DevDocs/assets/23c/entry-20261215/r8-inventory/verify.py \
  > docs/DevDocs/assets/23c/entry-20261215/r8-inventory/python-syntax-windows.log 2>&1
```

WSL（Git Bash 调用时需禁用路径转换）：

```bash
MSYS_NO_PATHCONV=1 wsl -d Ubuntu-26.04 -- bash -c \
  'PYTHONPYCACHEPREFIX=/root/23c-r8inv-pycache python3 -m py_compile \
   /mnt/d/project/Xiao/Xiao/docs/DevDocs/assets/23c/entry-20261215/r8-inventory/probe.py \
   /mnt/d/project/Xiao/Xiao/docs/DevDocs/assets/23c/entry-20261215/r8-inventory/verify.py' \
  > docs/DevDocs/assets/23c/entry-20261215/r8-inventory/python-syntax-wsl.log 2>&1
```

## Windows 文档门禁与 Git 检查

```bash
pwsh -NoProfile -Command 'bun run check:docs' \
  > docs/DevDocs/assets/23c/entry-20261215/r8-inventory/check-docs.log 2>&1
pwsh -NoProfile -Command 'bun run check:usedocs' \
  > docs/DevDocs/assets/23c/entry-20261215/r8-inventory/check-usedocs.log 2>&1
pwsh -NoProfile -Command 'bun run check:layout' \
  > docs/DevDocs/assets/23c/entry-20261215/r8-inventory/check-layout.log 2>&1
git -c core.safecrlf=false diff --check \
  > docs/DevDocs/assets/23c/entry-20261215/r8-inventory/diff-check.log 2>&1
git rev-parse HEAD > docs/DevDocs/assets/23c/entry-20261215/r8-inventory/git-head.log
git status --short > docs/DevDocs/assets/23c/entry-20261215/r8-inventory/git-status.log
```

四条门禁均退出 0；`diff-check.log` 为空，`git-head.log` 为
`75a65a71c3036551084cb21d97235655bc19ec03`，`git-status.log` 仅列既存 `.codex-tmp/` 与本目录。

## 收据核验

Windows（含 HEAD、已跟踪文件清洁、旧证据未改）：

```powershell
python docs/DevDocs/assets/23c/entry-20261215/r8-inventory/verify.py |
  Tee-Object -FilePath docs/DevDocs/assets/23c/entry-20261215/r8-inventory/verify-windows.log
```

WSL（`/mnt/d` 上 `git status` 较慢，使用 `--skip-git-status`，仍核验 HEAD 以外全部逻辑与证据文件）：

```bash
wsl -d Ubuntu-26.04 -- bash -c \
  'python3 /mnt/d/project/Xiao/Xiao/docs/DevDocs/assets/23c/entry-20261215/r8-inventory/verify.py --skip-git-status' \
  > docs/DevDocs/assets/23c/entry-20261215/r8-inventory/verify-wsl.log
```
