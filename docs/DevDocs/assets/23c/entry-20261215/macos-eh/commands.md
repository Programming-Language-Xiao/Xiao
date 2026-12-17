# 构建、探针与复核命令

Runner 上的完整 Git archive 路径、固定物料准备命令和环境来自
[ollvm-macos-eh.yml](../../../../../../.github/workflows/ollvm-macos-eh.yml)。prepare 只在 Runner 临时
归档目录内生成 `macos.json`。源模板继续由工作树保留，`compiled-macos-manifest.json` 随回执上传。

准备完成后，CI 在相同归档里用 `cargo build --locked --release --manifest-path core/rust/Cargo.toml
-p xiao-runtime --lib -j 2` 构建普通 Runtime。执行探针时需保留 Runner 的 `EH_ROOT`、`OBF_SDK`、
`GITHUB_SHA` 与 `GITHUB_WORKSPACE`。探针会创建独占的 `probe-work`，复现使用新的根目录。

```bash
set -euo pipefail
ulimit -c 0
eh=docs/DevDocs/assets/23c/entry-20261215/macos-eh
python3 "$eh/macos/probe-macos-eh.py" \
  --repo "$GITHUB_WORKSPACE" --root "$EH_ROOT" --sdk "$OBF_SDK"
python3 "$eh/macos/verify-macos-eh.py" --repo "$GITHUB_WORKSPACE" \
  --receipt "$EH_ROOT/raw" --output "$EH_ROOT/raw/verification.json"
```

候选源码通过 `add_subdirectory` 引入 wrapper，各用一次固定 Clang 23.1.7 和
`cmake --build <build> --target Obfuscator --verbose -j 2`。
probe 内部每次配置、插件构建、core 构建、CLI、独立 opt 的外层时限分别为 90、480、360、330、60 秒。
核心编译使用 `--config profile.dev.package.sha2.opt-level=3` 保持历史 macOS 探针的摘要开销。
产品 `128× / 64 MiB / 300 s / 1 GiB` 候选限制继续由产品执行。

plain 通过 `bun cli/ts/src/main.ts build <control.xiao> -o <plain> -O0 --json`。
混淆构建加 `-fla --obf-seed 1`。独立装载诊断为
`opt -load-pass-plugin=<candidate> -passes=verify -disable-output <loader-control.ll>`。
逐次实际 argv、路径覆盖、时间、退出与原始日志名由 `summary.json` 记录。

本地 Windows 从仓库根目录运行 `python docs/DevDocs/assets/23c/entry-20261215/macos-eh/check-contracts.py`
（需要 PyYAML），以及 `.codex-tmp/actionlint.exe .github/workflows/ollvm-macos-eh.yml` 或 PATH 上的
`actionlint`。Python 语法检查用 `py_compile.compile(..., cfile=..., doraise=True)`，输出到临时目录。
文档检查命令是 `bun run check:docs`、`bun run check:usedocs`、`bun run check:layout`。
[本地检查](checks/README.md)
