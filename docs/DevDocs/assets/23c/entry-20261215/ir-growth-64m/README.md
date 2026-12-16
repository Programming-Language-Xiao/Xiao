# 23C-IR-GROWTH-64M：input<=64MiB 经混淆放大到 final>64MiB 的真实 CLI 拒绝

分支 `codex/23a-ollvm-probe`、执行基线 HEAD `ab84d569`。本批只构造语料、运行实际 Bun CLI、做独立 opt 诊断、记录与清理；不改产品/限额/插件/清单/SDK/Runtime/ABI/权限/根 README，不改旧证据，不 commit/push。固定候选 core/manifest/SDK/插件全部复用既有 23C 本地路径，未重建大件。

## 结论

**WSL（目标命中）**：真实 CLI `-O0 -sub -bcf -fla --obf-seed 1` 返回 exit `2`、`X11-CLI-OBF-007`、stage **`ir-growth-or-size`**。独立 opt 重放（与产品相同 flags，校准已逐字节对齐产品 identity）测得：

- input IR（canonical 并隔离 startup）**660,923 B**（≤64 MiB；位于建议 0.5–4 MiB 内）；
- final IR **67,108,923 B** = 64 MiB (67,108,864) **+59 B**，即 final 单独超过 64 MiB 硬上限；
- growth ratio **101.53818675×** ≤128×；`input*128 = 84,598,144 B`，final 低于 128× 上限 17,489,221 B，**不是 128× 分支**；
- 插件 report 干净：46/46 个必需函数全部有 sub/bcf/fla 记录，substitution 1 个函数变换（1 次）、bcf 46/46（共 1,448 次）、flattening 46/46（46 次）；`budget_limited=0`、`skipped=0`、`function skip=0`，因此不是 `pass-budget-throttled` / `upstream-budget-skip` / `OBF-008`；
- 不是 `input-ir-size`（input 660,923 B 远低于 64 MiB）、不是 `OBF-003`、不是 timeout/RSS（实际 CLI 墙钟 22.95 s < 300 s，50 ms 进程树 RSS 峰值 377,135,104 B ≈359.7 MiB < 1 GiB）；
- 旧 EXE 字节/SHA 不变且仍输出 `7\n`；无新 IR/BC、无成功缓存、无 `.xiao-obf-*` staging 残留。

**Windows（目标未命中，如实记录为部分结论）**：同一确定性源码、同一固定候选实际 CLI 返回 exit `2`、`X11-CLI-OBF-007`、stage **`time-or-memory-budget`**，**不是** `ir-growth-or-size`。独立 opt 重放测得 final IR **67,147,283 B**（>64 MiB +38,419 B）、ratio **97.14173719×** ≤128×，插件 report 同样干净；但 Windows 固定 `opt.exe` 写出 CRLF：raw `obfuscated.ll` 为 67,902,626 B（>64 MiB），且 raw-canonical=755,486 B > startup 143 B，在 `raw<=64 MiB` 约束下不可能有 `final>64 MiB`（窗口 -755,343 B）。`process.rs` 的 `.ll`/`.bc > IR_BYTES` 目录扫描守卫（10 ms 轮询）在 output-verify / `check_ir_size` 前把 `time-or-memory-budget` 返回，因此 Windows 没有到达 `check_ir_size`；本批**不声称 Windows 触发了 `ir-growth-or-size`**。旧 EXE 保持且可运行，无新 IR/缓存/staging；实际 CLI 墙钟 18.438 s、树 RSS 峰值 304,914,432 B ≈290.8 MiB。

总体：目标样本与 WSL 真实 CLI 拒绝已构造并证明；Windows 因固定 opt 行尾与 `.ll` 大小守卫被提前拒绝，属平台差异导致的部分覆盖。`verify.json` 记录全部检查通过（`passed=true`）；`summary.json` 聚合两平台指标与未覆盖项。

## 生成器与分支丰富形状

`gen-branchy-xiao.py` 确定性写出 UTF-8/LF 源码（默认 `blocks=22, pads=1, pad_shape=5, pad_name=pad0, tweak_chars=6944`，源码 13,081 B，SHA-256 `cbf5f522bd6a1b4ef263dfb159b9a417cf2773594fa9c58d525eceab8e3d7583`）：

