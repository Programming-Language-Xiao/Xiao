# 复现命令

在 Windows 仓库根目录核对分支和源码。WSL 探针会读取 Git 归档中的指定提交，只为隔离核心写入候选清单。

```powershell
git branch --show-current
git rev-parse HEAD
git -c core.safecrlf=false diff --quiet 462f44d6 -- .cargo/config.toml core/rust cli package.json bun.lock tsconfig.json docs/DevDocs/assets/23b/entry-20261213/probe-cli.py docs/DevDocs/assets/23b/entry-20261213/source-files.json docs/DevDocs/assets/23b/entry-20261213/source-identity.json docs/DevDocs/assets/23c/entry-20261214/semantics/sources/control.xiao docs/DevDocs/assets/23c/entry-20261215/r8-bounds/probe-cli.py
```

WSL Ubuntu-26.04 使用本机留存的固定源目录、LLVM SDK 和 B8 fixture Runtime。
命令将新回执写到一个临时父目录，探针自行创建 `--receipt` 子目录并清理构建树。

```bash
cd /mnt/d/project/Xiao/Xiao
ulimit -c 0
export PATH=/root/23b2-tools/bun-linux-x64:/root/.cargo/bin:$PATH
export PYTHONDONTWRITEBYTECODE=1
receipt=$(mktemp -d)
python3 docs/DevDocs/assets/23c/entry-20261215/eh-probe/probe.py \
  --source /root/23c1e-linux/source \
  --sdk /root/23fix-sdk/LLVM-23.1.7-Linux-X64 \
  --runtime /root/23c2b-fixture-linux/libxiao_runtime.a \
  --receipt "$receipt/wsl" > "$receipt/wsl-command.log" 2>&1
```

探针调用固定 Clang、CMake 和 Ninja `-j 2`，再以 `CARGO_PROFILE_DEV_OPT_LEVEL=1` 运行
`cargo build --locked --offline --manifest-path core/rust/Cargo.toml -p xiao-driver --bin xiao-core -j 2`。
configure、插件构建、候选核心构建分别限 120、900、1,200 s，独立装载诊断限 60 s，外层 CLI 限 380 s。
隔离核心的混淆构建仍使用产品自己的预算。实际 argv、耗时、退出码及日志名见 [WSL 逐步记录](wsl/summary.json)。

实际 CLI 使用 `bun cli/ts/src/main.ts build <control.xiao> -o <output> -O0 --json`。混淆用例加
`-fla --obf-seed 1`，以 `XIAO_CORE_PATH` 选择匹配核心，并显式设置清单中的工具与 fixture Runtime。
独立诊断使用相同 `opt` 和候选路径，命令为
`opt -load-pass-plugin=<candidate> -passes=verify -disable-output <loader-control.ll>`。
产物的 ELF 头和依赖记录来自 `readelf -h -d`，EH 符号来自 `readelf --wide --dyn-syms` 筛选结果。

Windows 固定工具查询使用 `llvm-config.exe --version --has-rtti --cxxflags`、`g++.exe -dumpmachine` 和
`llvm-readobj.exe --coff-imports <fixed-plugin>`，并逐项比对 `windows.json` 的固定 SHA。
文档门禁使用 `bun run check:docs`、`bun run check:usedocs`、`bun run check:layout`。
