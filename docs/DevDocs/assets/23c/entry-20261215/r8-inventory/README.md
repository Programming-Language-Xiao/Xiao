# 23C-R8 库存条目/深度/字节上限实际 Bun CLI 拒绝

分支 `codex/23a-ollvm-probe`、HEAD `75a65a71c3036551084cb21d97235655bc19ec03`，平台为 WSL Linux x86_64。
本批用隔离 Git 快照重建一个仅在清单副本中修改 `link_directories` 的候选 core（`xiao-core`），
经实际 Bun CLI 触发 R8 新增的库存三项上限（20,000 条目、17 层目录、>2 GiB sparse 文件）。
未修改产品代码、资源限额、仓库内清单、固定 SDK/物料、契约或权限；旧证据未改写；未 commit/push。

## 候选 core 与清单差异

1. `git archive HEAD -- .cargo/config.toml core/rust stdlib` 解包到临时目录
   `/root/xiao-r8-inventory-aarnolvi/xiao`，归档 SHA-256
   `0864e3a088a254af3639b038459ea264a27f6fb7a7bc471798a6144667899635`，解包后的
   `linux.json` 与原文件逐字段相等。
2. 候选清单副本仅改动顶层字段 `link_directories`：将临时夹具根前置于两个固定根之前。
   - 原：`["/usr/lib/x86_64-linux-gnu", "/usr/lib/gcc/x86_64-linux-gnu/15"]`
   - 候选：`["/root/xiao-r8-inventory-aarnolvi/fixture-root", "/usr/lib/x86_64-linux-gnu", "/usr/lib/gcc/x86_64-linux-gnu/15"]`
   - 固定清单 SHA-256 `d71801668de376c2c6d93089501bc24d834fcf2cff4bf2bd6c74e321c86b736c`（仓库内未变）；
     候选清单副本 [candidate-linux.json](candidate-linux.json) SHA-256
     `50ea46750dc7cac064d56ccf5e39bb45c9eacdecb1a4e482462102a4bb3e1b03`。
   - 保留两个固定根的原因：候选 core 必须能正常完成一次链接并生成可运行旧 EXE 与成功缓存，用于后续拒绝
     保护校验；固定根放在夹具根之后，因此三个拒绝用例都在枚举夹具根时立即触发，不会先哈希固定根
     （基线清单文件中固定根文件数为 2,328、226）。候选清单的 `files`、工具摘要和其余字段保持原样，
     清单内 14 个固定物料的 SHA-256 在前后均复核通过（记录于 `summary.json` 的 `materials_sha256`）。
3. 构建命令：

   ```text
   cargo build --locked --offline --manifest-path /root/xiao-r8-inventory-aarnolvi/xiao/core/rust/Cargo.toml -p xiao-driver --bin xiao-core -j 2
   ```

   环境为 `CARGO_PROFILE_DEV_OPT_LEVEL=1`、`CARGO_BUILD_JOBS=2`，复用既有共享 target 目录
   `/root/23c6-build/target`（因隔离快照路径变化，工作区 crate 全部重建）。构建退出 0，耗时
   227.618 s（3m47s），候选 core SHA-256
   `3a508f83211e078346df7b0fcb9685b55bc4af20efcbf1f0f9685eb4476bf250`；日志
   [wsl-core-build.log](wsl-core-build.log)。

## 实际 CLI 结果

使用 `sub-iterator.xiao`（SHA-256 `b8fa3bb30e95a430781c20d10426c452094b3e2c3dc5910ce4633d3bfbd713e8`）、
固定 LLVM 23.1.7 工具、B8 fixture Runtime `/root/23c2b-fixture-linux/libxiao_runtime.a`
（SHA-256 `1ea926fa7d80e8a469b5b6f38f41a02f3f6545c04df85ce5682d114498cbabc9`）与既有 r8 探针等价参数：

```text
bun cli/ts/src/main.ts build sub-iterator.xiao -o sub-iterator -O0 -sub --obf-seed 1 --json
```

`-sub` 是既有 r8-bounds/r8-cli-quota 探针在同一小样本上使用的等价参数形态（任务允许）；通过
`XIAO_CORE_PATH` 指向候选 core、`XIAO_RUNTIME_LIBRARY` 指向固定 Runtime；工作目录位于临时目录
`/root/xiao-r8-inventory-aarnolvi/cli`，`XIAO_HOME` 隔离。基线内嵌身份
`core_sha256` 与候选 core 一致，`config.passes=["sub"]`，`runtime_link_inputs.sdk_crt_search_inputs`
长度为 3，基线下夹具根文件列表为空，两个固定根文件数分别为 2,328、226。

| 用例 | 夹具根内容 | 实际退出/诊断 | 耗时 | 采样 RSS 峰值（下界）与样本数 |
| --- | --- | --- | --- | --- |
| `baseline-miss` | 空目录 | exit 0；成功发布，cache miss | 35.083 s | 358,244 KiB（366,841,856 B），1,305 |
| `baseline-hit` | 空目录 | exit 0；cache hit，身份与 EXE 同 miss | 29.975 s | 368,132 KiB（376,967,168 B），1,115 |
| `inventory-entries` | 根内 20,001 个扁平空文件（目录数 0，根深度 0） | exit 2；`X11-CLI-OBF-007` / `identity-resource-budget` | 18.050 s | 351,392 KiB（359,825,408 B），671 |
| `inventory-depth` | 根内 17 层嵌套目录 `d01/…/d17`（根为深度 0，触发深度 17 > 16） | exit 2；`X11-CLI-OBF-007` / `identity-directory-depth` | 18.100 s | 351,320 KiB（359,751,680 B），674 |
| `inventory-bytes` | 根内 `sparse-2gib.bin` 长度 2,147,483,649 B（2 GiB + 1 B，`st_blocks=0`） | exit 2；`X11-CLI-OBF-007` / `identity-resource-budget`（metadata 长度检查，未打开/读取文件） | 18.166 s | 350,928 KiB（359,350,272 B），677 |

