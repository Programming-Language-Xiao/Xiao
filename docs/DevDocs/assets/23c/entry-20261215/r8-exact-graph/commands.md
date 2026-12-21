# 23C-R8-EXACT-GRAPH 核验与复现

## 发布核验

在包含本批修订后证据的仓库根执行。发布核验接受固定生产提交 `52202d46`、证据提交 `9e13b697` 和生产输入等价的后续检出。WSL 同时复核固定物料、CLI 依赖、链接器别名和清理。

```powershell
$assets = 'docs/DevDocs/assets/23c/entry-20261215/r8-exact-graph'
$wslRepo = (wsl.exe -d Ubuntu-26.04 -u root --exec wslpath -a -u (Get-Location).Path).Trim()
python -B "$assets/verify.py"
python -B "$assets/verify-regressions.py"
wsl.exe -d Ubuntu-26.04 -u root --cd "$wslRepo" --exec python3 -B "$assets/verify.py"
wsl.exe -d Ubuntu-26.04 -u root --cd "$wslRepo" --exec python3 -B "$assets/verify-regressions.py"
```

`--offline-only` 仅执行离线核验。`--skip-git-status` 可用于有本地改动的工作树，仍核对提交与工作树的生产输入和清单。当前回归共执行 Windows 118 项、WSL 124 项，含固定检出导入的 WSL 实盘通过和缺失依赖拒绝对照。

## WSL 重新采集

### 固定检出与证据导入

在包含 `node_modules/.bun` 的可信工作树根启动 WSL Bash。独立检出固定到 `52202d46`，复制当前修订后的证据目录及 5 棵锁定版本依赖树，执行发布实盘核验。核验输出先写入 `import-verify.stdout`，回显失败时仍保留核验器的退出码。

```bash
set -euo pipefail
repo=$(git rev-parse --show-toplevel)
source_head=52202d46c539f40b5ffe29350906fa6437048b2c
assets=docs/DevDocs/assets/23c/entry-20261215/r8-exact-graph
scratch=$(mktemp -d /root/r8-exact-graph-repro-XXXXXXXX)
checkout="$scratch/checkout"
run=
cleanup() {
  local status=$?
  if [[ -n "$run" && ( -e "$run" || -L "$run" ) && -f "$scratch/prepare.stdout" ]] &&
     grep -Fxq -- "  \"run_dir\": \"$run\"," "$scratch/prepare.stdout" &&
     grep -Fxq -- '  "status": "prepared"' "$scratch/prepare.stdout"; then
    python3 -B "$checkout/$assets/prepare.py" --run-dir "$run" --cleanup >/dev/null || status=1
  fi
  rm -rf -- "$scratch" || status=1
  exit "$status"
}
trap cleanup EXIT
run_logged() {
  local log=$1 status
  shift
  "$@" >"$log" 2>&1 || {
    status=$?
    cat -- "$log" >&2 || true
    return "$status"
  }
  cat -- "$log" || true
}
git clone --quiet --shared --no-checkout -c core.autocrlf=false -- "$repo" "$checkout"
cd "$checkout"
git switch --quiet -C codex/23a-ollvm-probe "$source_head"
mkdir -p "$(dirname "$assets")"
cp -a -- "$repo/$assets" "$assets"
for dep in ansi-regex@6.3.0 emoji-regex@10.6.0 get-east-asian-width@1.7.0 string-width@7.2.0 strip-ansi@7.2.0; do
  package=${dep%@*}
  tree="node_modules/.bun/$dep/node_modules/$package"
  mkdir -p "$(dirname "$tree")"
  cp -a -- "$repo/$tree" "$tree"
done
run_logged "$scratch/import-verify.stdout" python3 -B "$assets/verify.py"
```

### 暂存 strace、采集和核验

同一 Bash 会话继续：解包固定 strace 6.19 与 libunwind 8，独立 target 构建候选 core，采集约 9 分钟，最后运行原始核验并比对可信副本。

包下载与摘要核验日志分别写入 `download.stdout` 和 `package-check.stdout`。apt 退出 100 时，两份固定 amd64 包的文件名和 SHA-256 均核验通过即可继续解包。

prepare、probe 和 raw 核验的标准输出与标准错误分别写入本会话的 `prepare.stdout`、`probe.stdout` 和 `verify.stdout`。各步骤按自身的退出码继续或退出，日志回显失败时仍保留该退出码。若在 prepare 完成后退出，EXIT trap 从 `prepare.stdout` 确认本次运行路径，调用 `prepare.py --cleanup` 校验所有者与标记后清理。probe 已清理运行目录时，EXIT trap 直接移除暂存目录。

```bash
mkdir -m 700 "$scratch/packages" "$scratch/strace" "$scratch/receipt"
(
  cd "$scratch/packages"
  run_logged "$scratch/download.stdout" apt-get download strace=6.19+ds-0ubuntu5 libunwind8=1.8.3-0ubuntu1 || true
  run_logged "$scratch/package-check.stdout" sha256sum --check --quiet <<'SHA256'
aa530bb652e46beaf92d5c916403182a5ac6b2ba79a94f18e5b9da45d1799ee5  strace_6.19+ds-0ubuntu5_amd64.deb
7a9978fadf0940f45500ced0fba219cb5954f322a31068b7b32ad04f3ddc5c3f  libunwind8_1.8.3-0ubuntu1_amd64.deb
SHA256
)
dpkg-deb -x "$scratch/packages/strace_6.19+ds-0ubuntu5_amd64.deb" "$scratch/strace"
dpkg-deb -x "$scratch/packages/libunwind8_1.8.3-0ubuntu1_amd64.deb" "$scratch/strace"
run="/root/xiao-r8-exact-graph-$(python3 -B -c 'from uuid import uuid4; print(uuid4().hex[:8])')"
run_logged "$scratch/prepare.stdout" python3 -B "$assets/prepare.py" --run-dir "$run" --strace-root "$scratch/strace"
run_logged "$scratch/probe.stdout" python3 -B "$assets/probe.py" --run-dir "$run" --receipt "$scratch/receipt"
cmp -- "$repo/$assets/verify.py" "$assets/verify.py"
cmp -- "$repo/$assets/summary.json" "$assets/summary.json"
run_logged "$scratch/verify.stdout" python3 -B "$assets/verify.py" --receipt "$scratch/receipt" --raw-capture
```

`probe.py` 使用运行内候选 core 与 Bun CLI 快照，基础参数 `build sub-iterator.xiao -o sub-iterator -O0 -sub --obf-seed 1 --json`；预加载脚本仅设置可核验 build 请求 ID，夹具/身份/缓存/trace/日志写入收据。
