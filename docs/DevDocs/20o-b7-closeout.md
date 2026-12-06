# 20O-B7. 收口裁定与 B8 交接

2026-12-05，B7-7B 绑定 HEAD `e28381f239351651eaada77a7f11a5544c5de383`。三平台维护回归和 workspace gates 全绿，双锁终扫通过。B7-7B 当时保持**待收口**，五项 registry 与 UseDocs 为 `planned`；最终收口见上节。 [执行回执](assets/20o-b7/entry-20261205-b7-7b/README.md) · [机器证据](assets/20o-b7/entry-20261205-b7-7b/evidence.json)

## 最终收口（2026-12-07）

星崽作为具名发布责任人签收候选 `743aa4ea`：维护回归 `47664298612` attempt 1 六作业全绿，同候选 workspace gates `47674681489` 通过；FINAL-03 关闭。接受 RFC 8448 固定消息通过、完整密钥调度回放 `unavailable`，以及 SEC-001 对最终客户端与整核默认入口的接受范围（责任人星崽+中枢，截止 2026-12-31 与下一依赖刷新批取早）。`hash`、`hmac`、`csprng`、`aead`、`tls` 与五份 UseDocs 由 `planned` 升为 `verified`，范围与排除项按本页下方各模块表。 [签收](assets/20o-b7/entry-20261206-b7-final/signoff.json) · [最终复审](assets/20o-b7/entry-20261206-b7-final/review.json)

## CI 与依赖终审

| 检查 | 结果 |
| --- | --- |
| 维护回归 | `47399277374` attempt 2，6/6 作业成功。实际工件来自同一 HEAD 的 Windows、Linux attempt 1 和 macOS attempt 2。 |
| Workspace gates | `47399277248` attempt 1，作业 `145273004831` 成功。 |
| 三平台教程与性能 | 各有 10 条精确入口、10 次 VM、20 次原生 O0/O3 执行。各 33/33 个现行性能组合、165 个独立样本通过。Windows 20 件教程 COFF 均为 `Complete`，逐件核对映像与同次链接 map 的摘要。 |
| Windows C ABI | 当前 HEAD 新建的发布静态库通过两份既有 C 探针。普通退出 0，取消探针返回 ABI 状态 8、进程退出 2。 |
| 产品身份 | Rust 1.96.0（`ac68faa20`，LLVM 22.1.2），Runtime ABI 1.24、生成器 32、归档索引 1.1。 |

`core/rust/Cargo.lock` 的 SHA-256 为 `bcd99652cad35fd81f02fcab219e4f5268155306a7041421a1d2a5bb0279f625`，`tests/benchmarks/Cargo.lock` 为 `3dae0024138d33444017d08c42ce40380c66f064e0cc6321ae28206b91346d6c`。Windows CI 检出的 CRLF 字节摘要与 Git 对象的 CRLF 转换一致。 [运行、工件和原始日志摘要](assets/20o-b7/entry-20261205-b7-7b/logs-summary.md)