- 22 组 `mix{i}(int left, int right) -> int` / `step{i}(int seed, int k) -> int`：if/else 比较、取模、加减与多返回路径，为 FLA/BCF/SUB 提供大量基本块与候选；每个函数约 259–298 条优化前 IR 指令，BCF 变换 31–32 个块、FLA 均生效。
- 1 个 `pad0(int x) -> int`（`if x > 0 return x - 1; return 1`）作为结构/尺寸微调单元。
- 顶层只有一个小 `for index in [0, 1, 2, 3]` 循环调用 `mix0`，再 `print(total)`：xiao_entry 基本块数保持低于 flattening 的 MaxBlocks 经 BCF 后上限，同时 for 迭代器产生 `add i64` 候选使 substitution 有 1 次真实变换。所有已定义函数（包括未从顶层调用的函数）仍被 Xiao 编译并进入 sub/bcf/fla 逐函数记录；固定候选 core 行为源为 `2b1408ac`（早于 `6d90a9e3`），旧 core 不接受 flattening 的 `too many blocks`/`too few blocks` 结构性跳过（会 `unsupported-skip`），因此必须保证每函数均有逐 pass 记录且无跳过（bcf/fla 变换 46/46；sub 仅变换 `xiao_entry`，1/46）。
- 末尾 `print("a" * 6944)` 是 1 字节粒度的确定性尺寸旋钮：字符串常量同时计入 input 与 final IR，在十进制位数不变区间内字符数 +/-1 使 canonical/final 字节数精确 +/-1。6944 B 仅占 input 约 1.05%（code-only 部分仍约 102× 增长）；用于把 WSL raw `obfuscated.ll` 精确落在 64 MiB - 64 B（canonical-20 + startup 143 → final 64 MiB +59 B）。

WSL 调参测量（独立 opt，与产品同 flags；均无 budget_limited/skip）：

| 形状 / 参数 | input B | raw obf B | final B | ratio |
|---|---:|---:|---:|---:|
| 22 组，无 pad，tweak=1 | 645,053 | 65,811,118 | 65,811,241 | 102.02× |
| 22 组 + pad(shape0: x-1/x+1)，tweak=1 | 655,368 | 67,137,708 | 67,137,831 | 102.44× |
| 22 组 + pad(shape1: x/1)，tweak=1 | 652,147 | 66,977,891 | 66,978,014 | 102.70× |
| 22 组 + pad(shape5: x-1/1)，tweak=0 | 652,077 | 67,075,981 | 67,076,104 | 102.87× |
| 22 组 + pad(shape5)，tweak=1 | 653,539 | 67,101,417 | 67,101,540 | 102.67× |
| 22 组 + pad(shape5)，tweak=7364 | 661,343 | 67,109,220 | 67,109,343 | 101.47× |
| **22 组 + pad(shape5)，tweak=6944（最终）** | **660,923** | **67,108,800** | **67,108,923** | **101.54×** |

Windows 平台 lowering 与 CRLF 差异使同源码 input=691,230 B、raw=67,902,626 B、canonical=67,147,140 B、final=67,147,283 B、ratio=97.14×；这也是两平台需要分别测量而非复用同一尺寸结论的原因。

## 实际运行命令

Windows（Bun 1.4.5：`C:/Users/xiaoc/.bun/bin/bun.exe`）：

```text
python docs/DevDocs/assets/23c/entry-20261215/ir-growth-64m/probe-ir-growth-64m.py ^
  --core D:/Temp/23c4a-core.exe ^
  --runtime D:/project/Xiao/Xiao/core/rust/target/release/xiao_runtime.lib ^
  --sdk D:/LLVM23-full/clang+llvm-23.1.7-x86_64-pc-windows-msvc ^
  --manifest D:/project/Xiao/Xiao/core/rust/crates/xiao-codegen-llvm/src/obfuscation/windows.json ^
  --work D:/Temp/23cg-final-win ^
  --summary D:/project/Xiao/Xiao/docs/DevDocs/assets/23c/entry-20261215/ir-growth-64m/windows/probe.json ^
  --platform-label windows --bun C:/Users/xiaoc/.bun/bin/bun.exe
```

WSL（Ubuntu 26.04，Python 3.14.4，Bun 1.4.5：`/root/23b2-tools/bun-linux-x64/bun`）：

