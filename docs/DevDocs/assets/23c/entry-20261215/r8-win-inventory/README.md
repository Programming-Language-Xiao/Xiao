# 23C-R8-WIN-INVENTORY：R8 库存上限的 Windows x64 实际 Bun CLI 证据

分支 `codex/23a-ollvm-probe`，HEAD `23fb94a53fcea5f853c281175b1baee39d0b54e9`，平台 Windows 11 x64
（`Windows-11-10.0.26300-SP0`，Python 3.12.10，Bun 1.4.5）。本批用隔离 canonical-LF Git 快照重建一个只在
候选清单副本顶层 `link_directories` 前置临时夹具根的 `xiao-core.exe`，再用真实 Bun CLI 实跑：
空夹具基线 miss→hit、20,001 条目拒绝、17 层目录拒绝、>2 GiB 稀疏文件拒绝，以及同批的允许侧
（16 层目录 + 19,316 空文件 = 恰好 20,000 条目）成功发布。未修改产品代码、资源限额、仓库内清单、
冻结契约/错误码/registry 或旧证据；未 commit/push。[复现命令](commands.md) · [收据](summary.json)

## 候选 core、清单差异与构建

1. `git -c core.autocrlf=false -c core.eol=lf archive --format=tar HEAD -- .cargo/config.toml core/rust stdlib`
   解包到临时目录 `D:/Temp/xiao-r8-win-inventory-7bfb8d0c/source`：
   - canonical LF 归档 SHA-256 `dc8bd43fee26fdd3c451fc0a8b6e1382177949933f99b42aeacc8fbc7329ffc9`；
     同一提交在 `-c core.autocrlf=true` 下的原始归档 SHA-256
     `9bfd0a4b9e4bf70f6f18402905af6f505dc8b5c352e039c2ef5b74e769378ac5`（仅记录对照，不用于构建）；
   - 解包后逐文件与归档比对 894 个文件一致；候选清单副本为 LF，与仓库 HEAD blob
     `7c44e6817c9704fcdcd00b0c36ad979f74544609db4549668eb65c1bc7f7938c` 仅差前置夹具根；
     仓库工作树清单因 `core.autocrlf=true` 为 CRLF（原始 SHA-256
     `44eacb3eb233a91f1d8b46a8c4ea956f274e8d30f766ab3cab49f4897e9eedfd`），`lf()` 后与 HEAD 一致。
2. 候选清单 [candidate-windows.json](candidate-windows.json)（SHA-256
   `d46f5a33311afec7046ca66ed25eb89d78e46397037e713fcf7480e87dcaaa37`）只改顶层
   `link_directories`，在 4 个固定根之前前置 `D:/Temp/xiao-r8-win-inventory-7bfb8d0c/fixture`：
   - 固定根（原顺序保留）：`D:/Program Files/Microsoft Visual Studio/18/Community/VC/Tools/MSVC/14.52.37025/lib/x64`、
     `D:/Windows Kits/10/Lib/10.0.28000.0/ucrt/x64`、`D:/Windows Kits/10/Lib/10.0.28000.0/um/x64`、
     `D:/LLVM23-full/clang+llvm-23.1.7-x86_64-pc-windows-msvc/lib/clang/23/lib/windows`。
   - 清单其余字段、95 个固定物料路径/摘要与仓库固定清单完全一致；探针构建前后逐项重算 95 个物料 SHA-256，
     `fixed_materials_unchanged=true`；Runtime `/D:/Temp/23c2b-fixture-windows/xiao_runtime.lib`
     SHA-256 `4c9e131d28e99b0145936381257a99653ad3a8547a2dd24aae7364f9e9e31cb7`。
   - 实际固定根库存（探针枚举元数据，见 [fixed-roots.json](fixed-roots.json)）：
     MSVC 根 165 节点（162 文件 + 3 目录）/ 725,681,236 B；ucrt 根 8/8/0/90,623,438 B；
     um 根 480/480/0/111,172,390 B；LLVM clang 根 15/15/0/27,597,076 B；合计
     **668 节点 / 665 文件 / 3 目录 / 955,074,140 B**（最大深度 1），与任务确认值一致。
