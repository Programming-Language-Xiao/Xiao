# B7-FINAL 最终独立复审

**裁定：有阻断。** 2026-12-06（北京时间），小雪独立复审候选 `233720191efaac31887feecf5ae43c204d345e00`，tree 为 `f8a46ea72b3c821a1939da44f901e6a0034c0488`。三平台维护回归和 workspace gates 的最终作业状态均成功。B7 性能工件与候选源码的 VM 判据有冲突，冻结必测仍有缺口。五项 registry 与 UseDocs 均为 `planned`，本轮可升级模块为空。 [逐项裁定](review.json) · [身份与原件索引](identity.json) · [冻结 §五、§九](../../../20o-b7-0-freeze.md) · [B7-7 退出条件](../../../20o-b7-security-plan.md#b7-7安全审阅测试与收口)

## 阻断项

| 编号 | 核查结果与解除条件 |
| --- | --- |
| B7-FINAL-01 性能门禁身份 | 三平台 `performance/performance.json` 中所有 VM 倍增条目均记 `limit: 3.5`。候选中的 `DOUBLING_MAX["vm"]` 和星崽 2026-12-06 批准口径均为 3.0。原始样本复算最高 2.422，数值达到批准线。四个非 TLS 模块在本候选每平台仅采 32/64 KiB，缺应留档的 16 KiB 样本。需补同候选三平台的 16 KiB 记录及按 VM ≤3.0 执行的门禁产物，并解释或重取当前不一致的报告。 [批准记录](../../../20o-b7-closeout.md#性能冻结修订-22026-12-06) · [候选门禁](../../../../../tools/gates/b7-performance.py#L25) · [三平台字段和实测](identity.json) |
| B7-FINAL-02 TLS 必测 | 60,000 字节、六级中间 CA 成功，证书深度、缺链和坏签名负例有证据。70,000 字节分支在候选用例中未执行，夹具服务端先拒绝该链。客户端超长证书消息的拒绝、清退和预算归还仍缺直接证据。OpenSSL 4.0.4 回环和真实 Mozilla 根链是 7A Windows 历史实测，最终候选的 TLS 入站生产路径已有变化，仍需补绑定。 [最坏链用例](../../../../../core/rust/crates/xiao-runtime/src/tls/tests/evidence.rs#L287) · [7A 互操作](../entry-20261204-b7-7a/README.md#tls-正例) · [7C 证据](../entry-20261205-b7-7c-evidence/README.md) |
| B7-FINAL-03 中断与熵等待 | TLS 有根取消与会话期限竞争的两个顺序。五模块有检查点、错误顺序与清退回归。尚缺 B7 三平台在根取消和根截止同时可见时的完整产品证据，以及真实系统熵等待的独立计量与等待中断后零发布证据。性能报告的熵字段为包含系统取熵的整次操作耗时上界。 [冻结 §四、§八、§九](../../../20o-b7-0-freeze.md) · [CI 记录字段](../../../../../tools/gates/b7-performance.py#L198) |
| B7-FINAL-04 最终候选签收 | 从 SEC 差异复审候选到最终候选有生产 Runtime 改动。本次重审确认改动及其定向回归。既有 SEC-001 书面接受绑定的是 `8ca9d195` 的客户端和整核默认入口。待具名发布责任人登记并按最终产物确认接受范围。收口页还列有完整 RFC 8448 固定回放待处理，星崽与中枢需把不可回放的处置及验收口径写入最终签收。 [SEC 差异复审](../entry-20261204-b7-sec/README.md#b7-review-delta-差异复审) · [签收条件](../../../20o-b7-0-freeze.md#九向量与独立审阅) · [既有验收裁定](../../../20o-b7-closeout.md#验收裁定) |

## CI、工具链与产物身份

| 范围 | 实际产生证据的作业 | 教程和性能 ZIP | B7 串行证据 ZIP |
| --- | --- | --- | --- |
| Linux x64 GNU | [145746787914](https://github.com/Programming-Language-Xiao/Xiao/actions/runs/47543486046/job/145746787914)，attempt 1 | [15945300208](https://github.com/Programming-Language-Xiao/Xiao/actions/runs/47543486046/artifacts/15945300208) | [15944424021](https://github.com/Programming-Language-Xiao/Xiao/actions/runs/47543486046/artifacts/15944424021) |
| Windows x64 MSVC | [145776642606](https://github.com/Programming-Language-Xiao/Xiao/actions/runs/47543486046/job/145776642606)，attempt 2 | [15950180260](https://github.com/Programming-Language-Xiao/Xiao/actions/runs/47543486046/artifacts/15950180260) | [15949434567](https://github.com/Programming-Language-Xiao/Xiao/actions/runs/47543486046/artifacts/15949434567) |
| macOS ARM64 | [145776642890](https://github.com/Programming-Language-Xiao/Xiao/actions/runs/47543486046/job/145776642890)，attempt 2 | [15949062135](https://github.com/Programming-Language-Xiao/Xiao/actions/runs/47543486046/artifacts/15949062135) | [15949202093](https://github.com/Programming-Language-Xiao/Xiao/actions/runs/47543486046/artifacts/15949202093) |
| workspace gates | [145746787302](https://github.com/Programming-Language-Xiao/Xiao/actions/runs/47543486020/job/145746787302)，attempt 1 | fmt、全工作区 Clippy、锁、文档 / UseDocs / 布局 / 覆盖率、基准测试及驱动自检 | 作业成功 |

- [维护回归](https://github.com/Programming-Language-Xiao/Xiao/actions/runs/47543486046/attempts/2) 最终列表 6/6 成功。Linux 原生、Linux 默认工作区、Windows 产物大小及解析器与归档四个成功作业沿用首轮执行。最终列表的 Linux 原生 job `145776644614` 与首轮作业的时间一致，实际工件及日志绑定 `145746787914 / 1`。三个宿主日志逐个找到 B1 原生精确入口。Linux 默认作业命中 B1 VM 精确入口和 28/28 守卫。用例断言七库 20 入口与 17 项资源。受控 F10 测量选择为 0。 [Linux 默认作业](https://github.com/Programming-Language-Xiao/Xiao/actions/runs/47543486046/job/145746787901) · [B1 用例](../../../../../core/rust/crates/xiao-driver/tests/20o_b1_probe.rs)
- Windows 首轮 job `145746787834` 在完成第 7 步后丢失 runner 通信。原生构建及后续 B7 步骤无执行结论。macOS 首轮 job `145746787764` 在 B3-7F 的 `time/format-ms/8192/vm` 超冻结阈值，退出 1。同一 macOS 首轮的 B7 串行证据实际通过。两平台第二轮作业成功。 [Windows 首轮](https://github.com/Programming-Language-Xiao/Xiao/actions/runs/47543486046/job/145746787834) · [macOS 首轮](https://github.com/Programming-Language-Xiao/Xiao/actions/runs/47543486046/job/145746787764)
- 双锁按 Git 对象复算。工作区锁为 `bcd99652cad35fd81f02fcab219e4f5268155306a7041421a1d2a5bb0279f625`，基准锁为 `3dae0024138d33444017d08c42ce40380c66f064e0cc6321ae28206b91346d6c`。Linux/macOS 检出摘要与对象相同，Windows 两份 CRLF 检出字节的 SHA-256 均与换行转换一致。三平台为 Rust 1.96.0 / `ac68faa20` / LLVM 22.1.2。受控原生的外部 LLVM 实际为 Windows 23.1.6、macOS 23.1.6、Linux 18.1.3。初查工作树的 TLS 文件有 Git 状态标记，归一化 blob 与候选相同。本文以提交对象和 CI 检出为准。 [完整身份](identity.json)
- 三平台各有 10 个精确教程入口、10 次 VM 和 20 次原生 O0/O3。两种导入的源码、stdout、空 stderr、退出 0 和授权掩码均按冻结件复算。60 件原生教程校验均为 `Complete`。Windows 20 件 COFF 逐件匹配映像及同次链接 map 摘要。B7 原生预检、能力和版本用例在三平台运行。两代便携载体的 28 格回放和 4 格原生元数据复跑沿用 SEC 的已绑定范围。 [冻结教程](../entry-20261204-b7-0/tutorials.json) · [教程产物摘要](identity.json) · [两代载体回放](../entry-20261204-b7-sec/README.md#执行证据)
- Windows 把最终 Git 快照在隔离目录重建为普通发布静态库，SHA-256 为 `d2e6bc0e4011d369ac9afa16b4e0cdb26c8a36eb90fa42e503091b7c06b41cc1`。两份既有 C ABI 探针均退出 0，验证 1.24 / 16 字节槽 / 22 个入口、状态 0/1/2/3/6、句柄标签 24/25/26、缺能力零宿主读取及跨线程拒绝。取消返回状态 8 和 `X09-DRIVER-001`，保留旧槽 42、执行销毁，进程退出 2。探针链接本机重建库，CI 静态库摘要另列于身份清单。 [SEC C 探针](../entry-20261204-b7-sec/probes/c_abi.c) · [B7-6B C 探针](../entry-20261204-b7-6b/probe.c) · [探针日志摘要](identity.json)

## 冻结功能、压力与资源

| 检查 | 已核对的证据与范围 |
| --- | --- |
| 共用错误与能力 | 三平台 Runtime 日志命中能力先行、分配失败可重试、归属与代际及请求限额用例。缺位为 `X06-RUNTIME-026`，TLS 先查 `clock` 后查 `crypto`。错类型先于值域，长度先于元素扫描。跨线程 `010`、旧别名或异进程请求 `025`。本批能力位为 8，原生和 VM 共用内核。 [冻结契约](../../../20o-b7-0-freeze.md) · [载体及能力契约](../entry-20261204-b7-contract/README.md) |
| hash | 三平台冻结用例含 SHA-256/384/512 的 NIST 字节向量、空输入、上下界、算法和元素错误、分配与中断。与 HMAC 共用的固定种子语料覆盖三算法边界和 12 个生成长度。独立发布配置复跑含临时消息正常、分配失败、后端异常和复制中断的清零。 [向量](../entry-20261204-b7-1/README.md) · [语料及擦除回归](../../../../../core/rust/crates/xiao-runtime/src/crypto_tests.rs) |
| HMAC | RFC 4231 的三种完整标签与边界、坏密钥长度、标签长度错误和合法长度的内容不符均有覆盖。验签独立按长度校验后调用 `subtle::ConstantTimeEq`。复核三平台 CI 的 32 KiB O0/O3 共六件原生映像，均实际进入比较函数。内存访问按下标顺序，`sete` 或 `cset` 累积匹配位，循环分支取决于长度。此观察覆盖指定产物的比较路径。 [冻结向量](../entry-20261204-b7-2/README.md) · [实现](../../../../../core/rust/crates/xiao-runtime/src/hmac/mod.rs#L67) · [映像与反汇编摘要](identity.json) |
| CSPRNG 与句柄 | 三平台教程和冻结用例验证真实系统源、长度及销毁。故障夹具覆盖短读、完全与部分失败、并发槽、无授权零调用及中断后零交付。Windows 系统源入口来自 `BCryptGenRandom` 及系统回退，Linux 为 `getrandom(2)`，macOS 为 `getentropy`。唯一 Linux fork 门禁实跑 11 项拒绝检查，子进程拒绝继承请求和句柄、新请求可用、父进程可继续。熵等待范围见 B7-FINAL-03。 [系统源及夹具](../entry-20261204-b7-3/README.md) · [Linux fork 日志入口](identity.json) |
| AEAD | RFC 8439 固定密钥及 nonce 对照覆盖密文、完整 tag、明文和拼接。冻结测试覆盖 auto 与 caller 两模式、重复和倒退 nonce、次数与字节分向额度、预约后失败或取消的消耗、短帧及错误 AD/nonce/tag、统一 `AEAD_AUTH_FAILED` 和零部分明文。固定种子语料执行 24 个用例。 [B7-4 回执](../entry-20261204-b7-4/README.md) · [AEAD 契约](../../../../../core/rust/crates/xiao-runtime/src/aead/tests.rs) |
| TLS 的认证和状态 | 三平台冻结用例覆盖证书链、非信任根、过期、DNS SAN/主机名、协议、ALPN 缺失或不匹配、分片、EOF 截断、背压、清退和绝对会话期限，另有 ABI 队列与期限回归。TLS 固定语料为 24 个记录案例和 8 个证书深度、缺链、坏签名等案例。 [B7-5 回执](../entry-20261204-b7-5/README.md) · [TLS 冻结用例](../../../../../core/rust/crates/xiao-runtime/src/tls/tests.rs) |
| 128 MiB 总预算 | 四条 TLS feature 用例在三平台均通过，显式 `--test-threads=1`。压力用例实际持有多个请求的 TLS 会话、AEAD 操作和 Secret，在两条会话同时填满收发队列，压满 134,217,728 字节，核对拒绝、失败归还、重试与最终归零。Windows 同候选发布配置补录 32 个 TLS 会话、12 个 AEAD 操作、49 个 Secret 及 2,097,152 字节失败回收。 [压力源码](../../../../../core/rust/crates/xiao-runtime/src/tls/tests/evidence.rs#L391) · [串行用例原件及本机复跑](identity.json) |
| 最坏链与 RFC 8448 | 三平台已执行 60,000 字节体、6 级中间 CA 和 2 MiB 私有堆增量断言。Windows 发布配置实测飞行 60,370 字节、私有堆峰值 433,336 字节、整轮 feed 1,326 µs。TLS 临界片的根取消或会话到期均失败关闭。RFC 8448 §3 的 196 字节 ClientHello 与 90 字节 ServerHello 负载 SHA-256 逐个匹配并通过消息类型解析。真实客户端与固定转录的 ClientHello 会话身份不同，固定服务端飞行返回 `TLS_FAILED`。记录 `replay=unavailable`，完整密钥调度回放待书面处置。 [RFC 来源及双摘要](../entry-20261204-b7-0/vectors/sources.json) · [逐项脚本](../../../../../core/rust/crates/xiao-runtime/src/tls/tests/evidence.rs#L229) |

Windows 补测首轮因隔离快照遗漏其他 Runtime 单测引用的旧夹具，编译退出 101。补齐同一 Git 对象的夹具后，发布配置串行精确范围 18/18 通过。输出中有被测试捕获的后端异常，最终退出 0。三平台证据门禁的 CI 产物使用默认测试配置，保留四条测试逐项结果。 [补测命令、读数与摘要](identity.json)

## 性能修订 2

三平台共 99 组、495 个独立进程。每组五个进程，均验证黄金、预热、进程计时、RSS 与宿主调用上界。HMAC 每轮计签名和验签，AEAD 每轮计封装和开封。TLS 保有单独的 4/8/16 KiB 合法分片档。表中比率由原始 stdout 的操作时间和迭代数复算。 [三平台原始报告索引](identity.json) · [B7-7C 性能回执](../entry-20261205-b7-7c-perf/README.md)

| 平台 | 32→64 最大比率 原生 / VM | TLS 两对最大比率 | 组 / 进程 | 最大批耗时 / 宿主调用上界 | AEAD 最大 RSS 增量 |
| --- | ---: | ---: | ---: | ---: | ---: |
| Windows | 2.188 / 1.980 | 2.179 | 33 / 165 | 0.456 s / 3.971 ms | 21.902 MiB |
| Linux | 3.318 / 2.422 | 1.997 | 33 / 165 | 0.457 s / 2.712 ms | 27.234 MiB |
| macOS | 2.784 / 2.270 | 2.009 | 33 / 165 | 0.374 s / 1.814 ms | 46.531 MiB |

批准线为非 TLS 的 32→64 KiB、原生 ≤3.5、VM ≤3.0，非 TLS 16 KiB 仅留记录。当前报告的 VM 判据冲突和 16 KiB 留档缺项见 B7-FINAL-01。旧性能波动和 macOS AEAD 的 16 MiB 单项 RSS 余量仍是书面处置。所选最终样本均在原 RSS 阈值内。完整宿主调用上界含调度和熵调用，真实熵等待需要独立观察。 [批准](../../../20o-b7-closeout.md#性能冻结修订-22026-12-06) · [RSS 接受](../entry-20261204-b7-7a/README.md#性能与-rss) · [原始口径](../../../../../tools/gates/b7-performance.py#L197)

## SEC 差异、责任与依赖

- `8ca9d195..23372019` 的 `d04839bb` 修改了 `operation_control.rs`、`crypto.rs` 和 hash、HMAC、AEAD、TLS 四个生产内核。已复核不可变已校验字节的借读、1,024 项检查点累计、顺序及输出发布，AEAD 的 nonce/额度预约和失败清退，TLS 入站 staging 和队列交付。Runtime 清单新增测试目标和 `b7-evidence` 测试特性，双锁、TLS 配置、包管理依赖和 stdlib 入口一致。SEC-002 按既有差异复审为 **CLOSED**，最终候选的三平台清零回归与本机发布复跑均通过。 [原差异复审](../entry-20261204-b7-sec/review.json) · [生产改动](https://github.com/Programming-Language-Xiao/Xiao/commit/d04839bb3c3083d3ae2eced9a62278c5445062d1) · [分块和暂存](../../../../../core/rust/crates/xiao-runtime/src/crypto.rs#L92)
- SEC-001 仍为 **ACCEPTED** 的中危残余风险。星崽负责产品裁定，中枢负责跟踪与整改，截止以 2026-12-31 北京时间与下一依赖刷新批取较早者。变更 ureq 或日志策略、产品引入 logger、相关上游安全公告均触发复审。三平台独立 Runtime 为 `ring,std`，整核、工作区、基准经 `xiao-package → ureq 3.4.2 → rustls` 合并 `tls12,logging`。产品 B7 客户端只协商 TLS 1.3，宿主放行相应 trace 时仍可能记录验证前的对端证书链。具名发布责任人须核对最晚期限，并对最终默认入口及接受范围签收。 [书面接受与触发条件](../entry-20261204-b7-sec/README.md#b7-sec-001-残余风险已书面接受accepted) · [整改记录](../../../20o-b7-closeout.md#sec-001-整改)
- 两份 Git 锁用 cargo-audit 0.23.0 重扫。B7-7B 的 `8dd68b7c` 快照及审阅时上游 `7720381b` 快照均对两锁返回 0 条漏洞、0 条提示。重新读取 crates.io sparse index，对 80 个去重精确版本逐一匹配锁内校验和且 yanked 为 0。B7-7B 的 164 份原文许可逐项复算，与同双锁清单一致。每锁 9 个处于三目标构建图外的 registry 项仍纳入双锁核对。Mozilla 根快照、ring provider 和排除 vendored OpenSSL 对照的原裁定继续适用。 [较早终审和许可证](../entry-20261205-b7-7b/logs-summary.md#依赖终审) · [本次双锁扫描](identity.json) · [RustSec 上游快照](https://github.com/RustSec/advisory-db/commit/7720381ba9643c278c87f0a39c94c5e129d1522d)

## 登记边界与签收

本轮可升级范围为空。解除阻断并完成具名签收后，由中枢依据最终证据只升级下表已审范围。 `std.*` 是对应 `stdlib.*` 的导入别名。 [registry](../../../../module-registry.json) · [五模块登记与签收条件](review.json)

| 模块 | 后续可签收范围 | 继续排除 |
| --- | --- | --- |
| `stdlib.hash` | 整块 SHA-256/384/512，摘要及小写十六进制 | 流式、隐式编码、MD5/SHA-1、口令派生 |
| `stdlib.hmac` | 整块 SHA-256/384/512，完整标签、长度先行和常量时间比较 | 截断、流式、密钥导入和导出 |
| `stdlib.csprng` | 三平台系统源，请求内 `Secret` 的读入、长度和销毁 | 用户 seed、秘密字节导出、非系统回退、跨线程或进程传递 |
| `stdlib.aead` | ChaCha20-Poly1305 固定帧、auto/caller nonce、完整认证后交付 | 新算法、持久化密钥、跨进程传输、快照后复用及应用层防重放 |
| `stdlib.tls` | TLS 1.3 客户端、固定 Mozilla 根、ASCII DNS/SNI、单 ALPN 和抽象字节 I/O | 广泛互操作、服务端、TLS 1.2 客户端协商、mTLS、自定义根、证书固定、完整 IDNA、实时撤销、会话恢复、0-RTT 与秘密导出 |

微架构侧信道、物理攻击、宿主或内核失陷、同权限内存窃取、换页及异常终止后的残留、透明快照回滚、CA 误签、实时撤销缺失均保留冻结边界。对外承诺限于已验证的固定消息及受控互操作范围。B8 继续仅作受限交接，`b8_started=false`。 [威胁模型与延期](../../../20o-b7-0-freeze.md) · [B8 交接](../entry-20261205-b7-7b/b8-handoff.json)

星崽在签收前需确认 RFC 8448 完整回放不可用的书面处置、最终候选的 SEC-001 范围和期限，以及批准的性能门禁口径。中枢需补齐阻断证据，将提交/tree、双锁、特性与根快照、三平台实际产物及 CI job/attempt 一并登记，由具名发布责任人签收。状态变更前按冻结要求刷新依赖公告。 [签收条件](../../../20o-b7-0-freeze.md#九向量与独立审阅)

