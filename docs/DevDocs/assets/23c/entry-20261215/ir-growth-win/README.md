# 23C-WIN-IR-GROWTH：Windows 实际触发 ir-growth-or-size（128× 分支，raw/final/canonical <64MiB）

分支 `codex/23a-ollvm-probe`、执行基线 HEAD `5a57a438`。本批只构造确定性小型分支语料、运行实际 Bun CLI、做独立 opt 诊断与调参记录、记录清理；不改产品/限额/插件/清单/SDK/Runtime/ABI/允许策略/根 README，不改旧证据，不 commit/push。固定候选 core/manifest/SDK/插件复用既有 23C 本地路径，未重建大件。

## 结论

**Windows 目标命中（128× 分支）**：真实 Bun CLI `xiao build <src> -o <out> -O0 -fla -bcf -sub --obf-seed 1` 返回 exit `2`、`X11-CLI-OBF-007`、stage **`ir-growth-or-size`**；**不是** `input-ir-size`、`time-or-memory-budget`、`memory-budget`、`X11-CLI-OBF-003`、`pass-budget-throttled`、`upstream-budget-skip`、`X11-CLI-OBF-008`。

独立 opt 重放（与产品完全相同 flags；校准样本已确认独立重放与产品 identity 摘要逐字节一致）测得：

- input IR（canonical 并隔离 startup）**212,668 B**（≈207.7 KiB；远低于 64 MiB，也低于推导上限 64MiB/128 = 524,288 B）；
- raw `obfuscated.ll` **31,784,339 B**（CRLF，372,579 行，均 < 64 MiB）；
- canonical 混淆 IR **31,411,740 B**（< 64 MiB）；
- final IR（canonical + startup 143 B）**31,411,883 B**（≈29.96 MiB；< 64 MiB，余量 35,696,981 B）；
- growth ratio **147.70385295×** > 128×；`input*128 = 27,221,504 B`，final 超出 128× 阈值 **4,190,379 B**；
- 因此 `process::check_ir_size(input.len(), final_ir.len())` 的条件 `final_bytes > 64 MiB || final_bytes > input_bytes*128` 中，**只有 128× 分支成立**（final/raw/canonical 均低于 64 MiB 硬上限，size 分支不成立），返回 `X11-CLI-OBF-007 / ir-growth-or-size`；
- 插件 report 干净：26 个 `expand{i}` + `xiao_entry` = 27/27 个必需函数全部有逐 pass 记录；`substitution` 变换 1 个函数（1 次，来自 entry 循环 `add i64`）、`bcf` 27/27（共 786 次）、`flattening` 27/27（共 27 次）；`budget_limited=0`、`skipped=0`、`function skip=0`，因此不是 `pass-budget-throttled` / `upstream-budget-skip` / `OBF-008`；
- 实际 CLI 墙钟 **21.954 s** < 300 s；50 ms 进程树 RSS 峰值 **219,324,416 B**（≈209.2 MiB，396 样本）< 1 GiB，不是 timeout/RSS 预算；
- 旧 EXE 字节/SHA 不变且仍输出 `7\n`；无新 IR/BC、无成功缓存、无 `.xiao-obf-*` staging 残留。

**Windows 结论（行尾与 size 分支）**：固定 Windows `opt.exe` 在本批实测输出 CRLF，`canonical_ir` 去 `\r` 后每行少 1 字节（本样本 raw-canonical=372,599 B；final=raw-372,599+startup 143）。因此在本批固定工具链/行尾与足够行数的样本中，若 `final > 64 MiB`，`raw` 往往也 `> 64 MiB` 并可能先被 `process.rs::run` 的 `.ll`/`.bc > 64 MiB` 扫描守卫以 `time-or-memory-budget` 拒绝（见旧证据 `ir-growth-64m` 的实际观察）；该结论不外推到其它工具链/行尾/阶段时序。本批只主张：本样本在 raw/canonical/final 均 < 64 MiB 时由 `final > input*128` 真实触发 128× 分支；不声称 Windows 触发了 size 分支。

## 生成器与确定性调参

`gen-expand-xiao.py` 确定性写出 UTF-8/LF 源码（默认 `functions=26`，源码 **1,927 B**，134 行，SHA-256 `5e4df2cc851fbf494de33af9be7bb6fcd7ae9d3f5d832d1aa7711e1c1fd4a594`）：