3. 构建命令（隔离 target `D:/Temp/xiao-r8-win-inventory-7bfb8d0c/target`，不使用共享 target）：

   ```text
   cargo +1.96.0-x86_64-pc-windows-msvc build --locked --offline \
     --manifest-path core/rust/Cargo.toml -p xiao-driver --bin xiao-core -j 2
   ```

   在 `vcvars64.bat` 环境中执行，`CARGO_PROFILE_DEV_OPT_LEVEL=1`、`CARGO_BUILD_JOBS=2`、
   `TEMP/TMP` 指向临时目录；构建退出 0，耗时 **676.265 s**（11m16s），候选 core
   SHA-256 `790596eaa8fd6f108486701ca42d2804122fc507c442e72bc9a097439375733f`，23,026,688 B，
   PE 机器 `0x8664`。日志 [windows-core-build.log](windows-core-build.log) 已把 cmd 输出从 GBK 解码为
   UTF-8 并归一 LF；[build-command.txt](build-command.txt) 内记录源 HEAD、固定工具链版本和隔离 target
   （证据副本避开仓库根 `.gitignore` 的 `*.cmd`，入库名为 `build-command.txt`）。
   工具链版本：clang/llvm-as/llc/opt/lld-link 23.1.7、MSVC `14.52.37025`、
   Windows SDK `10.0.28000.0`、rustc `rustc 1.96.0 (ac68faa20 2026-05-25)`、Bun 1.4.5。
4. 方法迭代（如实记录）：
   - 前次中断留下 `D:/Temp/xiao-r8-win-inventory-88754cbb`（构建 exit 0 / 337.578 s，baseline 在
     10.188 s 报 `X11-CLI-OBF-003` exit 70）。诊断为 CLI 工具链发现每次 `cmd /c call <tool> --version`
     有 10 s 超时，而冷启动首次执行 `llc --version`/`opt --version` 实测 12–14 s；探针现先以 120 s
     超时预热 clang/llvm-as/llc/opt/lld-link/rustc 及 clang 编译链接、rustc native-static-libs 探测，
     再运行 CLI。该中断目录及其中旧 core 未用于最终证据，已删除。
   - 探针最初把 `GetProcessIoCounters` 的读传输字节当作“稀疏文件未读取”的判据；实测这些计数连
     元数据拒绝用例也达 8.5 GB（加载器/映射/后备 I/O 计入且非路径特异），因此移除该判据，仅保留
     锁文件见证、源码元数据阶段和耗时作为证据，计数只作限制说明。
5. 历史对照：基线身份固定根（第 1–4 根）与工具清单逐项等于 `r8-revalidate-v2` 存档的 Windows 候选身份
   （canonical 身份 SHA-256 `5ae6a47b1c475eef05f828fcb89c71fe80ccffc60452815fafe3a773896c788e`，
   原始文件 SHA-256 `e277d42acc74974b0cf395626b976fd207a61d20a6a6c78f9afd0361e66cf599`），
   说明系统固定根与工具输入自上批以来未漂移；该对照写入 `summary.json` 的 `historical_reference` 并由
   `verify.py` 从 HEAD blob 重算。

## 实际 Bun CLI 结果

每条记录都通过真实 Bun CLI：

```text
bun cli/ts/src/main.ts build sub-iterator.xiao -o sub-iterator -O0 -sub --obf-seed 1 --json
```

工作目录为 `D:/Temp/xiao-r8-win-inventory-7bfb8d0c/cli`（允许侧为 `.../cli-admit`），
`XIAO_CORE_PATH` 指向候选 core，`XIAO_RUNTIME_LIBRARY` 指向固定 Runtime，
`XIAO_CLANG`/`XIAO_LLVM_AS`/`XIAO_LLC`/`XIAO_OPT` 取固定清单路径，`XIAO_HOME` 在工作目录内隔离，
`TEMP`/`TMP` 指向 `run_dir/tmp`，`PATH` 前置固定 LLVM bin，`RUSTUP_TOOLCHAIN=1.96.0-x86_64-pc-windows-msvc`。
Windows Bun CLI 对 `-o sub-iterator` 原样写入工作目录下的 `sub-iterator`（不追加 `.exe`），产物均为
PE32+ x86_64（`0x8664`），旧/新产物运行均退出 0、stdout 为 `1\n`（hex `310a`）、stderr 为空。
源码 `sub-iterator.xiao` SHA-256 `b8fa3bb30e95a430781c20d10426c452094b3e2c3dc5910ce4633d3bfbd713e8`。

