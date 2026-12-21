# 23C-R8-EXACT-GRAPH 核验与复现

## 发布核验

从仓库根执行；WSL 同时复核固定物料、CLI 依赖、链接器别名和清理。

```powershell
$assets = 'docs/DevDocs/assets/23c/entry-20261215/r8-exact-graph'
python -B "$assets/verify.py"
python -B "$assets/verify-regressions.py"
wsl.exe -d Ubuntu-26.04 -u root --cd /mnt/d/project/Xiao/Xiao --exec python3 -B "$assets/verify.py"
wsl.exe -d Ubuntu-26.04 -u root --cd /mnt/d/project/Xiao/Xiao --exec python3 -B "$assets/verify-regressions.py"
```

`--offline-only` 仅执行离线核验；`--skip-git-status` 跳过状态扫描但仍核对生产输入和清单。

## WSL 重新采集

### 固定检出与证据导入

在包含 `node_modules/.bun` 的可信工作树根启动 WSL Bash。独立检出固定到 `52202d46`，复制当前证据目录后核验。

```bash
set -euo pipefail
repo=$(git rev-parse --show-toplevel)
source_head=52202d46c539f40b5ffe29350906fa6437048b2c
assets=docs/DevDocs/assets/23c/entry-20261215/r8-exact-graph
scratch=$(mktemp -d /root/r8-exact-graph-repro-XXXXXXXX)
checkout="$scratch/checkout"
cleanup() {
  rm -rf -- "$scratch"
}
trap cleanup EXIT
git clone --shared --no-checkout -c core.autocrlf=false -- "$repo" "$checkout"
cd "$checkout"
git switch -C codex/23a-ollvm-probe "$source_head"
mkdir -p "$(dirname "$assets")"
cp -a -- "$repo/$assets" "$assets"
python3 -B "$assets/verify.py"
```

### 暂存 strace、采集和核验

同一 Bash 会话继续：解包固定 strace 6.19 与 libunwind 8，独立 target 构建候选 core，采集约 9 分钟，最后运行原始核验并比对可信副本。

```bash
mkdir -m 700 "$scratch/packages" "$scratch/strace" "$scratch/receipt"
(
  cd "$scratch/packages"
  apt-get download strace=6.19+ds-0ubuntu5 libunwind8=1.8.3-0ubuntu1
)
dpkg-deb -x "$scratch/packages/strace_6.19+ds-0ubuntu5_amd64.deb" "$scratch/strace"
dpkg-deb -x "$scratch/packages/libunwind8_1.8.3-0ubuntu1_amd64.deb" "$scratch/strace"
run="/root/xiao-r8-exact-graph-$(python3 -B -c 'from uuid import uuid4; print(uuid4().hex[:8])')"
python3 -B "$assets/prepare.py" --run-dir "$run" --strace-root "$scratch/strace"
python3 -B "$assets/probe.py" --run-dir "$run" --receipt "$scratch/receipt"
cmp -- "$repo/$assets/verify.py" "$assets/verify.py"
cmp -- "$repo/$assets/summary.json" "$assets/summary.json"
python3 -B "$assets/verify.py" --receipt "$scratch/receipt" --raw-capture
```

`probe.py` 使用运行内候选 core 与 Bun CLI 快照，基础参数 `build sub-iterator.xiao -o sub-iterator -O0 -sub --obf-seed 1 --json`；预加载脚本仅设置可核验 build 请求 ID，夹具/身份/缓存/trace/日志写入收据。
