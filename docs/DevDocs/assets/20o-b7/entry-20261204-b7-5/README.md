# B7-5 TLS 基础内核回执

实施基线为 `6fd54f04`，本地验收包含后续文档基线 `87242d1d`。Runtime 在 Windows x64 MSVC、Linux x64 GNU 和 macOS ARM64 的目标条件下编译私有客户端模块。B7-6 接入句柄归属、别名、代际和每请求八个会话槽。B8 接入实际传输。 [冻结件](../../../20o-b7-0-freeze.md#六tls-客户端和字节传输) · [机器契约](../entry-20261204-b7-0/freeze.json) · [能力契约](../../../20d-capability-context.md#b7-修订2026-12-04)

## 实现映射

| 入口 | 校验与交付 |
| --- | --- |
| `client` | 检查字段类型、位 1 `clock`、位 8 `crypto`、根控制、DNS 名、ALPN 与期限。依次预约进程会话槽、取熵槽、会话保护预算和操作暂存，再分配并启动引擎。检查期限及根控制后交付 `handshaking` 状态和待发 ClientHello。 |
| `feed` | 按能力、根控制、存活、长度、元素、期限、阶段、额度、背压、暂存和分配顺序接纳整片。暂存不完整记录，同一片的多条记录依序交给引擎。完整认证与 ALPN 比较通过后才可交付明文。允许空片检查。 |
| `take_output`、`read` | 检查整数参数、`clock`、根控制、存活、长度、期限和阶段。先分配并填充结果槽，移出不超过请求量的密文或已认证明文，通过最终检查点后交付。 |
| `write` | 检查 `clock`、根控制、存活、长度、元素、期限、`open`、线上额度及队列空间。整片完成加密和排队后返回接受长度。 |
| `eof`、`finish` | `eof` 要求对端认证过的 `close_notify` 及完整记录边界。`finish` 在握手完成后最多排队一次本端通知。双方通知齐备且本端通知已取走时进入 `closed`。 |
| `remaining_ms`、`state`、`destroy` | 剩余时间向上取整，终态为零。`state` 读取已发布阶段，无取时。`destroy` 先销毁引擎、擦除队列并归还会话槽，再交付已观察的根中断。同一状态重复销毁幂等。 |

阶段依次由 `handshaking` 转至 `open`、`closing`、`closed`，协议失败、中断及超时可进入 `failed`。`closing` 仍可排空对端已认证应用数据。正常 `closed` 可继续排空已有数据，`finish` 和 `eof` 幂等。`failed` 中仍可查询阶段和销毁，剩余期限为零。字节交付、发送顺序及实际送达由传输调用者负责。 [状态机](../../../../../core/rust/crates/xiao-runtime/src/tls/mod.rs) · [缓冲](../../../../../core/rust/crates/xiao-runtime/src/tls/buffer.rs)

## 协议与信任

引擎只协商 TLS 1.3，使用显式 ring provider，套件按 `TLS_AES_128_GCM_SHA256`、`TLS_AES_256_GCM_SHA384`、`TLS_CHACHA20_POLY1305_SHA256` 排列。组按 X25519、secp256r1 排列。默认 WebPKI 验证路径校验 DNS SAN、证书链、用途和有效期，rustls 验证 CertificateVerify 和 Finished。证书时钟来自 Runtime 的可信 UTC 墙钟。客户端证书、恢复、0-RTT、密钥日志与秘密提取均关闭。根只取 Mozilla 快照 `webpki-roots 1.0.12`。本地复算 `src/lib.rs` 的 SHA-256 为 `450571c348b121e61b516aaaaf3f3754354faabaf67f24b6bb3f18ca007b360b`，与冻结候选相符。 [客户端配置](../../../../../core/rust/crates/xiao-runtime/src/tls/config.rs) · [依赖与根摘要](../entry-20261204-b7-0/candidates.json)

域名限定为 1～253 个 ASCII 字节和至少两个点分 LDH 标签。每标签 1～63 字节，首尾必须为字母或数字，末标签全为字母。拒绝空标签、尾点、IP、通配符、Unicode 和任意大小写的 `xn--` 前缀。统一下折后的名称供 SNI 与 DNS SAN 共用。ALPN 为空时省略扩展，非空只接受 1～32 字节的 `[A-Za-z0-9._/-]` 单值，协商结果必须逐字相同。

两份锁文件均将 `rustls 0.23.45 → 0.23.48`、`webpki-roots 1.0.9 → 1.0.12`、`rustls-webpki 0.103.15 → 0.103.17`、`zeroize 1.9.0 → 1.9.2`，并给 Runtime 增加 `rustls` 和 `webpki-roots` 两条依赖边。`ring` 保持 `0.17.14`，`rustls-pki-types` 沿用工作区的 `1.15.1`。Runtime 常规构建直接向 rustls 请求 `ring` 与 `std`。单测开启 `tls12` 以构造失败用旧协议对端。工作区及基准测试构建与既有包管理器 `ureq` 合并特性，rustls 因此另编译 `logging` 和 `tls12`。B7-5 客户端的协议、套件与密钥日志配置在这两类构建中均相同。仓库生产入口未安装 Rust `log` 记录器，嵌入方为工作区合并构建打开 rustls 跟踪日志时可触及上游的证书跟踪点。 [Runtime 清单](../../../../../core/rust/crates/xiao-runtime/Cargo.toml) · [工作区锁](../../../../../core/rust/Cargo.lock) · [基准锁](../../../../../tests/benchmarks/Cargo.lock)

## 队列、期限与失败

应用明文、待发密文各有 131,072 字节的固定队列。出站明文在有空间时整片就地交给引擎，入站密文最多暂存一条记录及当前调用片段。每次交付上限是 16,384 字节。两个方向累计线上字节独立计费，各 16,777,216 字节，握手各 262,144 字节。Runtime 为每个活动引擎预留 2,097,152 字节，进程最多持有 32 个会话，取熵与 CSPRNG、AEAD 共用 64 个并发槽，暂存计入 128 MiB 保护账本。rustls 同时设置缓冲上限。依赖内部的峰值需由观测验证。

期限参数为 1～120,000 毫秒，从启动引擎前的单调读数起算，握手和会话共用。入口及引擎更新前后检查根控制和期限。`TLS_BACKPRESSURE` 允许先排空队列后重试原片，受控分配失败允许重试，二者保留原期限和未移出数据。本地可判的额度拒绝使用 `TLS_LIMIT_EXCEEDED`。进入引擎后发现超限、协议失败、根中断或超时会丢弃引擎和所有未交付数据，已预约的入站字节仍计费。引擎和验证错误统一用 `TLS_FAILED` 静态文本，超时用 `TLS_TIMEOUT`。失败后的会话不自动重试。

自有记录、队列、暂存片段和未发布整数槽在消费、销毁或失败时用 `zeroize` 擦除。ring/rustls 管理的流量密钥与缓冲随引擎丢弃。依赖内部派生材料、栈、寄存器、分配器历史、换页和异常退出的覆盖边界沿用冻结件。 [共享预算](../../../../../core/rust/crates/xiao-runtime/src/crypto.rs) · [秘密生命周期](../../../20o-b7-0-freeze.md#四csprng-与秘密生命周期)

## 测试矩阵

| 场景 | 覆盖 |
| --- | --- |
| 协商 | 进程内 rustls 对端，TLS 1.3 进入 `open`，小写 SNI，精确 ALPN 和空 ALPN，secp256r1 HelloRetryRequest，握手尾与应用记录同片。 |
| 认证拒绝 | DNS SAN 不匹配、Mozilla 根拒绝本地测试链、证书过期、坏墙钟、仅 TLS 1.2、ALPN 缺失与大小写不匹配、篡改密文。 |
| 传输和关闭 | 短分片、多记录、双向读写、KeyUpdate、本端与对端先关闭、通知最后一字节交付后进入 `closed`、残缺记录的 EOF 拒绝。 |
| 长度与额度 | 入口长度、类型、字节，两个 128 KiB 队列、背压重试、双向会话及握手额度、32 个会话槽、64 个取熵槽、共享保护预算。 |
| 期限、原子性与擦除 | 期限上取整、根中断优先、引擎更新后超时、实际分配失败注入、入队前后中断、发布前中断、显式销毁与析构擦除。 |
| 私有峰值 | 测试长证书消息的增量堆分配及 Runtime 固定队列，检查低于 2 MiB。 |

测试使用本地 P-256 证书，SAN 为 `server.xiao.test`，固定墙钟在 2026-12-05 校验成功、2027-03-01 校验失败。服务器证书有效期为 2026-12-04 01:32:54 UTC 至 2027-02-02 01:32:54 UTC。DER 和 PKCS#8 二进制由本地 OpenSSL 3.5.5 生成，仅由 `cfg(test)` 引用。 [契约用例](../../../../../core/rust/crates/xiao-runtime/src/tls/tests.rs) · [测试根](fixtures/root.der) · [服务器证书](fixtures/server.der)

本次实跑为 Windows x64 MSVC。仍待验证项包括 Linux 和 macOS 原生执行、OpenSSL 4.0.4 互操作、RFC 8448 固定握手样本、真实 Mozilla 链正例、三平台压力及产品发布审阅。 [发布验收范围](../../../20o-b7-0-freeze.md#九向量与独立审阅)

## 验证证据

运行记录位于仓库的 `target/b7-5/`，含命令、两条输出流和退出码。当前环境为 Rust 1.96.0、Windows x64 MSVC。Cargo 验证使用本地冻结依赖缓存，新增的 TLS 用例只在进程内交换字节。工作区原有套件中包含使用本机回环的包管理和驱动器用例。

| 检查 | 结果与证据 |
| --- | --- |
| 开发及发布版 TLS 精确用例 | 各 1 通过、0 失败、0 忽略。见 `exact-dev-final`、`exact-release-final`。 |
| 发布版工作区测试 | 209 组，1,981 通过、0 失败、82 既有忽略。见 `workspace-release-final`、`workspace-release-summary.json`。 |
| Clippy 与格式 | 见 `clippy-final`、`fmt-final`。 |
| 文档覆盖率 | 总体 13,902/15,386（90.35%），公共 6,487/6,487（100%）。见 `coverage-final`。 |
| 文档与布局 | 见 `docs-final`、`usedocs-final`、`layout-final`。 |
| 依赖身份与特性 | 见 `dependency-identity.log`、`runtime-features`、`workspace-features`。 |
| 差分空白检查 | 见 `git-diff-check-final`。 |

首次测试辅助函数将检查点推断为单一函数项，改用 `FnMut` 后通过编译。测试夹具也校正了能力诊断字段、半往返发送设置及会话累计计数。首次文档覆盖率为 89.54%，补齐 TLS 声明的 Rustdoc 后达标。文档检查的目录链接已改为夹具文件链接。

```powershell
cargo test --offline --locked --manifest-path core/rust/Cargo.toml -p xiao-runtime --lib tls::tests::frozen_contract -- --exact
cargo test --release --offline --locked --manifest-path core/rust/Cargo.toml -p xiao-runtime --lib tls::tests::frozen_contract -- --exact
cargo test --release --offline --locked --manifest-path core/rust/Cargo.toml --workspace --no-fail-fast
cargo clippy --offline --locked --manifest-path core/rust/Cargo.toml --workspace --all-targets -- -D warnings
cargo fmt --manifest-path core/rust/Cargo.toml --all --check
bun tools/doc-coverage/src/cli.ts --total-threshold 90 --public-threshold 100
bun run check:docs
bun run check:usedocs
bun run check:layout
cmd /c git diff --check
```