| 用例 | 夹具根（根深度 0） | 实际结果（exit / code / stage） | 耗时 | RSS 采样峰值（下界，树 / 样本 / 进程） | 身份与 EXE / 保护 |
| --- | --- | --- | --- | --- | --- |
| `baseline-miss` | 空目录（0 节点） | exit 0；成功发布，cache miss | 41.625 s | 212,428 KiB / 724 / 34 | identity `c5894847…9630a9`；EXE `0a94391c…8101b2`；缓存 2 文件 |
| `baseline-hit` | 同上 | exit 0；cache hit，身份及 EXE SHA-256 同 miss | 26.344 s | 211,040 KiB / 457 / 31 | 缓存文件的 SHA-256、字节数和 mtime 保持一致 |
| `inventory-entries` | 平铺 20,001 个空文件 `empty-00000.bin`…`empty-20000.bin`（20,001 节点） | **exit 2；`X11-CLI-OBF-007` / `identity-resource-budget`** | 18.765 s | 211,096 KiB / 325 / 31 | 旧 EXE/缓存/身份保持 `0a94391c…` / `c5894847…`；运行 `1\n` |
| `inventory-depth` | 嵌套目录 `d01/…/d17`（17 节点，最深 17 层） | **exit 2；`X11-CLI-OBF-007` / `identity-directory-depth`** | 18.672 s | 210,212 KiB / 323 / 30 | 旧 EXE/缓存/身份保持；运行 `1\n` |
| `inventory-bytes` | `sparse-2gib-plus-1.bin` 长度 2,147,483,649 B，实际分配 0 B（1 节点） | **exit 2；`X11-CLI-OBF-007` / `identity-resource-budget`** | 18.719 s | 209,752 KiB / 322 / 30 | 旧 EXE/缓存/身份保持；运行 `1\n` |
| `entries-depth-admit` | `d01/…/d16`（16 目录）+ 19,316 空文件 = 19,332 节点；加固定 668 = **20,000** 节点，最深 16 层 | exit 0；成功发布，cache miss | 70.547 s | 250,196 KiB / 1,230 / 35 | identity `f44716e1…b7b26e10`；EXE `ca96b218…dec56c`；新缓存 2 文件 |

- `inventory-entries`：夹具根排在固定根之前，源码 `inputs.rs` 在枚举第一个根时对每个目录项计节点；
  第 20,001 个条目触发 `Budget::node()` 上限（20,000），尚未进入后续排序/哈希与固定根。夹具文件全部
  真实为空文件（0 B）。
- `inventory-depth`：夹具 17 层 `/` 嵌套目录（根为深度 0），进入第 17 层目录时触发
  `identity-directory-depth`；未读取文件内容。
- `inventory-bytes`：Windows 用 `FSCTL_SET_SPARSE`（0x900C4）+ `SetFilePointerEx` + `SetEndOfFile`
  创建长度 2 GiB+1 的稀疏文件，`GetCompressedFileSizeW` 实测分配 0 B，文件属性含 `0x200`
  `FILE_ATTRIBUTE_SPARSE_FILE`；同时对该文件持有整段 `LockFileEx` 独占锁，另一句柄 `ReadFile` 见证
  返回 WinError 33（锁冲突）、读取 0 B。拒绝在元数据阶段 `identity-resource-budget` 发生（源码
  `identity_budget.rs` 先检查 `metadata.len() > max_bytes - bytes` 再 `File::open`），耗时与条目/深度
  拒绝同量级（~18.7 s，主要为 CLI 工具链预检），未出现 2 GiB 内容读取耗时。进程 I/O 计数器受加载器/
  映射/后备 I/O 影响，不用于证明未读取（见上文方法迭代）。
- **保护断言**（逐用例记录并由 `verify.py` 重放）：三次拒绝均退出 2、错误码/阶段精确匹配；旧 EXE
  前后 SHA-256 相同（`0a94391c09936e7e04cf9098519cfb353f2236a01894546397591222de8101b2`）且拒绝后仍
  退出 0、输出 `310a`；成功缓存目录 `c5894847…9630a9` 下两个文件（`success.json` SHA-256
  `792f1e2e426d8a4201388d305536db49d9db01790602894129d4779b0beac46d`、`artifact` = EXE SHA）前后逐文件
  SHA 与 mtime 完全不变；旧 EXE 嵌入身份规范 JSON SHA 保持 `c5894847…9630a9`；工作目录/临时目录无新增
  `.ll`/`.bc` 或 `.xiao-obf-*` 残留。
- **允许侧 `entries-depth-admit`**：夹具根 19,316 个空文件 + 16 层嵌套目录（16 个目录节点），加固定
  668 节点恰为 20,000 条目且最深 16 层；真实 CLI 成功发布，身份中夹具根文件清单恰为 19,316 个空文件
  （SHA-256 `e3b0c442…b855`），固定 4 根身份与基线逐项一致，缓存记录规范 JSON/artifact/EXE 摘要一致。
  允许侧身份因夹具根清单不同而与基线不同（`f44716e1…`），单独工作目录 `cli-admit` 不与基线缓存混淆。
