# 23C-64M：真实 >64 MiB 输入 IR 的 CLI 拒绝证据

分支 `codex/23a-ollvm-probe`，证据提交 HEAD `727d4ea8`（执行基线 `12bacfe6`）。本批仅构造语料、实际运行 Bun CLI、记录与清理；不改产品/限额/插件/清单/SDK/Runtime/ABI/协议/权限/根 README，不改旧证据；执行期间未 commit/push，本证据目录由 `727d4ea8` 提交入库。固定候选 core/manifest/SDK/插件全部复用既有 23C 本地路径，未重建大件。

## 结论

**真实结果：Windows 与 WSL 均已完成实际拒绝，不是 `not_run`。**

确定性生成器 `gen-huge-xiao.py` 生成真实 `.xiao` 源码，plain `-O0 --emit-llvm` 的实际 LLVM IR 文本略超 64 MiB；随后实际 CLI 以 `-O0 -fla --obf-seed 1` 构建时，在两个平台均：

- exit `2`，`type=error`，`code=X11-CLI-OBF-007`，`phase=input-ir-size`；
- 不是摘要/工具预检 `X11-CLI-OBF-003`（预检已通过后才到达 `input-ir-size`，见 `core/rust/crates/xiao-codegen-llvm/src/obfuscation.rs` 中 `tools::preflight` 之后、`input.len() as u64 > process::IR_BYTES` 的检查）；
- 不是超时/预算 RSS：stage 不是 `time-or-memory-budget`，拒绝构建耗时约 32–34 s（<300 s），采样进程树峰值 <1 GiB（见下表）；且 `input-ir-size` 发生在任何 `tools.run` 之前，未启动 opt/plugin/clang；
- 不是 128× 触发：`input-ir-size` 在 optimize/plugin/final IR/`check_ir_size` 之前；本次未生成 final IR，growth ratio 为 `null`，stage 不是 `ir-growth-or-size`；
- 旧 EXE 字节与 SHA-256 保持不变，且拒绝后仍可运行输出 `7\n`；
- 无新 IR/BC 文件、无成功缓存（`.xiao-cache/xiao.obfuscation.v1` 前后均不存在）、无 `.xiao-obf-*` staging 残留；
- 大源码/IR/EXE 只在隔离临时目录中生成，已由 `cleanup.py` 清理，证据目录单文件均 <1 MiB。

## 生成器与参数

`gen-huge-xiao.py` 确定性写出 UTF-8/LF 源码：首行 `x = 0`，随后重复 `N` 行 `x = x + 1`（无随机/时间输入）。该程序走动态值 lowering，每条语句展开约 2.2–2.5 KiB LLVM 文本（source-map、受检二元运算、错误路径和释放路径），因此约 270–294 KiB 源码即可得到略超 64 MiB 的 plain IR。

- **Windows**：`N=27000`，源码 270,006 字节，SHA-256 `c792b386f396db3e27d02f954307640d914120e3652806a2c7e737ed47d6ec18`。
- **WSL**：`N=29400`，源码 294,006 字节，SHA-256 `ca0bcf667909d48e3daf5a7cf2dcc940870ccc3a3c2e4bd28cf5bd14b8edf148`。
- 校准记录：同一份 27000 语句源码在 WSL 上 plain IR 为 61,591,826 字节（低于 64 MiB，故未作为最终 WSL 语料；该中间测量仅用于调参）。同 N 下 Windows plain IR 为 67,173,535 字节（1,485,179 行），WSL 为 61,591,826 字节（1,350,174 行），Linux/WSL 目标每条语句少约 5 行（目标相关 lowering 差异），因此 WSL 调至 29400 后以 +10,019 字节刚好超过输入上限。这是目标差异调参，不是放大/限额变更。

生成器命令（两边相同形状，仅 `--statements`/输出路径不同）：

```text
python gen-huge-xiao.py --statements 27000 --out D:/Temp/23c64m-probe-win/huge-27000.xiao
python3 gen-huge-xiao.py --statements 29400 --out /root/23c64m-probe/huge-29400.xiao
```

探针在运行中直接调用同一 `gen-huge-xiao.py` 的 `generate()`，并记录生成器脚本 SHA-256。

## 实际运行命令

Windows（实际 Bun 1.4.5 路径 `C:/Users/xiaoc/.bun/bin/bun.exe`）：

