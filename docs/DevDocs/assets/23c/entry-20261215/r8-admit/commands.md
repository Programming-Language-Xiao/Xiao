# 复现命令

在 `codex/23a-ollvm-probe` 分支上使用包含 FIX-15g 的检出或工作树复跑。`9469204e` 已包含支持等价
检出提交的探针和核验器。`c9aa38fd` 保存原始证据与旧脚本，该版本的核验器会拒绝
`checkout_head=c9aa38fd` 的复跑收据。

探针比较
`.cargo/config.toml`、`core/rust`、`stdlib`、`cli/ts`、`package.json`、`bun.lock` 与语料文件的 Git 内容，
检查对应工作树及旧 `r8-inventory` 输入，并记录实际 `checkout_head`。候选 core 始终取自下面列出的
生产快照。把新收据写到全新的空临时目录，再通过 verify 的 `--receipt` 参数核验。
仓库根目录为 `D:/project/Xiao/Xiao`（WSL 路径 `/mnt/d/project/Xiao/Xiao`）。

## 探针（WSL Ubuntu-26.04，Linux x86_64）

探针要求 `--receipt` 是全新的空目录（或不存在），会在其中生成 summary、cleanup、
候选清单、构建日志、原始 CLI stdout/stderr、身份文件与过滤后的 strace 证据。

```bash
MSYS_NO_PATHCONV=1 wsl.exe -d Ubuntu-26.04 -u root -- bash -c '
  set -e
  r8_receipt=$(mktemp -d /root/r8-admit-receipt.XXXXXXXX)
  printf "%s\n" "$r8_receipt"
  PYTHONDONTWRITEBYTECODE=1 python3 -u \
    /mnt/d/project/Xiao/Xiao/docs/DevDocs/assets/23c/entry-20261215/r8-admit/probe.py \
    --receipt "$r8_receipt" \
    --checkout-git "/mnt/d/Program Dev/Git/ucrt64/bin/git.exe" \
    --strace /root/xiao-r8-admit-strace-93x/usr/bin/strace \
    --strace-lib /root/xiao-r8-admit-strace-93x/usr/lib/x86_64-linux-gnu
  PYTHONDONTWRITEBYTECODE=1 python3 \
    /mnt/d/project/Xiao/Xiao/docs/DevDocs/assets/23c/entry-20261215/r8-admit/verify.py \
    --receipt "$r8_receipt"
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

1. 执行 `git -c core.autocrlf=false -c core.eol=lf archive --format=tar c5f339ee352b0786019746f634f5d513a3866022 -- .cargo/config.toml core/rust stdlib`，
   解包到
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

探针生成版本 2 收据，将 CLI stdout/stderr 字节内联到每条 `cli_streams`。原始版本 1 收据的
CLI stdout 逐字节比对 `c9aa38fd` 中的日志。EXE 的运行流在两版均记录于 `run`。

## 语法检查

Windows（缓存前缀放 D 盘，避免向接近写满的 C 盘写缓存）：

```bash
PYTHONPYCACHEPREFIX=D:/Temp/r8admit-fix15-pycache-win python -m py_compile \
  docs/DevDocs/assets/23c/entry-20261215/r8-admit/probe.py \
  docs/DevDocs/assets/23c/entry-20261215/r8-admit/verify.py \
  docs/DevDocs/assets/23c/entry-20261215/r8-admit/verify-regressions.py
```

WSL：

```bash
MSYS_NO_PATHCONV=1 wsl.exe -d Ubuntu-26.04 -u root -- bash -c \
  'PYTHONPYCACHEPREFIX=/tmp/r8admit-fix15-pycache python3 -m py_compile \
   /mnt/d/project/Xiao/Xiao/docs/DevDocs/assets/23c/entry-20261215/r8-admit/probe.py \
   /mnt/d/project/Xiao/Xiao/docs/DevDocs/assets/23c/entry-20261215/r8-admit/verify.py \
   /mnt/d/project/Xiao/Xiao/docs/DevDocs/assets/23c/entry-20261215/r8-admit/verify-regressions.py'
```

## 收据核验

`verify.py` 用本地 Git 对象和收据核验固定归档、候选清单、旧证据、身份、缓存、CLI 原始流、
16 个 trace 分片及其查找和读取序列。查找见证要求首行为候选 core 的成功 `execve`，
后续仅接受对预期合成库路径的 `statx` 或 `newfstatat`。核验器逐条检查返回值及探测顺序，
要求成功元数据标明普通文件且大小为夹具归档的 8 B。`statx` 的返回 `stx_mask` 必须同时声明
`STATX_TYPE` 和 `STATX_SIZE` 有效。时间戳必须从候选启动起单调非降，包括 trace 分片之间。
字节见证中的夹具元数据调用须返回 0，`statx` 返回掩码须声明 `STATX_SIZE`。尾文件元数据行
须排在稀疏文件的 `read(..., 1) = 0` EOF 行之后，查询开始时间须严格晚于 EOF 读取的完成时间。
核验器以 `strace -ttt` 的调用开始时间加上 `-T` 记录的耗时计算完成时间，重组行保留这两个值。
两组字节见证中的下一次稀疏读取须在前一次完成时或之后开始。此比较覆盖完整块、最后的短块、EOF
探针、trace 分片之间和 `bytes-exact` 两轮读取之间。
`checkout_head` 可为生产快照本身，也可为上述生产输入无差异的
其他提交。核验入口要求关闭 Python 优化，`python -O` 会在读取收据前退出 1。

Windows：

```powershell
python -B docs/DevDocs/assets/23c/entry-20261215/r8-admit/verify.py
```

WSL 另外枚举两根的目录、别名和文件，复核解析路径、尺寸、SHA-256、固定物料与 Runtime：

```bash
MSYS_NO_PATHCONV=1 wsl.exe -d Ubuntu-26.04 -u root -- bash -c \
  'python3 -B /mnt/d/project/Xiao/Xiao/docs/DevDocs/assets/23c/entry-20261215/r8-admit/verify.py'
```

Windows 输出 `fixed_inventory.offline=ok`、`live.status=not_run`。WSL 同时输出 `live.status=ok` 和实测库存统计。
本次输出见 [Windows 核验](verify-fixg-windows.log)、[WSL 核验](verify-fixg-wsl.log)。

## REVIEW-15 至 REVIEW-15g 反例

以下命令在临时目录逐项修改收据副本，打印实际 argv、退出值及诊断，执行后清理副本。
WSL 命令同时在真实检出上执行探针的输入检查。

```powershell
python -B docs/DevDocs/assets/23c/entry-20261215/r8-admit/verify-regressions.py
wsl.exe -d Ubuntu-26.04 -u root --cd /mnt/d/project/Xiao/Xiao -- python3 -B docs/DevDocs/assets/23c/entry-20261215/r8-admit/verify-regressions.py --checkout-git '/mnt/d/Program Dev/Git/ucrt64/bin/git.exe'
```

两平台各 34 项结果符合预期。C54 分别延长 `bytes-over` 最后一个 64 KiB 块和 `bytes-exact` 首轮 EOF
的耗时，制造块与 EOF 重叠及两轮读取重叠。两例重算分片摘要后均退出 1。
EOF 恰好在前一块完成时开始的对照通过。
[Windows 日志](verify-fixg-regressions-windows.log) · [WSL 日志](verify-fixg-regressions-wsl.log)

## 文档门禁与 Git 检查

```bash
bun run check:docs
bun run check:usedocs
bun run check:layout
git -c core.safecrlf=false diff --check
```

本次语法、门禁及 Git 检查输出见 [verify-fixg-gates.log](verify-fixg-gates.log)。