- **成功缓存记录**：每个成功用例 `<key>/success.json` 为规范 JSON
  `{"domain":"xiao.obfuscation.v1","key":<identity_sha256>,"exe_sha256":<exe>,"identity":<identity>,"success":true,"map_sha256":null}`，
  `<key>/artifact` SHA-256 等于发布 EXE。`baseline-hit` 的 EXE SHA-256 与基线一致，
  两个缓存文件的 SHA-256、字节数和 mtime 保持一致。
  完整值见 [summary.json](summary.json) 各 record 与 `baseline_cache_files`。

### RSS 口径与限制

`Sampler` 用 Toolhelp32 快照采样 Bun 及其已观测后代，每轮扫描后休眠 25 ms。
按各用例耗时除以采样数，平均每个样本约 57.36–58.13 ms。采样时用 `GetProcessMemoryInfo`
获取当前工作集并求和，表格记录的是工作集采样峰值的**下界**。短命子进程及采样间的尖峰可能遗漏。
`summary.json` 的 `rss_sampling` 记录该口径与 I/O 计数器限制。

## 未覆盖 / not_run

- **`roots-64` / `roots-65` not_run**：需要另建 64/65 根清单的候选 core；本批未构建第二候选，已在
  `summary.json.not_run` 声明。同 core 允许侧由 `entries-depth-admit`（20,000 条目 + 16 层）覆盖；65 根
  拒绝的 `SearchRoots::new` 检查（先于访问夹具）仍待后续批次。
- **`inventory-bytes` 内容读取路径 not_run**：稀疏文件在元数据长度检查处拒绝，未实际读取 >2 GiB
  内容或验证累计读取触发的拒绝路径；稀疏文件未写满磁盘。
- **`-fla` not_run**：全部用例沿用任务指定等价参数 `-sub`，未单独跑 `-fla`。
- **RSS 硬上界 / 阻塞 I/O 可抢占性 not_run**：仅工作集轮询下界；无阻塞文件系统调用夹具。
- **WSL 实盘 Windows 固定根检查 not_run**：`verify.py` 在 WSL 上显式报告 `live.status=not_run`
  （不把不可读当通过）；Windows 上则重算固定根/物料/Runtime 实际摘要。

## 清理、验证与门禁

- 探针负责删除整个隔离工作目录（快照、夹具、候选 core、隔离 Cargo target、CLI 工作目录与缓存），
  清理范围覆盖预检失败。
  [cleanup.json](cleanup.json) 记录 `removed=true`、`fixture_root_removed=true`、
  `candidate_core_removed=true`、`snapshot_removed=true`、`target_removed=true`、
  `cli_work_removed=true`、`cli_admit_work_removed=true`、`leftover_temp_directories=[]`、
  `shared_cargo_target_dir=null`、`shared_target_reused=false`。前次中断目录
  `D:/Temp/xiao-r8-win-inventory-88754cbb`、探针烟测目录与构建备份 `D:/Temp/xiao-r8-build-backup`
  均在收尾时删除；仓库内仅新增本证据目录。
- 证据目录单文件均小于 1 MiB，文本和日志均为 LF。核验器按 `summary.json` 的产物索引和辅助文件索引
  在收据目录内读取文件，复用同一份字节检查摘要和内容。格式 1 保留历史脚本的 Git 字节约束，
  FIX16、FIX17 日志分别与 `a0a101b4`、`497c232c` 的 Git 原件逐字节比对，说明文档和回归脚本的摘要
  固定在核验器内。格式 2 以可信检出的脚本为准，逐一核对收据中的脚本字节与所记摘要。
  两种格式均核对收据中的 `verify.py` 与实际运行的核验器。 [summary.json](summary.json)
- `verify.py`（[Windows 日志](verify-windows.log) / [WSL 日志](verify-wsl.log)）离线重算 Git 归档、
  候选清单、固定根库存、基线/允许侧身份规范 JSON 与 CLI 发布 token、缓存 success.json/artifact、
  拒绝保护状态与 `summary.json.artifacts` 索引；Windows 另实盘重算 4 固定根 668 节点/665 文件/955,074,140 B、
  95 固定物料、Runtime 源码摘要并确认运行目录已删除；WSL 对实盘项报告 `not_run`。
  - FIX16 Windows 核验退出 0，`offline.status="ok"`、`live.status="ok"`。WSL 核验退出 0，
    `offline.status="ok"`、`live.status="not_run"`。两者均核验六个用例和 41 项原收据产物摘要。
    [Windows 日志](verify-fix16-windows.log) · [WSL 日志](verify-fix16-wsl.log)
  - Git 核验比较当前及收据检出提交与 `23fb94a5` 的生产输入差异。`--skip-git-status` 跳过工作树扫描，
    提交比较与归档重算照常执行。格式 1 的历史 CRLF 清单摘要绑定 `d9ef20cb`，等价的 LF 或 CRLF
    工作树均可核验。