```text
python docs/DevDocs/assets/23c/entry-20261215/ir-64m/probe-ir-64m.py ^
  --core D:/Temp/23c4a-core.exe ^
  --runtime D:/project/Xiao/Xiao/core/rust/target/release/xiao_runtime.lib ^
  --sdk D:/LLVM23-full/clang+llvm-23.1.7-x86_64-pc-windows-msvc ^
  --manifest D:/project/Xiao/Xiao/core/rust/crates/xiao-codegen-llvm/src/obfuscation/windows.json ^
  --work D:/Temp/23c64m-probe-win ^
  --summary D:/project/Xiao/Xiao/docs/DevDocs/assets/23c/entry-20261215/ir-64m/windows/probe.json ^
  --platform-label windows --bun C:/Users/xiaoc/.bun/bin/bun.exe --statements 27000
```

WSL（Ubuntu 26.04，Python 3.14.4，Bun 1.4.5 路径 `/root/23b2-tools/bun-linux-x64/bun`）：

```text
wsl -d Ubuntu-26.04 -e /bin/bash -lc 'cd /root && python3 /mnt/d/project/Xiao/Xiao/docs/DevDocs/assets/23c/entry-20261215/ir-64m/probe-ir-64m.py \
  --core /root/23c4a-core \
  --runtime /root/23fix2-http/libxiao_runtime.a \
  --sdk /root/23fix-sdk/LLVM-23.1.7-Linux-X64 \
  --manifest /mnt/d/project/Xiao/Xiao/core/rust/crates/xiao-codegen-llvm/src/obfuscation/linux.json \
  --work /root/23c64m-probe \
  --summary /mnt/d/project/Xiao/Xiao/docs/DevDocs/assets/23c/entry-20261215/ir-64m/wsl/probe.json \
  --platform-label wsl --bun /root/23b2-tools/bun-linux-x64/bun --statements 29400'
```

探针内部实际执行的两条 Bun CLI（cwd 为各自隔离目录，`<source>` 为上述巨大源码，`<old>` 为旧 EXE 哨兵）：

```text
bun cli/ts/src/main.ts build <source> -o <plain-exe> -O0 --emit-llvm <plain.ll> --json
bun cli/ts/src/main.ts build <source> -o <old> -O0 -fla --obf-seed 1 --json
```

环境变量覆盖：`XIAO_CORE_PATH`、`XIAO_RUNTIME_LIBRARY`、`XIAO_CLANG`、`XIAO_LLVM_AS`、`XIAO_LLC`、`XIAO_OPT`、`XIAO_HOME=<work>/home`、`NO_COLOR=1`；固定候选与摘要记录在各平台 `probe.json` 的 `candidate` 中（Windows core SHA-256 `7d134117…424fda`、manifest `44eacb3e…edfd`、plugin `b3ac7b56…f3ea`；WSL core `0ce4ec10…34751d`、manifest `d7180166…6b736c`、plugin `c48b517f…6a8b5a`）。旧 EXE 哨兵由同源 `print(7)\n` plain 构建产生，拒绝前运行输出 `7\n`，拒绝后 SHA/字节/运行结果一致。

候选 core 行为源与构建 SHA：本批复用固定 128× core，完整 SHA-256 为 Windows `7d1341178ae5bbdbf111db6315c6b739d2cf6e332f89a10fc84c16338a424fda`、WSL `0ce4ec10444ab437ebe908bd7e2c19a04f2959707590f80bc5cc26fc0c34751d`，与 [perf-128-revalidation](../perf-128-revalidation/aggregate.json) 记录的 core 一致（该批入口 HEAD 为 `4a0f2f8f`，使用 4A 保存的固定 128× core），也即 [v6-core-build.json](../tls-cancel/crypto-cli/v6-core-build.json) 标注的 `v5_core_sha256`。该 core 的行为来源为 `2b1408ac`（128× IR 增长预算落地；对应 `obfuscation.rs` SHA-256 `d2c74eb9ec6d20107755487415a18a2198b21e3b41ca93ae7ff99b38fac2d88d`、`process.rs` `47821cd763f89c32d816f3046353207715369b70a2a2ddc2323f5bfb61768da9`、`tools.rs` `ae6bf04783f96fb26479b5ca4f4b840cce25b69df4c1950062d0f3bd96d6723d`，与 `4a0f2f8f` 产品树一致）。该 core 早于 v6 `6d90a9e3` 修复，故与 v6 重建 core（`9f14daf1…`/`764ff165…`）不同；本批按上述实际 SHA 核对 `probe.json`，未重建 core。

