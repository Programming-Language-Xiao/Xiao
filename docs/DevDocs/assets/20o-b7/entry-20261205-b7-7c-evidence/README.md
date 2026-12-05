# B7-7C 边界与压力证据（部分）

本批补齐确定性边界回归与 Linux fork 用例；TLS 证书体上限/压力用例与 RFC 8448 回放仍在修正，未计入通过。 [B7-7B 裁定](../../../20o-b7-closeout.md) · [B7-7C 性能](../entry-20261205-b7-7c-perf/README.md)

## 已通过

- `crypto::tests::b7_hash_hmac_corpus`：固定种子 xorshift 语料，三算法边界 0/1/255/256/65,536/65,537 字节与 12 个随机长度；与 ring 参考实现逐字节比较，非法元素/超限路径拒绝，种子与语料摘要打印可复跑。
- `aead::tests::b7_aead_corpus`：RFC 8439 与确定性随机帧的 round-trip、篡改/错 AD/错 nonce 拒绝、长度边界；固定种子。
- `crypto_intrinsics` 四条既有回归：能力先于检查点、输出分配可重试、请求限额/取消、请求归属与代际。
- `tests/b7_linux_fork.rs`：Linux 单线程 fork 后父请求/句柄在子进程被 `X06-RUNTIME-025` 拒绝且不进入检查点，子进程新建请求可用，父进程继续可用。测试自身的空数组断言已改为长度/内容比较，需 Linux CI 执行。

## 未通过/暂挂

- `tls::tests::evidence::{b7_tls_corpus,b7_rfc8448_messages,b7_tls_worst_case,b7_protected_budget}` 暂不编译：证书消息夹具在 65,535 字节体时被 rustls 以 `message buffer full` 拒绝，说明夹具上限假设不成立；需重做消息体上限/重组夹具后再作为 128 MiB 压力与最坏链证据。当前不计入任何通过项。夹具与生成脚本保留在证据目录。
- RFC 8448 固定回放：已存 client/server 二进制夹具与失败身份检查，但会话 ID/密钥调度无法在公开 API 内复现，尚需可行性结论。
- 本批未新增 CI 接线；上述 `#[ignore]` 用例由后续批修正后再接入。

## 结论

边界语料与 fork 证据可用；TLS 压力/最坏链与 RFC 8448 未完成，B7 仍保持**待收口**，不得升级 registry。
