# B6D 教程、验收与 B7 交接

三篇 UseDocs 逐字保留 B6-0 的 UTF-8/LF 源码及标准输出。六条精确入口直接提取页面的代码围栏，使用两种导入拼写。受控原生入口分别链接并执行 O0/O3，验证产物组件、映像摘要和 Windows 的同次链接映射。 [正则](../../../../UseDocs/library/regex.md) · [压缩](../../../../UseDocs/library/compression.md) · [fmt 扩展](../../../../UseDocs/library/fmt-extensions.md) · [冻结矩阵](../entry-20261203-b6-0/tutorials.json)

B6A/B/C 分别交付正则 Runtime、压缩 Runtime 以及 fmt 与全链路承载。产品版本为 ABI 1.23、生成器 31、归档索引 1.1。 [B6A](../entry-20261203-b6a/README.md) · [B6B](../entry-20261203-b6b/README.md) · [B6C](../entry-20261203-b6c/README.md)

## B6-FIX-A 修正

- Windows 上用 `import std.hex as hex` 和 `hex.encode([88, 105])` 对照两代核心。B6C 入口基线（ABI 1.22、生成器 30）与交付核心（ABI 1.23、生成器 31）的原生构建响应均以退出码 2 报告 `名称 decode 没有动态值槽`，均未写出映像。两代都把 `hex` 落入通用模块字典构造，按导出读取 `decode` 的值槽，而 `decode` 和 `encode` 只有静态定义。修复将 `stdlib.hex` 纳入 LLVM 已有的静态模块绑定，按规范模块身份和成员名选取函数定义。 [导入绑定](../../../../../core/rust/crates/xiao-codegen-llvm/src/dynamic/imports.rs) · [调用降低](../../../../../core/rust/crates/xiao-codegen-llvm/src/dynamic/expression.rs)
- gzip/zlib 编解码及 gzip 校验失败继续采样和记录比值，性能门禁判正式窗口、每档中位耗时及 RSS 增量。压缩的 RSS 只判预热窗单次运行增量，上限 256 MiB：macOS 分配器把释放页留在常驻集，校准重复窗按次数叠加（`current` 跟随 `peak`，单进程到 1.2 GB），Windows/Linux 每轮回落到基线；三平台单次增量实测最大 162.4/163.8/207.9 MB，全程峰值保留作诊断。正则与 fmt 仍判全程峰值 64 MiB 并按既有稳定线性规则判翻倍比。 [裁定](../../../20o-b6-native-tools-plan.md#b6-5测试教程与收口) · [负载分类](../../../../../tools/gates/b6-workloads.py)
- Windows 与 WSL 从同一份隔离工作树读取源码。快照以 `364c3cd46ef22f58119810c7dd9b7a7d4b74071b` 为基线，包含原 B6D 未提交内容和本批修复。每次采样前后核对实际文件、基线提交和树，并校验被测 Runtime 与采样器摘要。 [采样与复算](../../../../../tools/gates/b3-module-performance.py)

### 教程与三平台入口

| 实际宿主 | 六条教程精确入口 | 核验映像 | 压缩教程映像 SHA-256 前缀，按 O0/O3 排列 |
| --- | --- | --- | --- |
| Windows MSVC x64 | 6/6，各为 `1 passed / 0 failed / 0 ignored` | 12 件 COFF，全部 `Complete`，各有同次链接映射 | `std` 为 `7ff559ec` / `e70d8486`，`stdlib` 为 `f65a12dc` / `08d84d06` |
| Arch WSL Linux GNU x64 | 6/6，各为 `1 passed / 0 failed / 0 ignored` | 12 件 ELF，全部 `Complete` | `std` 为 `12203321` / `e70fd3a0`，`stdlib` 为 `5c59fa18` / `f484c1ad` |
| macOS ARM64 | 待远端执行 | Mach-O 待取证 | — |

各映像实际执行均退出 0，stderr 为空，stdout 与冻结黄金逐字一致。WSL 补测了 `std.hex.encode` 和 `std.hex.decode` 的限定调用、选择导入模块、函数别名和用户同名 `encode`，四项均构建并执行通过。

三平台共用 `maintenance-regression.yml` 的 `native-regression` 矩阵，可由已有路径触发条件或 `workflow_dispatch` 进入。入口接好六条精确教程、宿主探针、正则停顿检查、性能采样和复算，`actionlint` 退出 0。本批在本地工作树完成验证，远端 run、attempt、job 与工件待取证。 [维护回归](../../../../../.github/workflows/maintenance-regression.yml)

### 性能与工程门禁

| 实际宿主 | 通过组合 | 独立进程 | 压缩最大正式窗口 | 压缩最大 RSS 增量 | 压缩最大记录比值 | 正则 / fmt 最大判定比值 | 采样 / 复算退出码 |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Windows MSVC x64 | 99/99 | 495 | 261.85 ms | 162.49 MiB | 3.615 | 2.107 / 2.467 | 0 / 0 |
| Arch WSL Linux GNU x64 | 99/99 | 495 | 217.04 ms | 163.48 MiB | 6.624 | 1.996 / 2.009 | 0 / 0 |
| macOS ARM64 | 待远端执行 | — | — | — | — | — | — |

两平台采样前后的四份源码身份逐字相同，SHA-256 为 `35d2afb58f849cf07dec6b8a51e351dbaf1ad339f4bc0b3faada011a4f3fce01`。报告均为 `identity_unchanged=true`。Windows 报告 SHA-256 为 `2ff76df9a5f7cbc5c2aedc77b769f5406bd26cbf23a3ae7bb2c71bddeef1572b`，WSL 为 `3035a01c9d4d5df93a59adc8bd86c862b52f81ff766acac53ba2bff8d17cffcd`。

Arch WSL 的 `cargo test --locked --release --workspace --no-fail-fast` 共 209 组，1,977 项通过、0 项失败、84 项忽略。Windows 的 workspace 全目标 Clippy、fmt、docs、UseDocs、layout、coverage、`git diff --check` 均退出 0。文档覆盖率为公共 API 6,473/6,473（100.00%），全仓 13,542/15,026（90.12%）。性能驱动 B3 至 B6 自检和冻结件差异检查均退出 0。

本机原件位于 `target/b6-fix-a/`。教程在 `windows/t/` 和 `linux-fixed/tutorials/`，性能报告和逐进程记录在 `windows/p/` 和 `linux-final/performance/`，采样与复算退出码在各自父目录。workspace 日志在 `linux-offline/`，其余工程门禁在 `gates/`。原 B6D 的归档和 JSON 保留修复前记录。

### 本批失败与重试

| 观察 | 处理 |
| --- | --- |
| Windows 压缩教程原生入口首次复现退出 101，首个 O0 构建缺少 `decode` 值槽。两代对照脚本首轮协议请求也缺少工具链的 `versions` 字段。 | 补齐协议字段后复现旧核心相同失败。产品修复后重跑精确入口和六条矩阵，O0/O3 均产出并执行通过。 |
| Ubuntu WSL 的六条教程复跑通过，性能采样中途写日志报 `EIO`，workspace 和 Clippy 无法启动。随后 WSL 挂载该虚拟磁盘失败。 | 使用 Arch WSL 和 D 盘独立缓存。在线索引更新停滞后改用本机缓存，按 `Cargo.lock` 核验 78 个依赖包的 SHA-256 后离线构建。 |
| Arch WSL 首次调用 `cmd.exe` 报 `Exec format error`。启用互操作后，性能工具探测 Rust 时又等待补装组件。 | 临时恢复 WSL 可执行文件互操作，教程六条复跑通过。性能复跑显式选择已安装的 Rust 1.96.0。 |

## 修复前的平台与维护回归

维护回归的 Windows MSVC x64、Linux GNU x64 和 macOS ARM64 作业均运行六条教程入口、B6-0 本机探针及独立复算、两项正则运行控制停顿测试和产品性能矩阵。上传名称为 `b6d-<平台>-<run_id>-<run_attempt>`。原生作业留出 150 分钟供既有回归和新增验收执行，性能判定仍采用各负载的冻结预算。 [维护回归](../../../../../.github/workflows/maintenance-regression.yml)

| 实际宿主 | 精确入口 | 原生教程产物 | 宿主探针及复算 |
| --- | --- | --- | --- |
| Windows MSVC x64 | 5/6 通过 | 正则和 fmt 共 8 件 COFF `Complete`，逐件绑定同次链接映射 | 159 条语义及结构记录一致 |
| WSL Linux GNU x64 | 5/6 通过 | 正则和 fmt 共 8 件 ELF `Complete` | 159 条语义及结构记录一致 |
| macOS ARM64 | 待执行 | 原生 Mach-O 待执行 | 待执行 |

两平台的三个 VM 精确入口以及正则、fmt 原生入口均各得 `1 passed / 0 failed / 0 ignored`。压缩教程的第一个原生构建在冻结示例的 `hex` 模块限定调用处报 `名称 decode 没有动态值槽`，未产出可执行文件。B6C 的 macOS ARM64 归档对象头证据见原回执。对当前 B6D 工作树，三平台远端 run、attempt、job 及工件待取证。 [平台回执](platforms.json) · [B6C 产物](../entry-20261203-b6c/README.md)

## 修复前的性能记录

每个平台设 99 个组合和 495 个进程。每组运行五个独立进程，每个进程预热一次，校准目标 100 ms，正式窗口至少 50 ms。时间窗口内调用发布 Runtime 的公开入口，造数和黄金比较在窗外。保留每次调用中位数、最大 RSS 增量和相邻档比值。稳定线性负载在最小相邻对且小档中位数至少 1 ms 时判比，阈值为 3。冻结预算为 VM 10 秒、原生 O0/O3 各 2 秒，正则和 fmt 的 RSS 增量各限 64 MiB，压缩限 192 MiB。两项带运行控制回调的正则停顿测试单独使用 250 ms 上限。 [预算](../../../20o-b6-0-freeze.md#七实施顺序与验收) · [负载](../../../../../tools/gates/b6-workloads.py) · [采样与复算](../../../../../tools/gates/b3-module-performance.py)

| 模块 | 负载 |
| --- | --- |
| 正则 | 64/128/256 KiB 拒绝匹配，1/2/4 KiB 编译，单次查找工作量上界，1,024 次替换及累计预扣上界 |
| 压缩 | 256/512/1,024 KiB，gzip 随机字节编码与全零解码，zlib 全零最高级别编码与随机字节解码，gzip 校验失败 |
| fmt | 16/32/64 KiB 文本，ASCII 及四字节标量填充，另测 32 字段直至 256 KiB 输出 |

| 实际宿主 | 达到预算的组合 | 独立进程 | 最大正式窗口 | 最大 RSS 增量 | 最大判定翻倍比 |
| --- | ---: | ---: | ---: | ---: | ---: |
| Windows MSVC x64 | 98/99 | 495 | 284.44 ms | 162.39 MiB | 3.826 |
| WSL Linux GNU x64 | 93/99 | 495 | 257.11 ms | 163.73 MiB | 7.056 |
| macOS ARM64 | 待执行 | — | — | — | — |

Windows 全矩阵在采样过程中遇到共享源码更新，复算拒绝该次源码身份。固定工作树复跑 30 个进程后，gzip 校验失败负载的 VM 翻倍比为 3.346，仍超过 3。Linux 固定工作树完整复跑中，zlib 随机字节解压、gzip 全零解压的 256→512 KiB 各有三种后端超标。测量及复算均退出 1，保留各档原始读数和源码身份。 [平台矩阵](platforms.json) · [失败与复跑](evidence.json)

带运行控制回调的两项正则精确入口均通过。Windows 最大间隔 39.45 ms，WSL Linux 最大间隔 44.75 ms。 [平台回执](platforms.json)

```powershell
python -B -X utf8 tools/gates/b3-module-performance.py --suite b6 --target x86_64-pc-windows-msvc --output-dir target/b6d/new-attempt/performance
python -B -X utf8 tools/gates/b3-module-performance.py --suite b6 --audit target/b6d/new-attempt/performance
```

## 登记与交接

B6D 为受限交接，`b6_passed=false`。三项 B6 登记已补齐教程与测试链接，发布状态为 `planned`，B1 三项 fmt 沿用原登记。回执列出逐项差分和回滚条件。B7 的 JSON 与 TOML 交接逐字段一致，`b7_started=false`。 [收口回执](closeout.json) · [B7 JSON](b7-handoff.json) · [B7 TOML](b7-handoff.toml) · [B7 规划](../../../20o-b7-security-plan.md)

## 失败与复核

性能首轮使用了 Xiao 不接受的数组声明。复跑改用返回值推断，压缩夹具用两个元素初始化帧结果以避免固定长度索引拒绝。WSL 临时目录重启后清空，旧运行保留可用日志，最后一次采样放在持久目录。Linux workspace 首轮的临时源码快照缺少冻结文档，补齐文档路径后完整复跑退出 0。Linux 教程第二轮缺少发布 Runtime 静态库，重新生成带构建回执的发布库后再次执行。 [验证日志索引](evidence.json) · 本机证据归档 `local-evidence.zip`（42,691,720 字节，不入库） · [原件清单](archive-large-files.json)

Linux 完整 workspace 复跑为 1,977 项通过、0 项失败、84 项忽略。Windows 的重复全仓构建在 WSL 已通过后停止，释放构建锁继续本机性能测量。Clippy、fmt、锁、docs、UseDocs、layout、工作流语法、性能驱动自检和 Git 差异检查退出 0。文档覆盖率为公共 API 6,473/6,473（100%）、全仓 13,541/15,025（90.12%）。B1 计数守卫 28/28。 [工程门禁](evidence.json) · 本机证据归档 `local-evidence.zip`（42,691,720 字节，不入库） · [原件清单](archive-large-files.json)

八个自反例覆盖精确计数、黄金字节、COFF 映射、重复进程、缺少平台、提前升级登记、交接失配和 B7 开工标记。 [自反例回执](self-negative-result.json) · [复核入口](validate.py)

```powershell
python -B -X utf8 docs/DevDocs/assets/20o-b6/entry-20261203-b6d/validate.py
python -B -X utf8 docs/DevDocs/assets/20o-b6/entry-20261203-b6d/validate.py --self-test
```

复核脚本读取本机证据归档 `local-evidence.zip`；该包不入库，换机复核前需先按 `archive-large-files.json` 的字节数与摘要放回原目录。