## 实测结果

| 项目 | Windows | WSL |
|---|---:|---:|
| 生成语句数 / 源码字节 | 27000 / 270,006 | 29400 / 294,006 |
| plain `--emit-llvm` IR 字节 | 67,173,535 | 67,119,026 |
| plain IR 超出 64 MiB（67,108,864） | +64,671（1.00096367×） | +10,162（1.00015143×） |
| 按产品 canonical/isolate 语义计算 input.ll 字节 | 67,173,392 | 67,118,883 |
| input 超出 64 MiB | +64,528（1.00096154×） | +10,019（1.00014929×） |
| startup main 字节 | 143 | 143 |
| plain 构建墙钟 | 53.063 s | 53.026 s |
| plain 构建采样树 RSS 峰值 | 1,995,583,488 B（clang 为主，见下） | 2,334,670,848 B（clang 为主，见下） |
| 混淆拒绝墙钟 | 33.969 s | 32.193 s |
| 混淆拒绝采样树 RSS 峰值 | 569,454,592 B（core 517,373,952 B + bun 等） | 745,275,392 B（core 689,786,880 B + bun 等） |
| exit / code / stage | 2 / `X11-CLI-OBF-007` / `input-ir-size` | 2 / `X11-CLI-OBF-007` / `input-ir-size` |
| final IR / growth ratio | `null` / `null` | `null` / `null` |
| 旧 EXE 字节/SHA 保持且可运行 | 是（1,024,512 B，`d05f351e…975bc`，输出 `7\n`） | 是（7,009,704 B，`f116be0d…ee0f1f3`，输出 `7\n`） |
| 新 IR / staging / 成功缓存 | 无 / 无 / 无 | 无 / 无 / 无 |
| 清理删除 | 14 文件 / 98,424,443 B | 12 文件 / 116,771,643 B |

IR 大小计算方式：plain IR 由实际 Bun CLI `-O0 --emit-llvm` 生成；探针按产品 `canonical_ir`（跳过 `; ModuleID =`、规范 `source_filename`、行用 `\n` 连接并补尾换行）与 `isolate_startup`（把 `define ... @main(` 到 `}` 拆为 startup）对同一 plain IR 文本精确重算 `obfuscation::build` 的 `input.len()`。两个样本的 plain 文本均无 ModuleID/source_filename/HTTP 改写行，重算的 canonical 字节数与 plain 文件字节数相等，且 `input + startup = plain`；差值即 startup main 的 143 字节。

关于 plain 构建 RSS >1 GiB 的说明：plain `--emit-llvm` 在实现上会先完成 clang 后端编译/链接再把 IR 落盘，因此该**诊断用 plain 构建**的 clang 阶段峰值约 1.86–2.17 GiB（进程树采样 1.996 GB / 2.334 GB），超过 1 GiB。这不是混淆构建的预算执行路径，也不是本批声称“单编译器 1 GiB 内”的对象；实际被拒绝的混淆构建在 `input-ir-size` 即返回，未启动 opt/plugin/clang，进程树采样峰值 569 MB / 745 MB（core 自身 517 MB / 690 MB）且墙钟 34 s / 32 s，均在 300 s / 1 GiB 预算内，未触发 `time-or-memory-budget`。本批未修改任何限额，并如实记录 plain 测量自身的资源开销高于 1 GiB。

RSS 为 50 ms 请求轮询的进程树求和下界（Windows `Toolhelp32` + `GetProcessMemoryInfo` 工作集；Linux `/proc/<pid>/status VmRSS` 求和，共享页在树内重复计入），实际间隔与峰值进程记录在 `probe.json` 的 `rss` 字段；短命子进程可能漏采，不是瞬时硬峰值证明。

## 拒绝位置与预期核对

