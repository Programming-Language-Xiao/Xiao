# B7-FINAL 最终独立复审

**裁定为有阻断。** 2026-12-06，小雪复审候选 `7b25320dd1ff1352f5dba3c52ed3f9d53c1c3686`，tree 为 `a74247966b22a23885529f2d5b3290345816d564`。维护回归 `47627727331` 首轮六作业成功，workspace gates `47627727448` 成功。三平台 TLS 和 CSPRNG 专项各通过一条，TLS 选择器问题已闭合。系统熵等待与 B7 产品入口运行控制仍缺专项证据，RFC 8448 完整回放待书面处置，最终候选和产物待具名签收。 [逐项裁定与证据身份](review.json) · [冻结条款](../../../20o-b7-0-freeze.md#九向量与独立审阅) · [B7-7 退出条件](../../../20o-b7-security-plan.md#b7-7安全审阅测试与收口)

## 阻断项

| 编号 | 核对结果与解除条件 |
| --- | --- |
| B7-FINAL-03 运行控制与系统熵等待 | TLS 与 CSPRNG 的三平台精确用例已通过。TLS 用例覆盖根取消对会话到期的优先级，共享日志 ABI 覆盖根取消与根截止并见。Linux、macOS 缺 B7 产品入口的根取消与根截止竞争记录，以及同一次取熵调用中独立记录等待、等待期间中断、返回后零发布的证据。 [冻结 §八](../../../20o-b7-0-freeze.md#八候选依赖与预算验证) · [冻结 §九](../../../20o-b7-0-freeze.md#九向量与独立审阅) · [三平台原始日志索引](review.json) |
| B7-FINAL-04 书面处置和具名签收 | RFC 8448 固定消息已验收，完整密钥调度回放记为 `unavailable`，待书面签认。发布责任人需具名签收 `7b25320d`、实际产物及特性图，并确认 SEC-001 的接受范围、责任、期限与复审触发条件。 [SEC 差异复审](../entry-20261204-b7-sec/README.md#b7-review-delta-差异复审) · [整改条款](../../../20o-b7-closeout.md#sec-001-整改) |

B7-FINAL-05 已闭合。按星崽更正及 GitHub 作业核对，前一候选 `2e664a32` 的 `47609797657` 在 Linux、Windows、macOS 均为 attempt 1。`b1a4676d` 的 TLS 精确选择器曾在三平台命中 0 条，本轮已修复。B7-FINAL-01 性能报告冲突和 B7-FINAL-02 超长证书证据缺口已闭合。Windows 的 OpenSSL 回环与 Mozilla 根正例源于 `79bc3e31`，后续差异限于测试和门禁。 [前一轮维护回归](https://github.com/Programming-Language-Xiao/Xiao/actions/runs/47609797657/attempts/1) · [旧候选证据索引](identity.json) · [7E 互操作身份](../entry-20261206-b7-7e-interop/evidence.json)

## 候选、CI 与编译产物

| 平台 | 可核验维护作业 | 教程与性能工件 | B7 证据门禁工件 |
| --- | --- | --- | --- |
| Linux x64 GNU | attempt 1 · [146012928486](https://github.com/Programming-Language-Xiao/Xiao/actions/runs/47627727331/job/146012928486) | [15981128147](https://github.com/Programming-Language-Xiao/Xiao/actions/runs/47627727331/artifacts/15981128147) | [15981580616](https://github.com/Programming-Language-Xiao/Xiao/actions/runs/47627727331/artifacts/15981580616) |
| Windows x64 MSVC | attempt 1 · [146012928489](https://github.com/Programming-Language-Xiao/Xiao/actions/runs/47627727331/job/146012928489) | [15982291421](https://github.com/Programming-Language-Xiao/Xiao/actions/runs/47627727331/artifacts/15982291421) | [15982211304](https://github.com/Programming-Language-Xiao/Xiao/actions/runs/47627727331/artifacts/15982211304) |
| macOS ARM64 | attempt 1 · [146012928476](https://github.com/Programming-Language-Xiao/Xiao/actions/runs/47627727331/job/146012928476) | [15980902264](https://github.com/Programming-Language-Xiao/Xiao/actions/runs/47627727331/artifacts/15980902264) | [15980842324](https://github.com/Programming-Language-Xiao/Xiao/actions/runs/47627727331/artifacts/15980842324) |

- 维护回归首轮 6/6 成功。解析器与归档安全 `146012928536`、Linux 默认 workspace `146012928244`、Windows 产物大小 `146012928422` 均成功。首轮作业没有失败或取消步。B1 七库 20 入口、17 资源、原生三平台和 Linux VM 精确用例、28 条计数守卫通过。F10 开关为 0。 [维护作业及步骤](review.json) · [B1 断言](../../../../../core/rust/crates/xiao-driver/tests/20o_b1_probe.rs)
- `47627727448` attempt 1 的 `146012928377` 成功。日志覆盖 fmt、workspace Clippy、双锁、文档、UseDocs、布局、覆盖率、测试、benchmark 与驱动自检。 [Workspace 原始作业](https://github.com/Programming-Language-Xiao/Xiao/actions/runs/47627727448/job/146012928377)
- Rust 为 1.96.0（`ac68faa20c58cbccd01ee7208bf3b6e93a7d7f96`，LLVM 22.1.2）。受控原生外部 LLVM 为 Linux 18.1.3、Windows 23.1.6、macOS 23.1.6。Runtime ABI 1.24、生成器 32、归档索引 1.1。`b1a4676d..7b25320d` 的唯一变更是 `tools/gates/b7-evidence.py` 中的 TLS 选择器。 [本轮作业、工具链及产物摘要](review.json)
- 五份教程每平台实跑 10 个精确入口、10 次 VM、20 次受控原生 O0/O3。两种导入逐字匹配冻结源码及 stdout，stderr 为空，退出 0，最小掩码一致。原生 60 件均为 `Complete`，Windows 20 件 COFF 的映像与同次链接 map 逐件匹配。 [冻结教程](../entry-20261204-b7-0/tutorials.json) · [当前工件成员摘要](review.json)
- Windows C ABI 沿用 `2e664a32` 从 Git 快照重建的发布静态库，生产 Runtime 源码与新候选一致。两份既有探针均通过，覆盖 22 个入口、16 字节槽、句柄标签 24/25/26。取消探针返回 ABI 状态 8 和 `X09-DRIVER-001`，保留旧槽 42、执行销毁，进程退出 2。 [C ABI 探针](../entry-20261204-b7-sec/probes/c_abi.c) · [固定探针](../entry-20261204-b7-6b/probe.c) · [历史构建及探针日志](identity.json)

## 冻结必测

| 核对项 | 裁定及证据 |
| --- | --- |
| 共用错误、能力、隔离 | 三平台核心日志命中能力先行、类型和长度顺序、分配失败可重试、请求清退及句柄归属回归。TLS 先 `clock` 后 `crypto`，缺位为 `X06-RUNTIME-026`。跨线程为 `010`，过期代际和进程归属错误为 `025`。两代便携载体 28 格和原生元数据 4 格沿用 SEC 实际绑定的历史证据，最终三平台有 B7 原生预检与双导入。 [冻结接口](../../../20o-b7-0-freeze.md#二共用-api-和错误) · [载体差异回放](../entry-20261204-b7-sec/README.md#执行证据) · [本轮 CI 日志索引](review.json) |
| hash 与 HMAC | NIST SHA-256/384/512 字节向量、原始摘要和小写十六进制、RFC 4231 三种完整标签通过。错算法、错字节、边界、密钥及标签长度、合法长度内容不符均覆盖。字节边界语料共 36 案例。三平台清零回归覆盖正常、分配失败、后端异常、复制中断。复核同批六件 HMAC 32 KiB O0/O3 映像，长度核对后进入 `subtle::ConstantTimeEq`，逐字节累积，循环分支由长度控制。 [hash 向量](../entry-20261204-b7-1/README.md) · [HMAC 向量](../entry-20261204-b7-2/README.md) · [本轮映像与反汇编索引](review.json) |
| CSPRNG | 三平台实跑 `csprng::tests::frozen_contract`。真实系统源、短读和失败、并发槽、能力、销毁与注入中断后清理均有证据。Linux fork 实跑 11 条检查，继承请求及句柄在检查点前拒绝，新请求和父请求可用。 [系统源](../entry-20261204-b7-3/README.md) · [CSPRNG 源码](../../../../../core/rust/crates/xiao-runtime/src/csprng/tests.rs#L29) · [Linux fork 工件](https://github.com/Programming-Language-Xiao/Xiao/actions/runs/47627727331/artifacts/15981580616) |
| AEAD | RFC 8439 的密文、完整 tag、明文和帧布局通过。两类 nonce、重复及倒退、次数与字节额度、预约后消耗、短帧和错误认证材料均覆盖。24 个固定种子用例核对 nonce 状态机和认证失败清退。认证失败走 `AEAD_AUTH_FAILED`，部分明文交付为零。 [冻结 §五](../../../20o-b7-0-freeze.md#五aead) · [定向用例](../../../../../core/rust/crates/xiao-runtime/src/aead/tests.rs) · [B7-4 回执](../entry-20261204-b7-4/README.md) |
| TLS 认证、期限及队列 | 三平台冻结用例覆盖不受信链、过期、DNS SAN/名称、SNI、旧协议拒绝、ALPN 缺失或不符、分片、EOF 截断、绝对会话期限、读写及背压。32 个固定语料覆盖记录与证书链变体。OpenSSL 4.0.4 回环与一条真实 Mozilla 根链为 Windows 专项，候选 `79bc3e31` 到 `7b25320d` 的 Runtime 源码差异限于 TLS 测试。 [TLS 契约](../entry-20261204-b7-5/README.md) · [7E 互操作](../entry-20261206-b7-7e-interop/README.md) · [当前 CI 证据](review.json) |
| 128 MiB 压力及最坏链 | 三平台门禁以 `--test-threads=1` 跑 5 条 TLS 用例，原有四条和最终新增的证书消息大小用例均通过。Windows `2e664a32` 的 release 复跑压满 134,217,728 字节，包含 32 个 TLS 会话、12 个 AEAD 操作、49 个 Secret、两条会话的满双向队列和证书入站，观察到拒绝、归还 2,097,152 字节、重试及最终归零。60,000 字节、六级中间 CA 成功，私有堆峰值增加 433,336 字节。70,000 字节证书体实际进入客户端，在累计入站 32,766 字节时失败关闭，部分明文和剩余保护预约均为 0。 [串行源码](../../../../../core/rust/crates/xiao-runtime/src/tls/tests/evidence.rs) · [当前三平台日志](review.json) · [Windows release 读数](identity.json) |
| RFC 8448 §三 | 固定 ClientHello 196 字节、ServerHello 90 字节的摘要与类型、674 字节密文负载及记录摘要核对通过。固定服务端加密飞行对应的是原转录密钥，当前客户端会话随机量与会话身份不同，实跑返回 `TLS_FAILED` 并清退，完整回放记为 `unavailable`。冻结 §九的固定消息可据此验收，完整协议回放作为签收中的覆盖边界。 [RFC 8448 §三](https://www.rfc-editor.org/rfc/rfc8448.html#section-3) · [固定消息和失败关闭断言](../../../../../core/rust/crates/xiao-runtime/src/tls/tests/evidence.rs#L324) · [当前串行日志与消息摘要](review.json) |

### 运行控制与系统熵等待

| 证据 | 实际覆盖 |
| --- | --- |
| TLS 精确调用 | 三平台的 `run-control-tls.log` 均报告 `tls::tests::frozen_contract` 通过 1 条，失败和忽略均为 0。Windows、Linux 各过滤 419 条，macOS 过滤 418 条。该测试实际调用 `deadlines_and_fail_closed`。5 条串行用例覆盖握手尾片的根取消与会话到期两种顺序、失败关闭和额度归还。 [门禁选择器](../../../../../tools/gates/b7-evidence.py#L34) · [测试入口](../../../../../core/rust/crates/xiao-runtime/src/tls/tests.rs#L80) · [原始日志路径及摘要](review.json) |
| 根运行控制 | 三平台共享的 NativeControl 日志 ABI 测试实跑通过，验证根截止先可见时返回 `X09-DRIVER-002`，根取消和根截止并见时返回 `X09-DRIVER-001`。Windows 原生 B7 专项另覆盖两种先后顺序及旧输出槽。Linux 和 macOS 的日志 ABI 证据覆盖共享检查点，B7 产品入口直接覆盖根取消与根截止竞争的专项证据仍缺。 [共享测试](../../../../../core/rust/crates/xiao-runtime/src/abi_log_tests.rs#L151) · [Windows 产品探针](identity.json) · [本轮作业日志](review.json) |
| CSPRNG 等待与中断 | 三平台的 `run-control-csprng.log` 均报告 `csprng::tests::frozen_contract` 通过 1 条，失败和忽略均为 0，过滤数分别为 Windows 419、Linux 419、macOS 418。`system_source` 实际调用系统源，`interruptions` 在注入短读熵源的检查点验证中断、零交付和清理。并发用例的等待使用始终放行的检查点。Windows 探针单列受控等待和系统 API 耗时。Linux、macOS 缺原生 B7 等待期间触发中断、返回后零发布的直接记录。 [真实源](../../../../../core/rust/crates/xiao-runtime/src/csprng/tests.rs#L133) · [中断用例](../../../../../core/rust/crates/xiao-runtime/src/csprng/tests.rs#L306) · [Windows 专项](../entry-20261206-b7-7e-interop/README.md) · [工件摘要](review.json) |

Windows `2e664a32` 的 release 复跑通过 5 条 TLS 证据和 11 条冻结内核、清零、语料和 ABI 用例。7E 的历史 workspace 首轮临时路径冲突及复跑结果按原作业存档。 [Windows release](identity.json) · [7E 验证日志](../entry-20261206-b7-7e-interop/logs/validation.log)

## 性能修订 2

按星崽 2026-12-06 批准的口径，对 hash、HMAC、CSPRNG、AEAD 只判 32→64 KiB，16 KiB 留档。原生 O0/O3 ≤3.5，VM ≤3.0。TLS 沿用冻结的合法分片负载 4→8→16 KiB。按原始 stdout 重算每档五进程的操作时间中位数，核对 RSS、计时窗、宿主调用上界、黄金、退出码和报告中的实际比较阈值。 [修订 2](../../../20o-b7-closeout.md#性能冻结修订-22026-12-06) · [性能门禁](../../../../../tools/gates/b7-performance.py#L22) · [本轮复算结果](review.json)

| 平台 | 组 / 独立进程 | 32→64 最大倍增 原生 / VM | TLS 最大倍增 | 最大宿主调用 | AEAD 最大 RSS 增量 |
| --- | ---: | ---: | ---: | ---: | ---: |
| Linux | 45 / 225 | 2.541 / 2.308 | 2.013 | 3.872 ms | 27.320 MiB |
| Windows | 45 / 225 | 2.059 / 1.910 | 2.038 | 2.523 ms | 21.898 MiB |
| macOS | 45 / 225 | 2.581 / 2.693 | 2.453 | 5.515 ms | 66.750 MiB |

本轮共复算 675 个进程。macOS AEAD 64 KiB 的原生 O0 有 3 个样本超过原 64 MiB 上限，最大 66.750 MiB，适用已书面接受的 80 MiB 单项上限。其余样本均在原上限内。跨 runner 方差和 RSS 余量继续按原书面记录保留。性能报告把含熵调用时长记为整次操作上界，独立的等待观测归入 B7-FINAL-03。 [7A RSS 接受](../entry-20261204-b7-7a/README.md#性能与-rss) · [7C 历史样本](../entry-20261205-b7-7c-perf/README.md) · [当前工件](review.json)

## SEC 差异与双锁

- `8ca9d195..7b25320d` 包含 `d04839bb` 的生产 Runtime 变更，涉及 `operation_control.rs`、`crypto.rs` 及 hash、HMAC、AEAD、TLS 内核。复核了已校验输入的不可变借读、1,024 项检查点累计、AEAD 的预约与清退、TLS 入站暂存及发布条件。Runtime 清单新增证据 feature 和测试目标。源差异自 `23372019` 起限于证据用例、性能门禁和文档。双锁、TLS 配置、根包、包管理依赖与 stdlib 公共入口均与 SEC 候选匹配。 `2e664a32..7b25320d` 的变更限于这轮专项证据脚本。 [生产差异](https://github.com/Programming-Language-Xiao/Xiao/commit/d04839bb3c3083d3ae2eced9a62278c5445062d1) · [当前 Git 差异索引](review.json)
- SEC-002 为 **CLOSED**。最终三平台的清零测试通过，Windows `2e664a32` 的 release 复跑确认四个入口的成功、失败和中断路径仍擦除已初始化消息暂存。 [差异复审](../entry-20261204-b7-sec/README.md#b7-sec-002-已关闭closed) · [清零回归](../../../../../core/rust/crates/xiao-runtime/src/crypto_tests.rs)
- SEC-001 为 **ACCEPTED** 的中危残余风险，书面记录日期为 2026-12-05。星崽负责产品裁定，中枢跟踪 ureq、rustls 并整改，期限为 2026-12-31（北京时间）与下一依赖刷新批取较早者。ureq 或日志策略变化、入口引入 logger、相关上游安全公告，或上游具备关闭相关特性的能力时，触发复审和整改。前一候选的 12 份反向依赖图继续适用，确认独立 Runtime 为 `ring,std`，整核、工作区和基准经 `xiao-package → ureq 3.4.2 → rustls` 合并 `tls12,logging`。B7 客户端仍只协商 TLS 1.3，宿主安装并放行对应 trace logger 时，依赖仍可能记录验证前的对端证书链。最终产物的接受范围待具名签收。 [书面接受](../entry-20261204-b7-sec/review.json) · [责任、期限与触发条件](../../../20o-b7-closeout.md#sec-001-整改) · [前一候选特性图摘要](identity.json)

| 锁文件 | Git 对象 SHA-256（LF） | Windows CI 检出 SHA-256（CRLF） |
| --- | --- | --- |
| `core/rust/Cargo.lock` | `bcd99652cad35fd81f02fcab219e4f5268155306a7041421a1d2a5bb0279f625` | `e4a41fb4f123f8c66edca43da0c03e7325a78fa8e80bd45a10e8833b8f3872ef` |
| `tests/benchmarks/Cargo.lock` | `3dae0024138d33444017d08c42ce40380c66f064e0cc6321ae28206b91346d6c` | `04e41b29c4dbac74ff3b4b1ac44ac1f3bc4c4aadaab563bd1959a388c6b54ba1` |

Linux、macOS 的 CI 检出与 LF Git 原件一致。cargo-audit 0.23.0 以 RustSec 快照 `7720381b` 复扫 `7b25320d` 的双锁，漏洞和提示均为 0。双锁、依赖和根包身份与 `2e664a32` 一致，沿用 80 个精确版本的索引核对和 164 份许可原文证据，撤回为 0。每锁 9 个构建图外的 registry 包也列入扫描。 [本轮终扫摘要](review.json) · [RustSec 快照](https://github.com/RustSec/advisory-db/commit/7720381ba9643c278c87f0a39c94c5e129d1522d) · [前一候选的索引与许可](identity.json)

## 登记范围与发布签收

五项 registry 与 UseDocs 均为 `planned`，本轮可升级模块为空。以下是阻断闭合后由中枢签收的范围。`std.*` 为对应 `stdlib.*` 的导入别名。 [正式登记](../../../../module-registry.json) · [逐项复审](review.json)

| 模块 | 后续可签收范围 | 冻结排除 |
| --- | --- | --- |
| `stdlib.hash` | SHA-256/384/512 整块摘要、原始字节及小写十六进制 | 流式、隐式编码、弱算法、口令派生 |
| `stdlib.hmac` | 同三算法整块签名与完整标签验证 | 截断、流式、密钥导入导出 |
| `stdlib.csprng` | 三平台系统源、请求内 `Secret` 的取熵、长度、销毁 | 用户 seed、原始字节导出、非系统回退、跨线程或进程传递 |
| `stdlib.aead` | ChaCha20-Poly1305 固定帧、auto/caller nonce、认证后交付 | 其他算法、密钥持久化与导入导出、快照后复用、应用层防重放 |
| `stdlib.tls` | TLS 1.3 客户端、固定 Mozilla 根、ASCII DNS/SNI、单 ALPN、抽象字节传输 | 广泛互操作、TLS 服务端、TLS 1.2 协商、mTLS、证书固定、自定义或在线根、完整 IDNA、实时撤销、会话恢复、0-RTT、秘密导出 |

微架构侧信道、物理攻击、宿主或内核失陷、同权限内存窃取、换页及异常终止残留、透明快照回滚均在冻结测试边界外。CA 误签和实时撤销缺失属于保留风险。B8 继续受限交接，`b8_started=false`，网络和 HTTP 仍按 B8 开工门禁裁定。 [冻结威胁模型](../../../20o-b7-0-freeze.md#一威胁模型) · [B8 交接](../entry-20261205-b7-7b/b8-handoff.json)

签收前需闭合 B7-FINAL-03，将 `7b25320d` 的源码、双锁、根包、实际 CI 与发布产物登记完整，并按冻结要求在状态变更前刷新依赖公告。星崽与具名发布责任人需确认 SEC-001 覆盖的最终产物、责任和期限，书面记录 RFC 8448 完整回放 `unavailable`，并按修订 2 签收实际性能工件。 [签收条款](../../../20o-b7-0-freeze.md#九向量与独立审阅) · [前置条件](review.json)