- 26 个小函数 `expand{i}(int x) -> int`：`if x > i return x; return 0`（1 个条件分支、2 条返回路径），为 BCF/flattening 提供合法分支结构；未从顶层调用的函数仍由 Xiao 编译并进入全部 pass 的逐函数记录。
- 顶层只有小循环 `for index in [0, 1, 2, 3] total = total + index; print(total)`：提供 substitution 的 `add i64` 候选，同时保持 xiao_entry 输入很小。
- 函数个数是确定性增长比旋钮：插件对每个函数施加近似固定的结构膨胀（输出约 1.2 MB/函数 vs 输入约 8 KB/函数，边际增长 >150×），函数越多，xiao_entry 固定开销被稀释越多，整体 ratio 越接近边际值。本批用 `sweep-growth-win.py` 实际测量（`tuning.json`）：

| functions | source B | input B | raw B | canonical B | final B | ratio | report clean |
|---:|---:|---:|---:|---:|---:|---:|:---:|
| 4 | 355 | 47,714 | 6,064,749 | 5,994,097 | 5,994,240 | 125.63× | 是 |
| 8 | 635 | 77,642 | 10,729,276 | 10,603,936 | 10,604,079 | 136.58× | 是 |
| 12 | 919 | 107,574 | 15,409,109 | 15,228,824 | 15,228,967 | 141.57× | 是 |
| 20 | 1,495 | 167,644 | 24,766,552 | 24,476,353 | 24,476,496 | 146.00× | 是 |
| 24 | 1,783 | 197,660 | 29,440,591 | 29,095,536 | 29,095,679 | 147.20× | 是 |
| **26（选中）** | **1,927** | **212,668** | **31,784,339** | **31,411,740** | **31,411,883** | **147.70×** | **是** |

选 26 是为了在 raw/canonical/final 均约 31.5 MiB（距 64 MiB 约 35.7 MiB 余量）的同时，ratio 比 128× 阈值高约 15.4%，给平台细节波动留安全边距；未使用接近上限的尺寸微调。

## 实际运行命令

Windows（Bun 1.4.5：`C:/Users/xiaoc/.bun/bin/bun.exe`）：

```text
python docs/DevDocs/assets/23c/entry-20261215/ir-growth-win/probe-ir-growth-win.py ^
  --core D:/Temp/23c4a-core.exe ^
  --runtime D:/project/Xiao/Xiao/core/rust/target/release/xiao_runtime.lib ^
  --sdk D:/LLVM23-full/clang+llvm-23.1.7-x86_64-pc-windows-msvc ^
  --manifest D:/project/Xiao/Xiao/core/rust/crates/xiao-codegen-llvm/src/obfuscation/windows.json ^
  --work D:/Temp/23c-win-ir-growth ^
  --summary D:/project/Xiao/Xiao/docs/DevDocs/assets/23c/entry-20261215/ir-growth-win/windows/probe.json ^
  --bun C:/Users/xiaoc/.bun/bin/bun.exe --functions 26
```

调参扫描（`tuning.json`，实际 CLI plain + 独立 opt；临时目录自清理）：

```text
python docs/DevDocs/assets/23c/entry-20261215/ir-growth-win/sweep-growth-win.py ^
  --core D:/Temp/23c4a-core.exe ^
  --runtime D:/project/Xiao/Xiao/core/rust/target/release/xiao_runtime.lib ^
  --sdk D:/LLVM23-full/clang+llvm-23.1.7-x86_64-pc-windows-msvc ^
  --manifest D:/project/Xiao/Xiao/core/rust/crates/xiao-codegen-llvm/src/obfuscation/windows.json ^
  --work D:/Temp/23c-win-ir-growth-sweep ^
  --out D:/project/Xiao/Xiao/docs/DevDocs/assets/23c/entry-20261215/ir-growth-win/tuning.json ^
  --bun C:/Users/xiaoc/.bun/bin/bun.exe
```

探针内部实际执行的 CLI 命令（cwd 为各自隔离目录，`<source>` 为生成源码）：

```text
bun cli/ts/src/main.ts build <source> -o <plain-exe> -O0 --emit-llvm <plain.ll> --json
bun cli/ts/src/main.ts build <source> -o <old-exe> -O0 -fla -bcf -sub --obf-seed 1 --json
```

独立 opt 诊断命令与产品 `obfuscation.rs` 完全一致：先 `opt -passes=default<O0> -S input.ll -o optimized.ll`，再插件 `opt -load-pass-plugin=<plugin> -passes=obfuscation,verify -obf-all=substitution(loop=1),bcf(prob=100,loop=1),flattening(minBlocks=2) -obf-pipeline-ordering=substitution,bcf,flattening -obf-seed=1 -obf-ir-budget-multiplier=128 -obf-deterministic -obf-verify -obf-report-json=report.json -S optimized.ll -o obfuscated.ll`（仅诊断，不冒充产品 CLI）。

