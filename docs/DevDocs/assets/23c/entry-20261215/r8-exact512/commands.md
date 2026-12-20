# 23C-R8-EXACT512 核验与复现

## 发布核验

从仓库根执行。发布核验绑定本批次已采集的摘要和可信检出中的支持文件。Windows 运行离线核验，WSL 同时复查固定物料、CLI 依赖、链接器路径和运行目录清理。

```powershell
$assets = 'docs/DevDocs/assets/23c/entry-20261215/r8-exact512'
python -B "$assets/verify.py"
python -B "$assets/verify-regressions.py"
wsl.exe -d Ubuntu-26.04 -u root --cd /mnt/d/project/Xiao/Xiao --exec python3 -B "$assets/verify.py"
wsl.exe -d Ubuntu-26.04 -u root --cd /mnt/d/project/Xiao/Xiao --exec python3 -B "$assets/verify-regressions.py"
```

`--offline-only` 仅执行证据与固定源码核验。`--skip-git-status` 跳过工作树全量扫描，仍核对生产输入和产品清单。回归脚本在临时副本中刷新变动文件的索引哈希，再检查修改后的凭据是否被语义核验拒绝。覆盖长度 off-by-one、EOF 请求量、描述符、夹具分配和脚本、固定链接器 mmap、命中时意外调用链接器、拒绝侧打开、时间窗、发布与缓存状态链、证据绑定及 WSL 临时目录清理。

## WSL 重新采集

### 固定检出与证据导入

在已有 `node_modules/.bun` 的仓库根启动 WSL root Bash。以下命令在 WSL ext4 中创建独立检出，将其 `codex/23a-ollvm-probe` 分支固定到 `9676ecab`，并保留该提交中的 `r8-inputs` 文件。`git archive` 从证据提交 `4de1806b` 导入本批的 44 个 Git 原件，供脚本执行及原始收据核验。五棵 CLI 依赖树按固定 `bun.lock` 的版本复制到独立检出的相同相对路径。

```bash
set -euo pipefail
repo=$(git rev-parse --show-toplevel)
source_head=9676ecabfdf0133a0c97bb75d04c7fce136f3b15
evidence_head=4de1806b2870f535c577c290f3d9fa102e9ac401
assets=docs/DevDocs/assets/23c/entry-20261215/r8-exact512
scratch=$(mktemp -d /root/r8-exact512-repro-XXXXXXXX)
checkout="$scratch/checkout"
run="/root/xiao-r8-exact512-$(python3 -B -c 'from uuid import uuid4; print(uuid4().hex[:8])')"
cleanup() {
  if [[ -f "$run/.r8-exact512-owner" ]]; then
    python3 -B "$checkout/$assets/prepare.py" --run-dir "$run" --cleanup
  fi
  if [[ "$scratch" =~ ^/root/r8-exact512-repro-[a-zA-Z0-9]{8}$ && -d "$scratch" && ! -L "$scratch" ]]; then
    cd "$repo"
    rm -rf -- "$scratch"
  fi
}
trap cleanup EXIT
git clone --shared --no-checkout -c core.autocrlf=false -- "$repo" "$checkout"
cd "$checkout"
git switch -C codex/23a-ollvm-probe "$source_head"
git archive --format=tar "$evidence_head" -- "$assets" | tar -xf -
for dep in ansi-regex@6.3.0 emoji-regex@10.6.0 get-east-asian-width@1.7.0 string-width@7.2.0 strip-ansi@7.2.0; do
  package=${dep%@*}
  relative="node_modules/.bun/$dep/node_modules/$package"
  mkdir -p "$(dirname "$relative")"
  cp -a -- "$repo/$relative" "$relative"
done
```

### 暂存 strace、采集和核验

在同一 Bash 会话内继续执行。采集依赖固定 SDK、Bun、Runtime 和 rustup。准备脚本从暂存目录复制 strace 及其库，原始核验在采集所用的检出中运行，以核对收据记录的检出路径。Bash 退出时清理临时检出和收据。需保留复现收据时，可在退出前复制到另行指定的归档位置。

```bash
mkdir -m 700 "$scratch/packages" "$scratch/strace" "$scratch/receipt"
(
  cd "$scratch/packages"
  apt-get download strace=6.19+ds-0ubuntu5 libunwind8=1.8.3-0ubuntu1
)
dpkg-deb -x "$scratch/packages/strace_6.19+ds-0ubuntu5_amd64.deb" "$scratch/strace"
dpkg-deb -x "$scratch/packages/libunwind8_1.8.3-0ubuntu1_amd64.deb" "$scratch/strace"
python3 -B "$assets/prepare.py" --run-dir "$run" --strace-root "$scratch/strace"
python3 -B "$assets/probe.py" --run-dir "$run" --receipt "$scratch/receipt"
python3 -B "$assets/verify.py" --receipt "$scratch/receipt" --raw-capture
```

Cargo 使用 `--locked --offline -j 2` 构建，target 落在本次运行目录，构建独立超时 2,400 s，版本检查分别限 30 s。每次 CLI 外部调用限 380 s，产物执行限 15 s，预热调用限 60 s。`probe.py` 使用运行内的 Rust 和 Bun CLI 快照，向外部预先创建的空目录写入收据。用例的基础 CLI 参数是 `build sub-iterator.xiao -o sub-iterator -O0 -sub --obf-seed 1 --json`，最后一项将 `-sub` 换成 `-fla`，预加载脚本仅为实际 build 协议请求设置可核验 ID。脚本在成功采集与捕获异常时清理自己持有的运行目录。

原始格式保存 `summary.json`、33 个采集产物和 5 个采集支持文件。发布格式另绑定 `validation.json`、两个 Markdown 和两个核验脚本。采集失败时保留已写出的调查文件及清理收据，核验器要求完整的实测用例集。失败的夹具构建不算精确边界通过。 [归档说明](README.md)
