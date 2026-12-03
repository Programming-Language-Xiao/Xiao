# 初始化客户端并移交待发握手数据

B7-0 教程草案，登记候选为 planned。预期空 stderr，退出 0。[冻结契约](../../../../20o-b7-0-freeze.md)

掩码 `0x122` 授予时钟、取熵与标准输出。地址名同时用于 SNI 与证书 DNS SAN 校验。空 ALPN 表示不协商应用协议。示例用内存片段演示产生 ClientHello，输出只含状态和队列是否有字节。建立安全连接还要由 B8 传输层按顺序发送、取回并调用 `feed`，检查期限和取消。在 `open` 状态之前应用数据不可用。调用者须检查 `close_notify` 和传输 EOF。信任根为随构建固定的 Mozilla 快照。

```xiao
import std.tls as tls

session = tls.client("example.com", "", 5000)
print(tls.state(session))
outbound = tls.take_output(session, 16384)
print(len(outbound) > 0)
tls.destroy(session)
```

预期标准输出

```text
handshaking
true
```
