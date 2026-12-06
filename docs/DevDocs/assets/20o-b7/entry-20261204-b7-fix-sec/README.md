# B7-FIX-SEC 实施回执

## B7-SEC-002

`hash.digest`、`hash.hex_digest`、`hmac.sign`、`hmac.verify` 都用 `SensitiveBytes` 持有 Runtime 自有的消息暂存。第一次分配成功即由该类型接管。后续申请成功后才开始复制，已写入字节在析构时以 `zeroize` 擦除，随后释放底层分配。成功、后端异常和受控中断都经过同一析构。 [复审与复现索引](../entry-20261204-b7-sec/README.md#发现与处置) · [冻结秘密生命周期](../../../20o-b7-0-freeze.md#四csprng-与秘密生命周期) · [共享封装](../../../../../core/rust/crates/xiao-runtime/src/crypto.rs)

共享类型及测试观测从 AEAD 提取。AEAD 的钥材和操作暂存继续通过该类型清理，待交付整数槽仍由 `PendingOutput` 清理。hash 与 HMAC 沿用既有分配、校验和检查点顺序、保护预算、错误身份及公开签名。HMAC 密钥继续借读，`verify` 在独立检查两边标签长度后执行原有的单次常量时间比较。 [hash](../../../../../core/rust/crates/xiao-runtime/src/hash/mod.rs) · [HMAC](../../../../../core/rust/crates/xiao-runtime/src/hmac/mod.rs) · [AEAD](../../../../../core/rust/crates/xiao-runtime/src/aead/mod.rs)

**B7-SEC-001 本批不处理。** 该项涉及依赖特性合并，交由书面接受或裁定流程。 [复审处置](../entry-20261204-b7-sec/README.md#发现与处置)

## 擦除回归

`crypto::tests::message_scratch_zeroized` 以 2,049 个非零合成字节逐一调用四个实际入口。测试在 `SensitiveBytes::drop` 内、底层 `Vec` 析构前读取已写入区间，仅记录长度与全零标记。每条路径返回后同时核对堆存活字节和保护内存预约均归零。 [回归源码](../../../../../core/rust/crates/xiao-runtime/src/crypto_tests.rs)

| 场景 | `hash.digest` | `hash.hex_digest` | `hmac.sign` | `hmac.verify` |
| --- | --- | --- | --- | --- |
| 成功返回 | 2,049 字节全零 | 2,049 字节全零 | 2,049 字节全零 | 2,049 字节全零，验证为真 |
| 消息暂存分配失败 | 无缓冲 | 无缓冲 | 无缓冲 | 无缓冲 |
| 第二块缓冲分配失败 | 已分配、写入 0 字节 | 已分配、写入 0 字节 | 已分配、写入 0 字节 | 已分配、写入 0 字节 |
| 注入后端异常 | 2,049 字节全零 | 2,049 字节全零 | 2,049 字节全零 | 2,049 字节全零 |
| 检查点中断 | 覆盖全部 10 处 | 覆盖全部 10 处 | 覆盖全部 10 处 | 覆盖全部 11 处 |

两处申请故障都须命中指定大小并返回既有分配错误。后端注入在实际入口的异常捕获边界中被消费，返回 `CRYPTO_INTERNAL`。检查点覆盖入口和验证、分配前后、两处复制中断、后端前后及交付。复制中断分别验证 1,024、2,048 个已写入字节全零，复制完成后的中断验证完整消息全零。 [故障注入与断言](../../../../../core/rust/crates/xiao-runtime/src/crypto_tests.rs)

## 验证证据

在 Windows x64 MSVC、Rust 1.96.0 上执行，工作区基线为 `40dd31558cec3f4b8e33f0e65c4a56bb61e261c3`。原始日志保存在工作区 `target/b7-fix-sec/`，同名前缀下的 `.command`、`.stdout.log`、`.stderr.log` 和 `.exit` 分别记录命令、输出和退出码。

| 检查 | 结果 | 证据前缀 |
| --- | --- | --- |
| 新回归 | 开发与发布配置各 1 通过、0 失败、0 忽略，均退出 0 | `exact-dev-b7-sec-002`、`exact-release-b7-sec-002` |
| B7 原有精确测试 | hash、HMAC、CSPRNG、AEAD、TLS 在两种配置逐项复跑，各 1 通过、0 失败、0 忽略，均退出 0 | `exact-{dev,release}-{hash,hmac,csprng,aead,tls}` |
| Rust 工作区发布测试 | 212 组，2,008 通过、0 失败、88 既有忽略，退出 0 | `workspace-release`、`workspace-release.summary.json` |
| Clippy、fmt | 均退出 0 | `clippy`、`fmt` |
| docs、UseDocs、layout | 均退出 0 | `docs`、`usedocs`、`layout` |
| 文档覆盖率 | 总体 14,085/15,573（90.45%），公共 API 6,518/6,518（100%），退出 0 | `coverage` |
| Git 空白与冻结范围 | 空白检查退出 0。冻结契约、全部 Cargo 清单和两份锁相对基线差异检查退出 0 | `git-diff-check`、`frozen-scope` |

```powershell
cargo +1.96.0 test --frozen --manifest-path core/rust/Cargo.toml -p xiao-runtime --lib crypto::tests::message_scratch_zeroized -- --exact
cargo +1.96.0 test --release --frozen --manifest-path core/rust/Cargo.toml -p xiao-runtime --lib crypto::tests::message_scratch_zeroized -- --exact
```
