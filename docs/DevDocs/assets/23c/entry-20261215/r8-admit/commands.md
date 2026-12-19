# 复现命令

以下为本批（23C-R8-ADMIT）实际执行命令的等价形式。复现时建议把收据写到全新的空临时目录
`/root/r8-admit-receipt`，再只导入小于 1 MiB 的文件到证据目录，避免覆盖或污染已归档文件。
仓库根目录为 `D:/project/Xiao/Xiao`（WSL 路径 `/mnt/d/project/Xiao/Xiao`）。

## 探针（WSL Ubuntu-26.04，Linux x86_64）

探针要求 `--receipt` 是全新的空目录（或不存在），会在其中生成 summary、cleanup、
候选清单、构建日志、原始 CLI stdout/stderr、身份文件与过滤后的 strace 证据。

```bash
MSYS_NO_PATHCONV=1 wsl.exe -d Ubuntu-26.04 -u root -- bash -c '
  rm -rf /root/r8-admit-receipt /root/r8-admit-probe.log
  PYTHONDONTWRITEBYTECODE=1 python3 -u \
    /mnt/d/project/Xiao/Xiao/docs/DevDocs/assets/23c/entry-20261215/r8-admit/probe.py \
    --receipt /root/r8-admit-receipt \
    --checkout-git "/mnt/d/Program Dev/Git/ucrt64/bin/git.exe" \
    --strace /root/xiao-r8-admit-strace-93x/usr/bin/strace \
    --strace-lib /root/xiao-r8-admit-strace-93x/usr/lib/x86_64-linux-gnu
'
```

`--checkout-git` 让工作树干净性检查走宿主 `git.exe`（`wslpath -w` 把仓库路径转为 Windows 路径），
避免在 `/mnt/d` 上执行 WSL `git diff`/`git status` 的慢路径；快照归档、`git show` 与构建仍在 WSL。

本批固定 strace 6.19 是从 `strace_6.19+ds-0ubuntu5_amd64.deb` 与
`libunwind8_1.8.3-0ubuntu1_amd64.deb` 解包到 `/root/xiao-r8-admit-strace-93x` 后，通过
`/lib64/ld-linux-x86-64.so.2 --library-path /root/xiao-r8-admit-strace-93x/usr/lib/x86_64-linux-gnu`
调用（宿主 WSL 未安装 `/usr/bin/strace`）。本批在全部验证与证据导入完成后已清理该临时解包目录；
复现前需自行准备同版本 .deb 并用 `dpkg-deb -x <deb> /root/xiao-r8-admit-strace-93x` 解包重建。
`--checkout-git` 与 `--strace/--strace-lib` 均为探针可选参数，不传时回退 WSL `git` 与 `/usr/bin/strace`。
探针的 trace 参数为 `strace -f -qq -ttt -T -s 0 -y -o <单文件>`（合并全部线程/子进程），并在
`traced_files` 内按 PID 重组 `<unfinished ...>`/`<... resumed>` 拆分行后过滤与压缩。

探针内部动作：

1. 对 HEAD `c5f339ee352b0786019746f634f5d513a3866022` 执行
   `git archive --format=tar HEAD -- .cargo/config.toml core/rust stdlib`，解包到
   `/root/xiao-r8-admit-<rand>/xiao`。
2. 只修改快照副本的 `linux.json` 顶层 `link_directories`：
   - `linux-64.json`：`[fixture-00, /usr/lib/x86_64-linux-gnu, /usr/lib/gcc/x86_64-linux-gnu/15, fixture-01..fixture-61]`
   - `linux-65.json`：在上述 64 根末尾追加 `fixture-62`
     其他字段与全部固定物料摘要不变。
3. 候选 core 构建（复用既有共享 target，`CARGO_PROFILE_DEV_OPT_LEVEL=1`、`CARGO_BUILD_JOBS=2`）：

```text
cargo build --locked --offline --manifest-path /root/xiao-r8-admit-<rand>/xiao/core/rust/Cargo.toml \
  -p xiao-driver --bin xiao-core -j 2
```

4. 每个用例调用真实 Bun CLI（`<cli>` 为 `/root/xiao-r8-admit-<rand>/cli`）：

