# B7-7E-INTEROP 互操作与取消顺序证据

2026-12-06 在 Windows x64 MSVC 上从 `79bc3e31da43411d9a32b6c57b502d9714ed648a` 的 Git 快照重建，tree 为 `7d28769fb110cf14610ea4f35879855495a76d8c`。使用 Rust 1.96.0 和锁定的依赖。发布静态库、Rust 库、测试二进制及对端的 SHA-256、构建命令和执行参数均可在回执核对。 [机器回执](evidence.json) · [构建日志](logs/build.log)

## TLS 互操作

| 用例 | 结果 | 绑定产物 |
| --- | --- | --- |
| OpenSSL 4.0.4 回环 | `TLSv1.3`、`TLS_AES_128_GCM_SHA256`、`xiao-test/1.0`，反转回显 6 字节，经双方 `close_notify` 到达 `closed`，双端退出 0 | 候选的 `release` 配置测试二进制，沿用 B7-7A 的测试 CA 和固定时钟。回执列出服务端叶证书与测试信任根的 DER SHA-256。 [回环日志](logs/openssl-loopback.log) |
| `www.mozilla.org:443` 公网握手 | 发布探针通过内置 Mozilla 根和 DNS 名称验证，进入 `open`，协商 `http/1.1`。候选测试会话报告 `TLSv1.3`，下发的三张证书逐张匹配同地址对照链 | `tls-public.exe` 链接普通发布 `libxiao_runtime.rlib`。候选 `release` 配置测试二进制另取已认证会话的证书摘要，对照连接报告 ISRG Root X1，根指纹匹配冻结的 `webpki-roots 1.0.12` 源。 [公网日志](logs/mozilla.log) · [公开链摘要](logs/mozilla-chain.json) |

## 取消与期限

原生探针链接候选 `xiao_runtime.lib`，由 `xiao_runtime_env_run_native` 接纳运行控制。CSPRNG 在 `BCryptGenRandom` 的探针导入处等控制线程，放行后调用真实系统 API。五组受控等待为 45.3 µs～1.014 s，系统 API 调用耗时为 329.9～664.8 µs。TLS 从公开 `tls_client` 创建会话，在 100 ms 会话期限后经 `tls_feed` 提交一个记录头字节。 [原生探针](probes/root-order.c) · [原生运行日志](logs/root-order.log)

| 检查点可见的根控制 | `csprng.read` | `tls.feed`，会话已到期 |
| --- | --- | --- |
| 无根中断 | 成功发布 32 字节的 Secret 句柄并销毁 | `TLS_TIMEOUT`，状态 6 |
| 仅根取消 | `X09-DRIVER-001`，状态 8 | `X09-DRIVER-001`，状态 8 |
| 仅根截止 | `X09-DRIVER-002`，状态 8 | `X09-DRIVER-002`，状态 8 |
| 根取消先发生，随后根截止 | `X09-DRIVER-001`，状态 8 | `X09-DRIVER-001`，状态 8 |
| 根截止先发生，随后根取消 | `X09-DRIVER-001`，状态 8 | `X09-DRIVER-001`，状态 8 |

- 所有受中断的原生调用均保留输出槽哨兵。CSPRNG 的五组场景均在同进程的新请求中成功重试。候选内核的受控测试分别注入根取消和根截止，持有预约时使用真实系统熵填充，随后断言 32 字节缓冲全部擦除、秘密槽与取熵槽各从 1 回到 0、保护预算从 32 字节回到 0。 [额度测试](probes/entropy-quota-test.rs) · [额度日志](logs/entropy-quota.log) · [冻结用例复跑](logs/csprng-frozen.log)
- TLS 最坏链精确用例复跑了握手尾片上的两个顺序。同一检查同时可见根取消与会话到期时交付根取消。先观察到会话到期时交付 `TLS_TIMEOUT`，后续根取消仍沿根中断通道返回。两组均无尾片发布，关闭引擎并归还保护预算。原生 ABI 队列与绝对会话期限测试也已精确复跑。 [TLS 尾片日志](logs/tls-deadline.log) · [TLS ABI 日志](logs/tls-abi.log)

## 复跑与范围

构建普通发布库后，在隔离快照的 `tls/tests.rs` 追加 B7-7A 探针，在 `csprng/tests.rs` 追加本批额度测试。使用 `cargo test --release --lib --features b7-evidence --no-run` 生成测试二进制，通过 B7-7A `tls.py` 的 `--client`、`--openssl` 和 `--output-dir` 传入本次路径。精确用例的参数、实际退出码和门禁状态均在回执中。归档日志的摘要以 UTF-8 LF 字节为准。 [B7-7A 探针](../entry-20261204-b7-7a/probes/tls.py) · [本批命令](evidence.json) · [门禁日志](logs/validation.log)

工作区首轮的 `b7_dual_imports_and_isolation` 在创建临时包目录时遇到 `AlreadyExists`。该用例在新的 `TEMP` 和 `TMP` 下精确复跑通过。全工作区使用独立临时目录复跑退出 0，其测试清单共 2,010 条通过、0 条失败、88 条按用例标记跳过。工作区 Clippy、格式、文档覆盖率、文档、UseDocs、布局和 `git diff --check` 均退出 0。 [门禁日志](logs/validation.log)

未覆盖项包括 Linux 与 macOS 的本批互操作和受控等待、真实内核熵短缺下的阻塞和等待时长、其他公网端点及信任链、VM 产品入口的同一竞争矩阵、70,000 字节证书体入站与 RFC 8448 完整飞行回放。本批 OpenSSL 正例使用测试信任配置，公网链摘要来自候选测试会话及同地址对照连接。原生入口检查槽发布及重试，逐项预约和缓冲擦除由候选内核测试观察。