```text
wsl -d Ubuntu-26.04 -e /bin/bash -lc 'cd /root && python3 /mnt/d/project/Xiao/Xiao/docs/DevDocs/assets/23c/entry-20261215/ir-growth-64m/probe-ir-growth-64m.py \
  --core /root/23c4a-core \
  --runtime /root/23fix2-http/libxiao_runtime.a \
  --sdk /root/23fix-sdk/LLVM-23.1.7-Linux-X64 \
  --manifest /mnt/d/project/Xiao/Xiao/core/rust/crates/xiao-codegen-llvm/src/obfuscation/linux.json \
  --work /root/23cg-final-wsl \
  --summary /mnt/d/project/Xiao/Xiao/docs/DevDocs/assets/23c/entry-20261215/ir-growth-64m/wsl/probe.json \
  --platform-label wsl --bun /root/23b2-tools/bun-linux-x64/bun'
```

探针内部实际执行的 CLI 命令（cwd 为各自隔离目录，`<source>` 为生成源码）：

```text
bun cli/ts/src/main.ts build <source> -o <plain-exe> -O0 --emit-llvm <plain.ll> --json
bun cli/ts/src/main.ts build <source> -o <old-exe> -O0 -sub -bcf -fla --obf-seed 1 --json
```

校准样本（`blocks=1, pads=0, tweak=1`，源码 373 B、SHA-256 `3818835f39996fb59e94eec7758fb9ac3042a8fab2d8e46fc2b80aca23b05529`）由探针自动生成并实际 CLI 成功混淆，读取 `.xiao-cache/xiao.obfuscation.v1/*/success.json` 的 identity，与独立 opt 重放的 input/startup/final 摘要逐字节比对，两平台均 `hashes_match=true`（见 `wsl/calibration-diag.json`、`windows/calibration-diag.json` 与 `probe.json` 的 `calibration`）。

独立 opt 诊断命令与产品 `obfuscation.rs` 完全一致：先 `opt -passes=default<O0> -S input.ll -o optimized.ll`，再插件 `opt -load-pass-plugin=<plugin> -passes=obfuscation,verify -obf-all=substitution(loop=1),bcf(prob=100,loop=1),flattening(minBlocks=2) -obf-pipeline-ordering=substitution,bcf,flattening -obf-seed=1 -obf-ir-budget-multiplier=128 -obf-deterministic -obf-verify -obf-report-json=report.json -S optimized.ll -o obfuscated.ll`（仅诊断，不冒充产品 CLI）。

## 实测结果

| 项目 | Windows | WSL |
|---|---:|---:|
| 源码字节 / SHA-256 | 13,081 / `cbf5f522…d7583` | 13,081 / `cbf5f522…d7583` |
| plain `--emit-llvm` IR | 691,373 B（8.985 s，RSS 154,955,776 B） | 661,066 B（1.973 s，RSS 236,670,976 B） |
| canonical 与 plain 相等 | 是 | 是 |
| startup main 字节 | 143 | 143 |
| 混淆 input IR（canonical+isolate） | **691,230 B**（<64 MiB） | **660,923 B**（<64 MiB） |
| 独立诊断 optimized.ll | 935,626 B | 877,752 B |
| 独立诊断 raw obfuscated.ll | 67,902,626 B / 755,466 行 / CRLF 755,466 | 67,108,800 B / 754,573 行 / CRLF 0 |
| 独立诊断 canonical obf IR | 67,147,140 B | 67,108,780 B |
| 独立诊断 final IR（canonical+startup） | **67,147,283 B**（64 MiB **+38,419**） | **67,108,923 B**（64 MiB **+59**） |
| final / input 增长比 | **97.14173719×** | **101.53818675×** |
| input×128 / 是否超 128× | 88,477,440 / 否 | 84,598,144 / 否 |
| raw-canonical 差值 / 可同时满足窗口 | 755,486 / -755,343（不可行） | 20 / 123（可行） |
| 插件诊断 46 函数、pass 变换 | sub 1/1、bcf 46/1448、fla 46/46；clean=true | sub 1/1、bcf 46/1448、fla 46/46；clean=true |
| 诊断插件墙钟 / RSS 峰值 | 3.829 s / 238,436,352 B | 2.525 s / 235,085,824 B |
| **实际 CLI exit / code / stage** | **2 / `X11-CLI-OBF-007` / `time-or-memory-budget`** | **2 / `X11-CLI-OBF-007` / `ir-growth-or-size`** |
| 实际 CLI 墙钟 / 树 RSS 峰值（50 ms 采样） | 18.438 s / 304,914,432 B（325 样本） | 22.95 s / 377,135,104 B（458 样本） |
| 旧 EXE 字节 / SHA-256 | 1,024,512 / `caf14c08…fcf4` | 7,009,704 / `7d915500…3c48` |
| 旧 EXE 拒绝前后字节/SHA 保持、运行输出 | 是，`7\n` | 是，`7\n` |
| 新 IR / staging / 成功缓存 | 无 / 无 / 无 | 无 / 无 / 无 |
| 清理删除 | 43 文件 / 84,637,962 B | 40 文件 / 120,742,104 B |
| 校准 identity 匹配 source_ir/startup/final | 是，是，是 | 是，是，是 |

