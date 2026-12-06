# B7-FINAL 最终独立复审

**B7-FINAL-03 已关闭。B7-FINAL-04 待签收，B7 暂未收口。** 2026-12-07，小雪复审候选 `743aa4ea6cd72692740925e6727542ee548aeed3`，tree 为 `3cbc677d92b6ec813cd9dea6f66002e57ad6f4e4`。维护回归 `47664298612` 首轮六作业成功，同候选 workspace gates `47674681489` 首轮成功。五项模块的冻结范围具备提交具名签收的条件。 [逐项裁定与证据身份](review.json) · [冻结条款](../../../20o-b7-0-freeze.md#九向量与独立审阅) · [B7-7 退出条件](../../../20o-b7-security-plan.md#b7-7安全审阅测试与收口)

## 阻断项

| 编号 | 核对结果与解除条件 |
| --- | --- |
| B7-FINAL-04 书面处置和具名签收 | RFC 8448 固定消息已验收，完整密钥调度回放为 `unavailable`，待书面签认。具名发布责任人需签收 `743aa4ea`、三平台实际产物及特性图，并确认 SEC-001 的接受范围、整改责任、期限与复审触发条件。 [RFC 证据](#冻结必测) · [SEC 整改条款](../../../20o-b7-closeout.md#sec-001-整改) |

B7-FINAL-03 的证据见下方两项专项。B7-FINAL-01 的性能报告、B7-FINAL-02 的超长证书和 B7-FINAL-05 的尝试归属均已闭合。`47609797657` 的三个平台均来自第 1 次。`b1a4676d` 的 TLS 精确选择器曾命中 0 条，自 `7b25320d` 起已精确命中。 [尝试与工件记录](review.json) · [旧候选索引](identity.json)

## 候选、CI 与编译产物

| 平台 | 可核验维护作业 | 教程与性能工件 | B7 证据门禁工件 |
| --- | --- | --- | --- |
| Linux x64 GNU | attempt 1 · [146128654726](https://github.com/Programming-Language-Xiao/Xiao/actions/runs/47664298612/job/146128654726) | [15996551120](https://github.com/Programming-Language-Xiao/Xiao/actions/runs/47664298612/artifacts/15996551120) | [15995194600](https://github.com/Programming-Language-Xiao/Xiao/actions/runs/47664298612/artifacts/15995194600) |
| Windows x64 MSVC | attempt 1 · [146128654739](https://github.com/Programming-Language-Xiao/Xiao/actions/runs/47664298612/job/146128654739) | [15997924438](https://github.com/Programming-Language-Xiao/Xiao/actions/runs/47664298612/artifacts/15997924438) | [15998096274](https://github.com/Programming-Language-Xiao/Xiao/actions/runs/47664298612/artifacts/15998096274) |
| macOS ARM64 | attempt 1 · [146128654766](https://github.com/Programming-Language-Xiao/Xiao/actions/runs/47664298612/job/146128654766) | [15997042462](https://github.com/Programming-Language-Xiao/Xiao/actions/runs/47664298612/artifacts/15997042462) | [15997555867](https://github.com/Programming-Language-Xiao/Xiao/actions/runs/47664298612/artifacts/15997555867) |

- 维护回归首轮 6/6 成功。解析器与归档安全 `146128654838`、Linux 默认工作区 `146128654753`、Windows 产物大小 `146128654487` 均通过。首轮作业失败和取消步均为 0。B1 七库、20 入口、17 资源、双精确用例与 28 条计数守卫通过。F10 开关为 0。 [首轮作业与日志](review.json)
- `47674681489` 第 1 次的 `146161612986` 成功，覆盖 fmt、工作区 Clippy、双锁、文档、UseDocs、布局、覆盖率、benchmark 和驱动自检。 [工作区作业](https://github.com/Programming-Language-Xiao/Xiao/actions/runs/47674681489/job/146161612986)
- Rust 1.96.0（`ac68faa20c58cbccd01ee7208bf3b6e93a7d7f96`，LLVM 22.1.2）。受控原生外部 LLVM 为 Linux 18.1.3、Windows 23.1.6、macOS 23.1.6。Runtime ABI 1.24、生成器 32、归档索引 1.1。 [三平台工具链与产物摘要](review.json)
- 五份教程每平台实跑 10 个精确入口、10 次 VM、20 次受控原生 O0/O3。两种导入逐字匹配冻结源码及 stdout，stderr 为空，退出 0，最小掩码一致。原生 60 件均为 `Complete`，Windows 20 件 COFF 的映像与同次链接 map 逐件匹配。 [冻结教程](../entry-20261204-b7-0/tutorials.json) · [当前工件成员摘要](review.json)
- Windows 从当前候选 Git 快照重建普通发布静态库，两份既有 C ABI 探针均通过，覆盖 22 个入口、16 字节槽与句柄标签 24/25/26。取消探针返回状态 8 和 `X09-DRIVER-001`，保留旧槽 42、执行销毁，进程退出 2。 [C ABI 源码](../entry-20261204-b7-sec/probes/c_abi.c) · [固定探针](../entry-20261204-b7-6b/probe.c) · [候选发布库与执行日志摘要](review.json)
- 中间候选 `29ee6a7e` 和 `a8a29b9c` 的 workspace gates 均因缺少 `b7_deadline_clock.rs` 失败，两轮维护回归均有 B7 证据步失败。`a8a29b9c` 的 Windows B4E 和 macOS B5D 性能步也分别失败。当前候选补交时钟模块，当前首轮逐作业通过。 [各提交、作业及失败步骤](review.json)

## 冻结必测

| 核对项 | 裁定及证据 |
| --- | --- |
| 共用错误、能力、隔离 | 三平台核心日志命中能力先行、类型和长度顺序、分配失败可重试、请求清退及句柄归属回归。TLS 先 `clock` 后 `crypto`，缺位为 `X06-RUNTIME-026`。跨线程为 `010`，过期代际和进程归属错误为 `025`。两代便携载体 28 格和原生元数据 4 格沿用 SEC 实际绑定的历史证据，最终三平台有 B7 原生预检与双导入。 [冻结接口](../../../20o-b7-0-freeze.md#二共用-api-和错误) · [载体差异回放](../entry-20261204-b7-sec/README.md#执行证据) · [本轮 CI 日志索引](review.json) |
| hash 与 HMAC | NIST SHA-256/384/512 字节向量、原始摘要和小写十六进制、RFC 4231 三种完整标签通过。错算法、错字节、边界、密钥及标签长度、合法长度内容不符均覆盖。字节边界语料共 36 案例。三平台清零回归覆盖正常、分配失败、后端异常、复制中断。复核同批六件 HMAC 32 KiB O0/O3 映像，长度核对后进入 `subtle::ConstantTimeEq`，逐字节累积，循环分支由长度控制。 [hash 向量](../entry-20261204-b7-1/README.md) · [HMAC 向量](../entry-20261204-b7-2/README.md) · [本轮映像与反汇编索引](review.json) |
| CSPRNG | 三平台实跑冻结用例与同调用等待用例。真实系统源、短读、失败、并发、能力、销毁、注入中断与返回后清退均有证据。Linux fork 11 条检查通过，继承句柄在检查点前拒绝，新请求和父请求可用。 [CSPRNG 冻结用例](../../../../../core/rust/crates/xiao-runtime/src/csprng/tests.rs#L29) · [Linux 原件](https://github.com/Programming-Language-Xiao/Xiao/actions/runs/47664298612/artifacts/15995194600) |
| AEAD | RFC 8439 的密文、完整 tag、明文和帧布局通过。两类 nonce、重复及倒退、次数与字节额度、预约后消耗、短帧和错误认证材料均覆盖。24 个固定种子用例核对 nonce 状态机和认证失败清退。认证失败走 `AEAD_AUTH_FAILED`，部分明文交付为零。 [冻结 §五](../../../20o-b7-0-freeze.md#五aead) · [定向用例](../../../../../core/rust/crates/xiao-runtime/src/aead/tests.rs) · [B7-4 回执](../entry-20261204-b7-4/README.md) |
| TLS 认证、期限及队列 | 三平台冻结用例覆盖不受信链、过期、DNS SAN/名称、SNI、旧协议拒绝、ALPN 缺失或不符、分片、EOF 截断、会话期限、读写及背压。32 个固定语料覆盖记录与证书链变体。Windows 的 OpenSSL 4.0.4 回环与一条真实 Mozilla 根链来自 `79bc3e31` 专项，当前差异复审核对 TLS 信任、协议配置及 feature 关闭时的引擎路径。 [TLS 契约](../entry-20261204-b7-5/README.md) · [7E 互操作](../entry-20261206-b7-7e-interop/README.md) · [当前证据](review.json) |
| 128 MiB 压力及最坏链 | 三平台门禁以 `--test-threads=1` 跑 5 条 TLS 用例，原有四条和最终新增的证书消息大小用例均通过。Windows `2e664a32` 的 release 复跑压满 134,217,728 字节，包含 32 个 TLS 会话、12 个 AEAD 操作、49 个 Secret、两条会话的满双向队列和证书入站，观察到拒绝、归还 2,097,152 字节、重试及最终归零。60,000 字节、六级中间 CA 成功，私有堆峰值增加 433,336 字节。70,000 字节证书体实际进入客户端，在累计入站 32,766 字节时失败关闭，部分明文和剩余保护预约均为 0。 [串行源码](../../../../../core/rust/crates/xiao-runtime/src/tls/tests/evidence.rs) · [当前三平台日志](review.json) · [Windows release 读数](identity.json) |
| RFC 8448 §三 | 固定 ClientHello 196 字节、ServerHello 90 字节的摘要与类型、674 字节密文负载及记录摘要核对通过。固定服务端加密飞行对应的是原转录密钥，当前客户端会话随机量与会话身份不同，实跑返回 `TLS_FAILED` 并清退，完整回放记为 `unavailable`。冻结 §九的固定消息可据此验收，完整协议回放作为签收中的覆盖边界。 [RFC 8448 §三](https://www.rfc-editor.org/rfc/rfc8448.html#section-3) · [固定消息和失败关闭断言](../../../../../core/rust/crates/xiao-runtime/src/tls/tests/evidence.rs#L324) · [当前串行日志与消息摘要](review.json) |

### 运行控制与系统熵等待

三平台的 `b7-evidence` 回执都匹配目标宿主与实际 Rust 工具链。门禁固定 `CARGO_TERM_COLOR=never`，逐项要求精确选择器实际命中 1 条。TLS 冻结、CSPRNG 冻结、驱动器根控制矩阵、CSPRNG 等待各通过 1 条，失败和忽略为 0。TLS 的 5 条串行用例和 Linux fork 各自通过。 [门禁源码](../../../../../tools/gates/b7-evidence.py) · [原始计数与成员摘要](review.json)

矩阵在三个平台分别用 `FrontendVmDriver::run` 运行 Xiao 的 `csprng.read` 和 `tls.client`。先验证无中断对照各有 1 次句柄发布和 1 个输出事件，再于密码内核已持有额度或 TLS 已暂存 ClientHello 后呈现根信号。每平台 6 格均观察到 VM 中断、无返回值、用户事件及丢弃事件为 0、句柄发布为 0。秘密槽、取熵槽、会话槽和保护字节全部归零。 [矩阵断言](../../../../../core/rust/crates/xiao-driver/src/b7_run_control_tests.rs#L111) · [逐格原始读数](review.json)

| 根信号顺序 | CSPRNG 与 TLS 的驱动器结果 |
| --- | --- |
| 仅根截止 | `X09-DRIVER-002` |
| 取消先到，恢复时两者均可见 | `X09-DRIVER-001` |
| 截止先到，恢复时两者均可见 | `X09-DRIVER-001` |

同一次 `csprng.read(32)` 在宿主前置检查后进入受控等待，持有 1 个 Secret 槽、1 个取熵槽和 32 字节保护预算。另一线程在等待中触发根取消后放行。实际 `SystemRandom` 填满数据并返回，后置检查交付 `X09-DRIVER-001`，Secret 和用户事件为 0，额度全部归零。以下区间由同一次调用的单调时间戳复算，测试记录开销包含在区间内。 [等待用例](../../../../../core/rust/crates/xiao-driver/src/b7_run_control_tests.rs#L207) · [三平台时间戳](review.json)

| 平台 | 受控等待 ns | 放行到系统源返回 ns | 系统源返回到后置检查 ns |
| --- | ---: | ---: | ---: |
| Linux | 224,765 | 9,754 | 2,771 |
| Windows | 247,400 | 209,900 | 32,200 |
| macOS | 207,584 | 54,666 | 10,167 |

据此验收冻结要求的根控制顺序、取熵等待单列和中断后零发布。测试使用可控根时钟和宿主调用内的门闩，系统源照常执行。由系统熵不足造成的真实内核阻塞时长和内核调用抢占属于覆盖边界。三平台发布构建及 Windows 普通发布库均核对证据特性关闭。 [7F 取证口径](../entry-20261206-b7-7f-runcontrol/README.md#覆盖边界与复跑) · [发布特性图](review.json)

## 性能修订 2

按星崽 2026-12-06 批准的口径，对 hash、HMAC、CSPRNG、AEAD 只判 32→64 KiB，16 KiB 留档。原生 O0/O3 ≤3.5，VM ≤3.0。TLS 沿用冻结的合法分片负载 4→8→16 KiB。按原始 stdout 重算每档五进程的操作时间中位数，核对 RSS、计时窗、宿主调用上界、黄金、退出码和报告中的实际比较阈值。 [修订 2](../../../20o-b7-closeout.md#性能冻结修订-22026-12-06) · [性能门禁](../../../../../tools/gates/b7-performance.py#L22) · [本轮复算结果](review.json)

| 平台 | 组 / 独立进程 | 32→64 最大倍增 原生 / VM | TLS 最大倍增 | 最大宿主调用 | AEAD 最大 RSS 增量 |
| --- | ---: | ---: | ---: | ---: | ---: |
| Linux | 45 / 225 | 3.130 / 2.281 | 2.006 | 2.740 ms | 27.199 MiB |
| Windows | 45 / 225 | 2.177 / 2.071 | 2.183 | 2.441 ms | 21.902 MiB |
| macOS | 45 / 225 | 2.598 / 2.351 | 2.301 | 3.994 ms | 46.516 MiB |

本轮复算 675 个进程，全部在原有 RSS 上限内。此前接受的 macOS AEAD 64 KiB 单项 80 MiB 上限和跨 runner 波动继续保留记录。常规性能工件把含熵操作时长记为上界，受控等待和系统源返回另见专项时间戳。 [7A RSS 接受](../entry-20261204-b7-7a/README.md#性能与-rss) · [本轮工件](review.json)

## SEC 差异与双锁

- `8ca9d195..743aa4ea` 包含此前已复核的 `d04839bb` 密码生产路径变更。`7b25320d..743aa4ea` 新增证据特性接线，并等价调整了 feature 关闭时的时钟调用、取熵错误传播与 TLS 输出暂存。复核确认默认使用宿主 `Instant`、原系统源与原 TLS 验证配置，普通发布构建关闭测试特性。 [生产差异](https://github.com/Programming-Language-Xiao/Xiao/commit/d04839bb3c3083d3ae2eced9a62278c5445062d1) · [当前差异及发布构建记录](review.json)
- SEC-002 为 **CLOSED**。当前三平台清零回归通过，先前发布配置已复验四个入口的成功、失败与中断清理。 [SEC 差异复审](../entry-20261204-b7-sec/README.md#b7-sec-002-已关闭closed) · [当前作业日志](review.json)
- SEC-001 为 2026-12-05 书面 **ACCEPTED** 的中危残余风险，已签范围是 `8ca9d195` 的 B7 客户端和整核默认入口。当前三平台反向依赖图确认独立 Runtime 为 `ring,std`，整核、工作区和基准经 `xiao-package → ureq 3.4.2 → rustls` 合并 `tls12,logging`。B7 客户端只协商 TLS 1.3，宿主放行相关 trace 时仍可能记录验证前的对端证书链。星崽负责产品裁定，中枢跟踪和整改。截止为 2026-12-31（北京时间）与下一依赖刷新批取较早者。ureq 或日志策略变动、入口引入 logger、相关上游公告、上游提供关闭特性的能力时触发复审。 [既有书面接受](../entry-20261204-b7-sec/review.json) · [责任、期限与触发条件](../../../20o-b7-closeout.md#sec-001-整改) · [当前特性图](review.json)

| 锁文件 | Git 对象 SHA-256（LF） | Windows CI 检出 SHA-256（CRLF） |
| --- | --- | --- |
| `core/rust/Cargo.lock` | `bcd99652cad35fd81f02fcab219e4f5268155306a7041421a1d2a5bb0279f625` | `e4a41fb4f123f8c66edca43da0c03e7325a78fa8e80bd45a10e8833b8f3872ef` |
| `tests/benchmarks/Cargo.lock` | `3dae0024138d33444017d08c42ce40380c66f064e0cc6321ae28206b91346d6c` | `04e41b29c4dbac74ff3b4b1ac44ac1f3bc4c4aadaab563bd1959a388c6b54ba1` |

Linux、macOS 的 CI 检出与 LF Git 原件一致。cargo-audit 0.23.0 以 RustSec 快照 `7720381b` 复扫当前双锁，漏洞和提示均为 0。重新核对 crates.io 的 80 个精确版本，撤回为 0。以双锁复核 164 份原始许可文本及 Mozilla 根源码摘要。每锁 9 个构建图外的 registry 包也列入扫描。 [本轮依赖终扫](review.json) · [RustSec 快照](https://github.com/RustSec/advisory-db/commit/7720381ba9643c278c87f0a39c94c5e129d1522d)

## 登记范围与发布签收

五项 registry 与 UseDocs 当前均为 `planned`。完成 FINAL-04 后，中枢可按下表冻结范围转 `verified`。`std.*` 为对应 `stdlib.*` 的导入别名。 [正式登记](../../../../module-registry.json) · [逐项裁定](review.json)

| 模块 | 后续可签收范围 | 冻结排除 |
| --- | --- | --- |
| `stdlib.hash` | SHA-256/384/512 整块摘要、原始字节及小写十六进制 | 流式、隐式编码、弱算法、口令派生 |
| `stdlib.hmac` | 同三算法整块签名与完整标签验证 | 截断、流式、密钥导入导出 |
| `stdlib.csprng` | 三平台系统源、请求内 `Secret` 的取熵、长度、销毁 | 用户 seed、原始字节导出、非系统回退、跨线程或进程传递 |
| `stdlib.aead` | ChaCha20-Poly1305 固定帧、auto/caller nonce、认证后交付 | 其他算法、密钥持久化与导入导出、快照后复用、应用层防重放 |
| `stdlib.tls` | TLS 1.3 客户端、固定 Mozilla 根、ASCII DNS/SNI、单 ALPN、抽象字节传输 | 广泛互操作、TLS 服务端、TLS 1.2 协商、mTLS、证书固定、自定义或在线根、完整 IDNA、实时撤销、会话恢复、0-RTT、秘密导出 |

微架构侧信道、物理攻击、宿主或内核失陷、同权限内存窃取、换页及异常终止残留、透明快照回滚均在冻结测试边界外。CA 误签和实时撤销缺失属于保留风险。B8 继续受限交接，`b8_started=false`，网络和 HTTP 仍按 B8 开工门禁裁定。 [冻结威胁模型](../../../20o-b7-0-freeze.md#一威胁模型) · [B8 交接](../entry-20261205-b7-7b/b8-handoff.json)

### FINAL-04 签收清单

1. 中枢登记具名发布责任人和签收日期，绑定 `743aa4ea` 的 commit/tree、双锁、Mozilla 根、依赖特性、Runtime、三平台实际映像及 CI run/job/attempt。 [候选身份和工件](review.json)
2. 书面确认 RFC 8448 §三固定消息证据及完整密钥调度回放 `unavailable`，保留适用覆盖范围。 [冻结 §九](../../../20o-b7-0-freeze.md#九向量与独立审阅)
3. 具名责任人书面确认最终 B7 客户端和整核默认入口的 SEC-001 接受范围，登记中枢整改责任、期限与复审触发。 [整改条款](../../../20o-b7-closeout.md#sec-001-整改)
4. 签收修订 2 的本轮性能工件及既有 RSS 余量，在登记状态变更前复核双锁公告，由中枢仅升级已签收范围。 [修订 2](../../../20o-b7-closeout.md#性能冻结修订-22026-12-06) · [逐项前置条件](review.json)
