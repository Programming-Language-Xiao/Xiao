# 23C-MACOS-CLI-SUITE：macOS arm64 完整 CLI 测试集真机证据（run 49919449201）

- 工作流：`Xiao macOS CLI suite`（[macos-cli-suite.yml](../../../../../../../.github/workflows/macos-cli-suite.yml)），run `49919449201` attempt 1，HEAD `0e81e79ceba8d4a69985f946f1061796798b6901`，runner `macos-15` arm64（macOS 15.8.3），artifact `macos-cli-suite-49919449201-1`。
- 结果：**success / overall=passed**（`summary.json` outcomes install/cli_tests/typecheck/focused/docs/usedocs/layout 全 success，`problems=[]`；`ci.json`）。导入后本地 `verify-macos-cli-suite.py --receipt . --require-pass` 通过（artifact=macos-cli-suite-49919449201-1 run=49919449201/1 overall=passed）。
- 实测：
  - 完整 `bun test cli/ts`：**265 pass / 7 skip / 0 fail / 1453 expect**，37 文件 272 tests（2.62s）；`fish` 未安装为 null 导致相关 skip（zsh 5.9 真实执行）。
  - `bun x tsc --noEmit -p tsconfig.json`：exit 0。
  - parser/index 专项：30 pass / 0 fail / 316 expect。
  - `check:docs` / `check:usedocs` / `check:layout`：均 exit 0。
- 工具：Bun 1.4.5、Python 3.15.2、git 2.56.1、bash 3.2.57、zsh 5.9、Apple clang 17.0.0、rustc/cargo 1.100.1（工作流未主动安装 Rust，仅 CLI 测试替身核心/假 clang，不调用真实 xiao-core/cargo）。
- 日志：`logs/{install,cli-tests,typecheck,focused,docs,usedocs,layout}.log`、`setup/tool-versions.txt`；单文件均 <1MiB（未截断），无私钥/敏感信息；模板旧说明已由本真机记录替换，历史文件未改；临时 push 触发已在证据提交中移除（只保留 workflow_dispatch，未入默认分支前不可直接 dispatch）。
- 未覆盖：真实 Rust/LLVM/`xiao-core` 原生集成（由其它 23C 证据覆盖）、完整 macOS 1B 物料矩阵、EH/TAPI/资源硬边界、发布签收；不据此宣称 R4 关闭或 23E 可发布。