基线 miss 生成可运行旧 EXE（SHA-256
`df0ab86e6b47b19690b716f854aec26410d9a3bc80939c64879abbdad62f6c76`），运行退出 0、stdout
为 `1\n`（hex `310a`）、stderr 为空；成功缓存含两个文件（`success.json` 与 `artifact`，逐文件
SHA-256 见 `summary.json` 的 `baseline_cache_files`）。基线 hit 未改动缓存文件。

每个拒绝用例均逐项断言通过，并在 [summary.json](summary.json) 记录：

- 退出码 2，JSON 错误码/阶段与上表一致；
- 旧 EXE 前后 SHA-256 相同且拒绝后仍运行输出 `1\n`；
- 已有成功缓存目录逐文件 SHA-256 不变；
- 工作目录无新增 `.ll`/`.bc` 文件，无 `.xiao-obf-*` staging 残留；
- 夹具为真实文件系统对象：20,001 个空文件、17 层真实目录、2 GiB+1 的稀疏文件
  （`st_size=2147483649`，实际分配 0 B）。

## RSS 口径与下界

RSS 采样为每轮扫描后休眠 25 ms 的轮询（`interval_ms=25` 是休眠而非有效周期），读取
`/proc/<pid>/status` 的 `VmRSS` 并按父子关系求和，每次运行采样数百至上千次。该数值是峰值内存的
**下界**：会漏掉两次采样之间的尖峰、短命子进程、未驻留页以及文件缓存/内核内存，不能当作编译器硬上界。
采样口径写入 `summary.json` 的 `rss_sampling` 与每条记录字段。

## 未覆盖 / not_run

- **Windows 实际 CLI not_run**：本批只在 WSL 构建并运行候选 core（任务要求至少一个平台）；Windows
  清单、固定 SDK 与链接边界未改动，Windows 专项回归未在本批重跑。
- **搜索根数 64 上限未测**：候选清单仅 3 个搜索根，未构造 65 根场景。
- **条目/深度边界成功侧未用 CLI 复测**：基线夹具根为空；16 层（允许）与 20,000 条目的允许侧依赖既有
  Rust 单测与旧证据，本批实际 CLI 只验证超限拒绝（20,001 条、17 层、2 GiB+1 B）。
- **字节累计读取路径未走**：`inventory-bytes` 命中 metadata 长度快速拒绝分支，未实际读取 >2 GiB
  内容或验证固定根累计读取触发的路径；稀疏文件未写满磁盘。
- **`-fla` 参数形态未单列**：沿用既有 probe 等价 `-sub`，未额外跑 `-fla`。
- 编译器 RSS 硬上界、阻塞文件系统调用可抢占性、macOS/Windows 实际 CLI 仍不在本批范围。

## 保护、清理与门禁

- 候选快照、夹具根、候选 core 副本、CLI 工作目录与成功缓存均在探针结束时删除
  （[cleanup.json](cleanup.json)：`removed=true`、`fixture_root_removed=true`、
  `candidate_core_removed=true`、`leftover_temp_directories=[]`）。共享 Cargo target 目录
  `/root/23c6-build/target` 为既有构建缓存（不在仓库内），其构建产物未入库。
- 探针 [probe.py](probe.py)，收据核验 [verify.py](verify.py)，命令文本 [commands.md](commands.md)。
- Windows 门禁 `check:docs`、`check:usedocs`、`check:layout`、`git diff --check` 均退出 0
  （`check-docs.log`、`check-usedocs.log`、`check-layout.log`、`diff-check.log`）；两平台
  `py_compile` 退出 0（`python-syntax-windows.log`、`python-syntax-wsl.log`）；
  `verify.py` 在 Windows 与 WSL 均退出 0（`verify-windows.log`、`verify-wsl.log`）；HEAD 与
  `git status --short` 记录在 `git-head.log`、`git-status.log`。
- 证据目录内所有文件均小于 1 MiB（最大为身份文件 421,611 B），无 `__pycache__`。`git status` 仅见
  本目录未跟踪文件及既存 `.codex-tmp/`；无已跟踪文件改动，旧证据目录未改写。

## 文件清单

- 探针与核验：[probe.py](probe.py)、[verify.py](verify.py)
- 说明与汇总：[README.md](README.md)、[commands.md](commands.md)、[summary.json](summary.json)、
  [cleanup.json](cleanup.json)、[candidate-linux.json](candidate-linux.json)
- 构建与门禁日志：`wsl-core-build.log`、`check-docs.log`、`check-usedocs.log`、`check-layout.log`、
  `diff-check.log`、`git-head.log`、`git-status.log`、`python-syntax-windows.log`、
  `python-syntax-wsl.log`、`verify-windows.log`、`verify-wsl.log`
- 原始 CLI/运行日志与身份：`baseline-miss.*`、`baseline-hit.*`、`inventory-entries.*`、
  `inventory-depth.*`、`inventory-bytes.*`（各自含 `stdout.log`、`stderr.log`、`run.stdout.log`、
  `run.stderr.log`；基线另含 `baseline-miss.identity.json`、`baseline-hit.identity.json`）