校准样本细节：Windows input 52,256 B → final 4,404,907 B（84.29×），WSL input 48,915 B → final 4,400,848 B（89.97×）；实际 CLI 成功产出的 `source_ir_sha256`、`startup_sha256`、`final_ir_sha256` 与独立 opt 重放逐字节一致（Windows：`9a1a2e68…` / `785b06c0…` / `c6ca26a9…`；WSL：`61a80961…` / `785b06c0…` / `e8875ee7…`），因此主样本的独立诊断 final/ratio 不是仅靠脚本推算。

候选身份（`probe.json` 的 `candidate` 记录完整 SHA-256）：Windows core `7d134117…424fda`（23,000,576 B）、WSL core `0ce4ec10…34751d`（97,363,656 B）；manifest Windows `44eacb3e…` / WSL `d7180166…`；plugin Windows `b3ac7b56…` / WSL `c48b517f…`；opt Windows `60d43cb8…` / WSL `60d5f98d…`；runtime Windows `359d8ba8…`（44,868,978 B）/ WSL `f48d50cf…`（52,630,216 B）；Bun 均为 1.4.5。核心行为源 `2b1408ac` 与 23C-64M/perf-128 固定候选一致，未重建。

## 拒绝位置、分支区分与平台差异

- WSL：`obfuscation.rs` 的 `check_ir_size(input.len(), final_ir.len())` 计算 `final_ir = canonical_ir(obfuscated.ll) + startup`；`process.rs::check_ir_size` 条件为 `final_bytes > 64 MiB || final_bytes > input_bytes*128`。本样本 final=67,108,923 > 67,108,864，而 final 远小于 input×128=84,598,144，因此**只可能由 64 MiB 硬上限分支触发**（两分支同 stage `ir-growth-or-size`，但独立测量的 ratio≤128 排除了仅 128× 触发）。`input-ir-size` 检查（`input.len()>64 MiB`）未触发；`pass-budget-throttled`/`upstream-budget-skip`/`OBF-008` 也未触发（report 无 budget_limited/skip 且三个 pass 均有变换函数）。`process.rs` 的 `.ll>64 MiB` 扫描守卫未触发，因为 raw obfuscated.ll=67,108,800 ≤67,108,864；`output-verify` 读取该文件后到达 `check_ir_size`。
- Windows：固定 msys64 `opt.exe` 输出 CRLF。`canonical_ir` 用 Rust `str::lines()` 去 `\r` 并重写 `source_filename`，实测 raw-canonical=755,486 B（≈每行 1 B ×755,466 行 + 20 B）。若 raw≤64 MiB，则 final = raw -755,486+143 ≤64 MiB -755,343，绝不可能 >64 MiB；要 final>64 MiB 必须 raw>64 MiB，而 `process.rs::run` 的 `.ll/.bc > IR_BYTES` 目录扫描（见 `core/rust/crates/xiao-codegen-llvm/src/obfuscation/process.rs` 约 163-170 行）会在 output-verify 或 `check_ir_size` 之前返回 `time-or-memory-budget`（实际墙钟 18.438 s，RSS<1 GiB，排除 RSS/300s）。因此 Windows 的真实结果是“被 `.ll` 大小守卫提前以 `time-or-memory-budget` 拒绝”，不是 `ir-growth-or-size`；独立诊断只证明“若无该守卫，同一源码的 final>64 MiB 且 ratio≤128”，不宣称 Windows 到达了 check_ir_size。若要在 Windows 实际触发 `ir-growth-or-size`，只能走 final≤64 MiB 的 >128× 分支（本批目标明确要 final>64 MiB）或改产品/行尾策略（不允许，未改）。