- `core/rust/crates/xiao-codegen-llvm/src/obfuscation.rs`：`build()` 在 `tools::preflight(request, plan)` 与 `Staging::new` 后计算 `canonical_ir(native_link_text(&module))` 并 `isolate_startup`，随后 `if input.len() as u64 > process::IR_BYTES` 返回 `failure(7, "input-ir-size")`。因此本次拒绝发生在写入 `input.ll`、`input-verify`、默认优化、插件混淆、`output-verify`、`check_ir_size`、后端与发布之前。
- `core/rust/crates/xiao-codegen-llvm/src/obfuscation/process.rs`：`IR_BYTES = 64 * 1024 * 1024`，`IR_GROWTH_MAX = 128`，`check_ir_size` 仅在 final IR 生成后检查 `final_bytes > 64 MiB || final_bytes > input_bytes*128`。本次未到达该函数，`final_ir_bytes`/`growth_ratio` 留空；不声称观察了 `ir-growth-or-size`。
- 预检 `tools::preflight` 对固定 manifest/工具摘要、plugin/opt/clang 路径与不可变保护做校验；若失败会是 `X11-CLI-OBF-003` 等早期 stage。本次实际为 `X11-CLI-OBF-007/input-ir-size`，说明预检已通过。拒绝响应原始 JSON 见 `windows/obf.stdout.log`、`wsl/obf.stdout.log`（331 字节，exit_code 2）。

## 证据文件与清理

- `gen-huge-xiao.py`：确定性源码生成器（规则、默认 N 与输出 JSON）。
- `probe-ir-64m.py`：Windows/WSL 通用实际 CLI 探针；记录命令、候选身份、源码、plain IR、IR 大小分析、旧 EXE、缓存/目录快照、耗时、50 ms 进程树 RSS 采样与断言。
- `verify-ir-64m.py`：复核脚本；检查两平台 probe/cleanup、拒绝 code/stage、IR 超限与边距、旧产物/缓存/半成品、确定性源码复算、旧 23C 证据未改、证据目录文件 <1 MiB 且无大文件/`__pycache__`，生成 `verify.json` 与 `summary.json`。
- `cleanup.py`：只清理隔离临时工作目录并记录删除文件的大小/SHA；不触碰候选 core/runtime/SDK/manifest/plugin 与证据目录。
- `summary.json` / `verify.json`：聚合结果与逐项复核。
- `windows/`、`wsl/`：各含 `probe.json`、`cleanup.json`、`obf.stdout.log`、`obf.stderr.log`、`plain.stdout.preview.log`、`plain.stderr.log`、`sentinel.stdout.log`、`sentinel.stderr.log`。plain 构建 stdout 因每语句一条生命周期告警而很大（Windows 11,886,187 B；WSL 12,944,802 B），证据仅保留前 2048 B 预览、完整字节数与 SHA-256 记录在 `probe.json`；`obf` 响应很小已完整保留。所有证据文件单文件 <1 MiB；巨大源码/IR/EXE 未入库。
- 清理命令：

```text
python docs/DevDocs/assets/23c/entry-20261215/ir-64m/cleanup.py \
  --work D:/Temp/23c64m-probe-win \
  --out docs/DevDocs/assets/23c/entry-20261215/ir-64m/windows/cleanup.json
wsl -d Ubuntu-26.04 -e /bin/bash -lc 'python3 /mnt/d/project/Xiao/Xiao/docs/DevDocs/assets/23c/entry-20261215/ir-64m/cleanup.py --work /root/23c64m-probe --out /mnt/d/project/Xiao/Xiao/docs/DevDocs/assets/23c/entry-20261215/ir-64m/wsl/cleanup.json'
```

复核命令：`python docs/DevDocs/assets/23c/entry-20261215/ir-64m/verify-ir-64m.py`，结果 `passed=true`（见 `verify.json`）。文档门禁见 `docs-check.log`（`bun tools/repo-check/src/cli.ts docs`、`usedocs`、`layout`）。

## 未覆盖与边界

- 本批实际触发的是 **input-ir-size** 拒绝；未构造在 input ≤64 MiB 下经混淆放大到 >64 MiB 后触发 `ir-growth-or-size` 的真实成功/拒绝样本，因此 final IR 大小与 128× 真实语料仍未被本证据覆盖（既有长度级单测记录未改）。
- 未运行 macOS（缺本机 macOS 工具链/真机）；未做独立复审、发布签收或性能基准；未改产品限额、插件、清单、SDK、Runtime、ABI、协议或权限。
- 证据只记录本次单次实际执行与 50 ms 轮询 RSS 下界，不冒充五次性能统计或瞬时硬内存峰值证明。