清理、复核与文档门禁命令：

```text
python docs/DevDocs/assets/23c/entry-20261215/ir-growth-win/cleanup.py \
  --work D:/Temp/23c-win-ir-growth \
  --out docs/DevDocs/assets/23c/entry-20261215/ir-growth-win/windows/cleanup.json
python docs/DevDocs/assets/23c/entry-20261215/ir-growth-win/verify-ir-growth-win.py
bun tools/repo-check/src/cli.ts docs
bun tools/repo-check/src/cli.ts usedocs
bun tools/repo-check/src/cli.ts layout
```

文档门禁输出记录在 `docs-check.log`。

## 实测结果

| 项目 | Windows |
|---|---:|
| 源码字节 / SHA-256 | 1,927 / `5e4df2cc…4a594` |
| plain `--emit-llvm` IR | 212,811 B（8.360 s，RSS 148,193,280 B） |
| canonical 与 plain 相等 | 是 |
| startup main 字节 | 143 |
| 混淆 input IR（canonical+isolate） | **212,668 B**（< 64 MiB；< 512 KiB） |
| 独立诊断 optimized.ll | 283,889 B |
| 独立诊断 raw obfuscated.ll | 31,784,339 B / 372,579 行 / CRLF 372,579 |
| 独立诊断 canonical obf IR | 31,411,740 B |
| 独立诊断 final IR（canonical+startup） | **31,411,883 B**（< 64 MiB；距上限 35,696,981 B） |
| final / input 增长比 | **147.70385295×** |
| input×128 / final 超出阈值 | 27,221,504 / **+4,190,379 B（>128× 成立）** |
| raw-canonical 差值 | 372,599 B（CRLF 372,579 字节 + 20 B 规范化） |
| 插件诊断 27 函数、pass 变换 | sub 1/1、bcf 27/786、fla 27/27；clean=true |
| 诊断插件墙钟 / RSS 峰值 | 1.515 s / 129,236,992 B |
| **实际 CLI exit / code / stage** | **2 / `X11-CLI-OBF-007` / `ir-growth-or-size`** |
| 实际 CLI 墙钟 / 树 RSS 峰值（50 ms 采样） | 21.954 s / 219,324,416 B（396 样本，0 错误） |
| 旧 EXE 字节 / SHA-256 | 1,024,512 / `984e1b22…d8bf` |
| 旧 EXE 拒绝前后字节/SHA 保持、运行输出 | 是，`7\n` |
| 新 IR / staging / 成功缓存 | 无 / 无 / 无 |
| 清理删除 | 43 文件 / 44,092,382 B（主探针） |
| 校准 identity 匹配 source_ir/startup/final | 是，是，是 |

校准样本（`functions=1`，源码 145 B、SHA-256 `bcad1d2d…4e52d32`）由探针自动生成并实际 CLI 成功混淆（exit 0），读取 `.xiao-cache/xiao.obfuscation.v1/*/success.json` 的 identity，与独立 opt 重放的 input/startup/final 摘要逐字节比对：`hashes_match=true`（Windows：`cd9a0884…` / `785b06c0…` / `edd2c6ee…`；独立诊断 input 25,272 B → final 2,535,780 B，ratio 100.34×）。因此主样本的独立诊断 final/ratio 有产品 identity 校准支撑。

候选身份（`windows/probe.json` 的 `candidate` 记录完整 SHA-256）：core `7d134117…424fda`（23,000,576 B，行为源 `2b1408ac`）、manifest `44eacb3e…eedfd`（`23b-observer-v1`）、plugin `b3ac7b56…f3ea`、opt `60d43cb8…6a53`、runtime `359d8ba8…708e`（44,868,978 B）、Bun 1.4.5；与旧 23C 固定候选一致，未重建。

## 拒绝位置与分支区分

