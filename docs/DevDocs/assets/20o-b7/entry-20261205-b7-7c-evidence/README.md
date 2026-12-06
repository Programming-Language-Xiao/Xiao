# B7-7C 边界与压力证据（部分）

本批补齐确定性边界回归与 Linux fork 用例；TLS 证书体上限/压力用例与 RFC 8448 回放仍在修正，未计入通过。 [B7-7B 裁定](../../../20o-b7-closeout.md) · [B7-7C 性能](../entry-20261205-b7-7c-perf/README.md)

## 已通过

- `crypto::tests::b7_hash_hmac_corpus`：固定种子 xorshift 语料，三算法边界 0/1/255/256/65,536/65,537 字节与 12 个随机长度；与 ring 参考实现逐字节比较，非法元素/超限路径拒绝，种子与语料摘要打印可复跑。
- `aead::tests::b7_aead_corpus`：RFC 8439 与确定性随机帧的 round-trip、篡改/错 AD/错 nonce 拒绝、长度边界；固定种子。
- `crypto_intrinsics` 四条既有回归：能力先于检查点、输出分配可重试、请求限额/取消、请求归属与代际。
- `tests/b7_linux_fork.rs`：Linux 单线程 fork 后父请求/句柄在子进程被 `X06-RUNTIME-025` 拒绝且不进入检查点，子进程新建请求可用，父进程继续可用。测试自身的空数组断言已改为长度/内容比较，需 Linux CI 执行。

## TLS 证据（feature 门控）

`tls::tests::evidence` 由 `b7-evidence` feature 门控，默认 workspace 不编译，避免并行预算断言互相干扰；`tools/gates/b7-evidence.py` 以 `--features b7-evidence --test-threads=1` 串行执行，Windows 本机通过：

- `b7_protected_budget`：128 MiB 总保护预算压满、AEAD/秘密/队列/TLS 预留、超限拒绝、释放后重试与最终归零；
- `b7_tls_worst_case`：六级中间 CA（60,000 字节体、P-256 夹具）正例、握手片期限/取消顺序；rustls 服务端在加载身份时即拒绝 70,000 字节超限叶证书，客户端不会收到该飞行；
- `b7_tls_corpus`：固定种子记录切分、握手/应用/关闭交错、截断/篡改与证书深度变体；
- `b7_rfc8448_messages`：RFC 8448 固定 ClientHello/ServerHello 消息与密文摘要（674 字节）逐字段复现；完整密钥调度回放因公开 API 不暴露会话密钥不可行，测试显式断言 `replay=unavailable`。
- `b7_tls_certificate_message_size`：60,000 字节证书体握手 `open` 且无部分明文；70,000 字节体在入站 32,766 字节时 `TLS_FAILED`、阶段 failed、无部分明文、保护额度归零。
- `b7_linux_fork`：Linux CI 实跑通过（子进程拒绝继承请求/句柄、新请求可用、父进程继续可用）。

## 结论

边界语料与 fork 证据可用；TLS 压力/最坏链与 RFC 8448 未完成，B7 仍保持**待收口**，不得升级 registry。