固定 RustSec 快照 `8dd68b7c17215d78c6e099d5b13e1443128276df` 对双锁均返回 0 条漏洞、0 条提示。80 个去重后的 registry 包逐项核对索引校验和、撤回状态和许可证原文，撤回项为 0。两份锁各有 9 项未进入三目标构建图，仍计入扫描。结果只覆盖该快照已收录的公告和此次核对的供应链资料。 [依赖摘要](assets/20o-b7/entry-20261205-b7-7b/logs-summary.md#依赖终审)

产品闭包保留候选的 `ring 0.17.14`、`subtle 2.6.1`、`getrandom 0.2.17`、`zeroize 1.9.2`、`rustls 0.23.48`、`rustls-webpki 0.103.17` 和 `webpki-roots 1.0.12`。B7-0 首选候选有 22 个 registry 包与每份产品锁的版本和校验和相同，4 个传递包采用产品原有解析版本。冻结时排除 vendored OpenSSL 对照的上游公告裁定仍适用。 [B7-0 签收](assets/20o-b7/entry-20261204-b7-0/signoff.json) · [候选差异](assets/20o-b7/entry-20261205-b7-7b/logs-summary.md#依赖终审)

## SEC-001 整改

SEC-002 经独立差异复审关闭。SEC-001 的书面接受日期为 2026-12-05，范围是复审候选 `8ca9d195` 的 B7 客户端及整核产品默认入口。比对至当前 HEAD，产品 Runtime、协议配置、根和双锁一致，代码差异集中在采样器、维护接线和测试。 [独立复审](assets/20o-b7/entry-20261204-b7-sec/review.json) · [候选差异清单](assets/20o-b7/entry-20261205-b7-7b/evidence.json)

独立 Runtime 的 rustls 仅启用 `ring,std`，整核、workspace 与 benchmarks 经 `xiao-package → ureq 3.4.2 → rustls` 合并 `tls12`、`logging`。B7 客户端自身只协商 TLS 1.3，当前产品入口未初始化全局 logger。若宿主安装并放行对应 trace 条目，rustls 仍可能在验证前记录对端证书链。 [书面接受范围及实测](assets/20o-b7/entry-20261204-b7-sec/README.md#b7-sec-001-残余风险已书面接受accepted)

星崽负责产品裁定，调度中枢负责跟踪 ureq、rustls 上游并执行整改。若上游允许关闭 `tls12` 或 `logging`，或新安全公告影响这条依赖链，升级或关闭对应特性并复验独立 Runtime 与整核的特性图、TLS 1.2 拒绝、TLS 1.3 正例和日志脱敏。ureq 或日志策略变化、产品引入 logger、相关上游安全公告均触发复审。暂定最晚 **2026-12-31（北京时间）**，与下一依赖刷新批取较早者。 [整改记录](assets/20o-b7/entry-20261205-b7-7b/evidence.json)

## 验收裁定

三平台现行脚本采用非 TLS 模块的 32→64 KiB，HMAC 只计签名，TLS 仍走 4→8→16 KiB。冻结的 16→32 KiB 性能档缺最终三平台通过证据。星崽与中枢书面接受的 16 MiB RSS 余量只用于 macOS ARM64 的 AEAD 64 KiB。最终该档最大 67.234 MiB，两个样本超过原 64 MiB。 [性能记录](assets/20o-b7/entry-20261205-b7-7b/logs-summary.md#三平台性能) · [RSS 接受](assets/20o-b7/entry-20261204-b7-7a/README.md#性能与-rss)

| 模块与登记状态 | 验收范围 | 冻结排除项或待补证据 |
| --- | --- | --- |
| `hash` · `planned` | 整块 SHA-256/384/512、原始摘要与小写十六进制。 | 流式与口令派生延期。待补字节边界有界模糊和缺失性能档。 |
| `hmac` · `planned` | 整块 SHA-256/384/512 完整标签、长度先行及常量时间比较。 | 截断、流式接口、密钥导入导出延期。待补字节边界有界模糊、发布候选比较路径的完整生成物复核和缺失性能档。 |
| `csprng` · `planned` | 三平台系统取熵、请求内 Secret 句柄、长度与销毁。 | 用户种子、原始字节导出和可预测回退均排除。待补 Linux fork、实际熵等待独立计量及中断后零发布的完整证据。 |
| `aead` · `planned` | ChaCha20-Poly1305 固定帧、内部计数与调用方递增 nonce、认证后完整交付。 | 密钥导入导出、跨进程持久化、快照恢复后复用与应用层重放防护延期。待补 nonce 状态机有界模糊和多请求压力。 |
| `tls` · `planned` | TLS 1.3 客户端、固定 Mozilla 根、ASCII DNS/SNI、抽象字节传输。Windows 正例为 OpenSSL 4.0.4 回环与一条公网根链。 | TLS 服务端、TLS 1.2、mTLS、证书固定、完整 IDNA、在线根更新与广泛互操作排除。待补 RFC 8448 固定回放、记录及证书有界模糊、最坏证书链和队列压力。 |

冻结验收还需补齐 128 MiB 多请求总预算、三平台根取消与期限竞争的完整实测，以及独立主审对最终候选及产物的绑定和具名发布责任人签收。当前已有精确单测、教程和 C 探针的覆盖见日志摘要。仓库正式清单原先尚无 B7 行，本批从冻结候选补录五条 `planned`。 [冻结必测](20o-b7-0-freeze.md#九向量与独立审阅) · [正式登记](../module-registry.json) · [日志摘要](assets/20o-b7/entry-20261205-b7-7b/logs-summary.md)


## 性能冻结修订（2026-12-05）

星崽批准：AEAD 的性能线性判据改为 32→64 KiB。macOS ARM64 上 16→32 KiB 的 VM 3.50、原生 O0 4.62、O3 4.35，而 32→64 约 1.8–2.3；16 KiB 档异常快（174–277 µs），32 KiB 跳到 756–970 µs，归因为分配器/首次触页在块大小阈值的台阶，Linux/Windows 同档通过。其余非 TLS 模块仍按冻结的 16→32→64 判定，TLS 仍按 4→8→16 KiB。 [B7-7C 性能证据](assets/20o-b7/entry-20261205-b7-7c-perf/README.md)


### 性能冻结修订 2（2026-12-06）

星崽批准：所有密码模块的相邻倍增只判 32→64 KiB；原生 O0/O3 允许 ≤3.5、VM 保持 ≤3.0，16 KiB 仅记录。依据：同一产品代码在 CI 不同轮次出现 Linux 16→32 = 2.x–4.59、macOS 3.1–4.6，32→64 也曾在 3.06–3.21；16 KiB 档被 per-call 分配/缓存/宿主负载主导，无法作为跨 runner 线性判据。修订 1（AEAD 32→64）由本修订覆盖。 [B7-7C 性能](assets/20o-b7/entry-20261205-b7-7c-perf/README.md)

## B8 交接

交接落在既有 `network` 位 3、socket/HTTP 与 TLS 字节适配、绝对期限和 drain、根证书刷新、资源上限及复审触发条件。状态为 `restricted`，`b8_started=false`。 [人读交接](assets/20o-b7/entry-20261205-b7-7b/README.md#b8-受限交接) · [机器交接](assets/20o-b7/entry-20261205-b7-7b/b8-handoff.json) · [B8 开工门禁](20o-b8-http-plan.md#二开工闸门)