- `verify-regressions.py`（[Windows 日志](verify-regressions-windows.log) / [WSL 日志](verify-regressions-wsl.log)）
  在临时副本上重放 27 项篡改/反例（含 `-O` 入口拒绝、归档摘要、候选清单字段、拒绝阶段、CLI
  stderr/stdout token、身份文件、缓存记录、夹具摘要、固定根条目改名/缺失、保护身份、清理标志、
  CRLF 日志、未索引/多余/缺失文件等）；Windows 与 WSL 均输出 `27 cases met their expected results`、
  退出 0，`valid-copy` 基线副本退出 0。FIX16 加入 C55–C63 的反例、等价 LF 检出和预检失败清理对照。
  [Windows 回归](verify-fix16-regressions-windows.log) · [WSL 回归](verify-fix16-regressions-wsl.log)
- FIX17 在 Windows 和 WSL 各重放 58 项，包含收据外清单、日志缺失或改写、格式 2 响应和请求 ID
  同时换位、历史清单摘要改写。格式 2 在发出请求前绑定用例 ID，格式 1 沿用原始响应。
  两平台语法检查的字节码均写入临时目录并自动清理。
  [Windows 核验](verify-fix17-windows.log) · [WSL 核验](verify-fix17-wsl.log) ·
  [Windows 回归](verify-fix17-regressions-windows.log) · [WSL 回归](verify-fix17-regressions-wsl.log) ·
  [语法与门禁](verify-fix17-gates.log)
- FIX19 将历史脚本、固定摘要与归档日志约束限定于格式 1。Windows 和 WSL 各重放 76 项，原有 67 项
  保持预期结果。新增隔离 LF 检出对照，分别给 `prepare.py`、`verify-regressions.py` 追加注释后，
  输入检查与脚本、摘要一致的模拟格式 2 收据通过；脚本或摘要不一致、格式 1 改写均退出 1。
  格式 2 对照使用模拟收据，六例 CLI 结果沿用归档。本轮核验与回归结果由脚本 stdout 输出。
- 门禁：[check-docs.log](check-docs.log)、[check-usedocs.log](check-usedocs.log)、
  [check-layout.log](check-layout.log) 均为退出 0 且记录`通过：未发现 A0 规则问题。`；
  [diff-check.log](diff-check.log) 为空；[python-syntax-windows.log](python-syntax-windows.log)、
  [python-syntax-wsl.log](python-syntax-wsl.log) 为空（Windows 与 WSL `py_compile` 四个脚本均退出 0）；
  [git-head.log](git-head.log)、[git-status.log](git-status.log) 记录 HEAD 与仅新增本证据目录及既有
  `.codex-tmp/` 的 `git status`（`git diff --check` 无输出）。
  FIX16 的两平台语法检查与仓库门禁见 [本轮日志](verify-fix16-gates.log)。

## 文件清单

- 脚本： [probe.py](probe.py)、[prepare.py](prepare.py)、[verify.py](verify.py)、
  [verify-regressions.py](verify-regressions.py)、[Bun 请求 ID 预加载脚本](request-id.ts)
- 说明与汇总：[README.md](README.md)、[commands.md](commands.md)、[summary.json](summary.json)、
  [cleanup.json](cleanup.json)、[candidate-windows.json](candidate-windows.json)、
  [fixed-roots.json](fixed-roots.json)、[build-command.txt](build-command.txt)、[windows-core-build.log](windows-core-build.log)
- 用例原始证据：每个用例 `<case>.fixture.json`、`<case>.stdout.log`、`<case>.stderr.log`、
  `<case>.run.stdout.log`、`<case>.run.stderr.log`；成功用例
  `baseline-miss.identity.json`、`baseline-hit.identity.json`、`baseline-miss.success.json`、
  `baseline-hit.success.json`、`entries-depth-admit.identity.json.gz.b64`、
  `entries-depth-admit.success.json.gz.b64`（压缩+base64 仅因原始 JSON 超 1 MiB，解码后即规范 JSON）。
- 日志与门禁：`check-docs.log`、`check-usedocs.log`、`check-layout.log`、`diff-check.log`、
  `git-head.log`、`git-status.log`、`python-syntax-windows.log`、`python-syntax-wsl.log`、
  `verify-windows.log`、`verify-wsl.log`、`verify-regressions-windows.log`、
  `verify-regressions-wsl.log`。