```text
/root/23b2-tools/bun-linux-x64/bun /mnt/d/project/Xiao/Xiao/cli/ts/src/main.ts \
  build sub-iterator.xiao -o sub-iterator -O0 -sub --obf-seed 1 --json
```

   环境：`XIAO_CORE_PATH=<候选 core>`、`XIAO_RUNTIME_LIBRARY=/root/23c2b-fixture-linux/libxiao_runtime.a`、
   `XIAO_RUSTC=/root/.cargo/bin/rustc`、`XIAO_CLANG`/`XIAO_LLVM_AS`/`XIAO_LLC`/`XIAO_OPT` 取固定清单路径、
   `XIAO_HOME=<cli>/home`、`NO_COLOR=1`；父进程已有 `XIAO_*` 被清除。
5. 字节与查找用例用固定 strace 记录筛选后的 core 系统调用日志，压缩为 `.trace-NN.log.gz`；
   探针末尾删除 `/root/xiao-r8-admit-<rand>` 并写 `cleanup.json`。

## 证据导入

探针运行结束后只复制收据中的小文件（探针自身保证全部 < 1 MiB，无 `__pycache__`/大夹具/候选 core）：

```bash
MSYS_NO_PATHCONV=1 wsl.exe -d Ubuntu-26.04 -u root -- bash -c '
  cp -a /root/r8-admit-receipt/. /mnt/d/project/Xiao/Xiao/docs/DevDocs/assets/23c/entry-20261215/r8-admit/
  rm -rf /root/r8-admit-receipt
'
```

## 语法检查

Windows（缓存前缀放 D 盘，避免向接近写满的 C 盘写缓存）：

```bash
PYTHONPYCACHEPREFIX=D:/Temp/r8admit-pycache-win python -m py_compile \
  docs/DevDocs/assets/23c/entry-20261215/r8-admit/probe.py \
  docs/DevDocs/assets/23c/entry-20261215/r8-admit/verify.py
```

WSL：

```bash
MSYS_NO_PATHCONV=1 wsl.exe -d Ubuntu-26.04 -u root -- bash -c \
  'PYTHONPYCACHEPREFIX=/root/23c-r8admit-pycache python3 -m py_compile \
   /mnt/d/project/Xiao/Xiao/docs/DevDocs/assets/23c/entry-20261215/r8-admit/probe.py \
   /mnt/d/project/Xiao/Xiao/docs/DevDocs/assets/23c/entry-20261215/r8-admit/verify.py \
   > /mnt/d/project/Xiao/Xiao/docs/DevDocs/assets/23c/entry-20261215/r8-admit/python-syntax-wsl.log 2>&1'
```

## 收据核验

`verify.py` 完全离线重算：固定归档/清单/物料/源码摘要、旧 r8-inventory 证据（固定到 HEAD）、
候选清单与构建日志、身份规范 JSON 与 SHA-256、成功缓存记录、每个用例 raw stdout/stderr、
字节读取序列与 tail 元数据拒绝、查找探测顺序与 65,536 边界、证据文件大小与哈希。

Windows：

```powershell
python docs/DevDocs/assets/23c/entry-20261215/r8-admit/verify.py |
  Tee-Object -FilePath docs/DevDocs/assets/23c/entry-20261215/r8-admit/verify-windows.log
```

WSL（复核固定根/Runtime 实文件摘要；`git` 只做 `archive`/`show`，不跑慢路径 `status`）：

```bash
MSYS_NO_PATHCONV=1 wsl.exe -d Ubuntu-26.04 -u root -- bash -c \
  'PYTHONDONTWRITEBYTECODE=1 python3 /mnt/d/project/Xiao/Xiao/docs/DevDocs/assets/23c/entry-20261215/r8-admit/verify.py \
   > /mnt/d/project/Xiao/Xiao/docs/DevDocs/assets/23c/entry-20261215/r8-admit/verify-wsl.log 2>&1'
```

## 文档门禁与 Git 检查

```bash
pwsh -NoProfile -Command 'bun run check:docs' \
  > docs/DevDocs/assets/23c/entry-20261215/r8-admit/check-docs.log 2>&1
pwsh -NoProfile -Command 'bun run check:usedocs' \
  > docs/DevDocs/assets/23c/entry-20261215/r8-admit/check-usedocs.log 2>&1
pwsh -NoProfile -Command 'bun run check:layout' \
  > docs/DevDocs/assets/23c/entry-20261215/r8-admit/check-layout.log 2>&1
git -c core.safecrlf=false diff --check \
  > docs/DevDocs/assets/23c/entry-20261215/r8-admit/diff-check.log 2>&1
git rev-parse HEAD > docs/DevDocs/assets/23c/entry-20261215/r8-admit/git-head.log
git status --short > docs/DevDocs/assets/23c/entry-20261215/r8-admit/git-status.log
```