## 证据文件与清理

- `gen-branchy-xiao.py`：确定性分支丰富源码生成器（参数、形状、1 字节尺寸旋钮说明）。
- `probe-ir-growth-64m.py`：Windows/WSL 通用实际 CLI 探针；生成源码、sentinel、plain IR 测量、独立 opt 诊断、校准 identity 复现比对、实际混淆 CLI、50 ms 进程树 RSS、快照/旧产物/缓存/清理断言。
- `verify-ir-growth-64m.py`：复核脚本；重放生成器校验源码摘要、检查两平台 probe/cleanup/校准/行尾窗口/分支排除/旧产物/缓存/staging、旧 23c 证据无改动、文件<1 MiB 且无大文件/`__pycache__`/`.cmd`、docs 门禁日志，生成 `verify.json` 与 `summary.json`。
- `cleanup.py`：只清理隔离临时工作目录并记录删除文件大小/SHA；不触碰固定候选与证据目录。
- `summary.json` / `verify.json` / `docs-check.log`。
- `windows/`、`wsl/`：各含 `probe.json`、`diag.json`、`calibration-diag.json`、`cleanup.json`、`obf.stdout.log`、`obf.stderr.log`、`plain.stdout.log`（约 100 KiB，原始告警完整 <1 MiB）、`sentinel.*`、`cal-*` 日志。大源码/IR/EXE 只在隔离临时目录生成，已清理不入库。

清理命令：

```text
python docs/DevDocs/assets/23c/entry-20261215/ir-growth-64m/cleanup.py \
  --work D:/Temp/23cg-final-win \
  --out docs/DevDocs/assets/23c/entry-20261215/ir-growth-64m/windows/cleanup.json
wsl -d Ubuntu-26.04 -e /bin/bash -lc 'python3 /mnt/d/project/Xiao/Xiao/docs/DevDocs/assets/23c/entry-20261215/ir-growth-64m/cleanup.py --work /root/23cg-final-wsl --out /mnt/d/project/Xiao/Xiao/docs/DevDocs/assets/23c/entry-20261215/ir-growth-64m/wsl/cleanup.json'
```

复核命令：`python docs/DevDocs/assets/23c/entry-20261215/ir-growth-64m/verify-ir-growth-64m.py`。文档门禁：`bun tools/repo-check/src/cli.ts docs`、`usedocs`、`layout`，记录在 `docs-check.log`。

## 未覆盖与边界

- **Windows 未触发目标 stage**：Windows 实际为 `time-or-memory-budget`（`.ll>64MiB` 守卫提前拒绝），未到达 `ir-growth-or-size`；因此 Windows 的 `ir-growth-or-size` 覆盖仍为未命中，仅独立诊断证明 final>64 MiB 且 ratio≤128×。WSL 已真实触发并排除 128× 分支。
- 未运行 macOS（缺本机 macOS 工具链/真机）；未做独立复审、发布签收或性能基准；未改产品限额/插件/清单/SDK/Runtime/ABI/权限/根 README。
- 样本使用一个 6,944 B 的末尾字符串常量作为透明 1 字节尺寸旋钮（同时计入 input 与 final；不含该旋钮的 code-only 形状在 WSL 已有约 102× 增长并接近 64 MiB），不是伪造 IR/绕过测量；生成器、实际 CLI 与独立诊断全程保留可复算 SHA 与参数。
- 每平台单次实际 CLI 运行；RSS 为 50 ms 请求轮询的进程树下界（Windows 工作集 / Linux `/proc` VmRSS 求和），短命子进程可能漏采，不是瞬时硬峰值证明；产品内部 Job/Linux 预算仍独立生效，WSL 能到达 `check_ir_size` 本身说明未触发内部超时/RSS。
- 独立 opt 诊断只用于测量与校准，不冒充产品；Windows 的 final/ratio 为诊断值而非产品 `check_ir_size` 观察值；WSL 的实际 stage 由产品 CLI 直接返回。