- `obfuscation.rs` 先做 `input.len() > 64 MiB` 的 `input-ir-size` 检查：本样本 input 212,668 B，远低于 64 MiB，未触发。
- `process.rs::run` 在 opt/插件/验证期间每 10 ms 轮询工作目录，若 `.ll`/`.bc` > 64 MiB 则杀进程树返回 `time-or-memory-budget`：本样本 raw 31,784,339 B、`obfuscated.ll` < 64 MiB，未触发；实际 CLI 也返回了 `ir-growth-or-size` 而非预算阶段，且墙钟 21.954 s < 300 s、RSS < 1 GiB。
- 插件 report 干净（无 `budget_limited`/skip/缺失函数，且三个 pass 均至少变换 1 个函数），`changed_report` 通过，排除 `pass-budget-throttled` / `upstream-budget-skip` / `OBF-008` / `OBF-003`。
- 到达 `process::check_ir_size(input.len(), final_ir.len())` 时：`final_ir = canonical_obfuscated + startup = 31,411,883 B`；`final <= 64 MiB` 为真，`final > input*128 (27,221,504)` 为真。**仅 128× 分支成立**，故真实 product 返回 `X11-CLI-OBF-007 / ir-growth-or-size`。

## 证据文件与清理

- `gen-expand-xiao.py`：确定性小型分支源码生成器（函数个数参数与形状说明）。
- `sweep-growth-win.py` / `tuning.json`：确定性调参扫描（4/8/12/20/24/26 函数，实际 CLI plain + 独立 opt；临时目录自清理）。
- `probe-ir-growth-win.py`：Windows 实际 CLI 探针；生成源码、sentinel、plain IR 测量、独立 opt 诊断、校准 identity 复现比对、实际混淆 CLI、50 ms 进程树 RSS、快照/旧产物/缓存/清理断言。
- `verify-ir-growth-win.py`：复核脚本；重放生成器校验源码摘要、检查 probe/cleanup/校准/调参/行尾与尺寸/分支排除/旧产物/缓存/staging、旧 23c 证据与产品树无改动、文件 <1 MiB 且无大文件/`__pycache__`/`.cmd`、docs 门禁日志，生成 `verify.json` 与 `summary.json`。
- `cleanup.py`：只清理隔离临时工作目录并记录删除文件大小/SHA；不触碰固定候选与证据目录。
- `summary.json` / `verify.json` / `docs-check.log`。
- `windows/`：含 `probe.json`、`diag.json`、`calibration-diag.json`、`cleanup.json`、`obf.stdout.log`、`obf.stderr.log`、`plain.stdout.log`、`sentinel.*.log`、`cal-*` 日志（全部 <1 MiB；原始大 IR/EXE 只在 `D:/Temp/23c-win-ir-growth` 生成，已清理不入库）。

清理结果：主探针 43 文件 / 44,092,382 B；调参扫描临时目录 126 文件 / 130,031,456 B（记录在 `tuning.json` 的 `temp_work`）。证据目录内无 `.xiao/.ll/.bc/.exe/.lib` 等大文件、无 `__pycache__`/`.pyc`、无 `.cmd`。

## 未覆盖与边界

- 本批任务为 Windows，未重跑 WSL/macOS；WSL 之前的 `ir-growth-64m` 证据仍只覆盖 `final>64MiB` 的 size 分支。
- 本批固定 Windows `opt.exe` 输出 CRLF 且行数足够时，`final>64MiB` 通常伴随 `raw>64MiB` 并可能先触发 `.ll` 守卫 `time-or-memory-budget`（`ir-growth-64m` 的实际观察）；该观察不外推至其它工具链/行尾/时序；本批不修改产品/限额/行尾策略，只主张 128× 分支命中。
- 源码为确定性合成的 26 个小型分支函数，未调用函数仍被编译并施加全部 pass，用来放大固定 pass 展开；不是伪造 IR，全部参数/SHA/尺寸由生成器、实际 CLI 与独立诊断记录。
- 单次实际 CLI 运行；RSS 为 50 ms 请求轮询的进程树下界（Windows WorkingSetSize），短命子进程可能漏采，不是瞬时硬峰值证明；产品内部 Job 内存/超时限制仍独立生效。
- 独立 opt 诊断只用于测量与校准；产品拒绝不写成功 identity/IR，主样本 final/ratio 为诊断值（校准样本的 source_ir/startup/final 摘要已与产品 identity 逐字节一致）。
- 未做独立复审、发布签收或性能基准；未改产品限额/插件/清单/SDK/Runtime/ABI/权限/根 README。

## 勘误

早期原始摘要/诊断 JSON 中保留的“任何 final>64MiB 必然先触 raw 守卫”全称表述超出实测范围，已收窄；见 [ERRATA.md](ERRATA.md) 与脚本生成文案更新（原始 JSON 作为历史记录不改写）。
