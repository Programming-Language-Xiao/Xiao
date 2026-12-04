---
id: library.tls
title: 初始化客户端并移交待发握手数据
status: planned
audience: learner
module: stdlib.tls
stage: 20O-B7
version: "0.1.0"
related:
  - README.md
  - ../../DevDocs/20o-b7-0-freeze.md
---

# 初始化客户端并移交待发握手数据

示例使用 Runtime ABI 1.24。将代码保存为 `main.xiao`，以示例所列掩码授权运行。通过 `stdlib.tls` 导入同一个模块时，输出相同。 [冻结契约](../../DevDocs/20o-b7-0-freeze.md)

掩码 `0x122` 授予时钟、取熵与标准输出。地址名同时用于 SNI 与证书 DNS SAN 校验。空 ALPN 表示不协商应用协议。示例用内存片段演示产生 ClientHello，输出只含状态和队列是否有字节。建立安全连接还要由 B8 传输层按顺序发送、取回并调用 `feed`，检查期限和取消。在 `open` 状态之前应用数据不可用。调用者须检查 `close_notify` 和传输 EOF。信任根为随构建固定的 Mozilla 快照。

<!-- b7-source -->
```xiao
import std.tls as tls

session = tls.client("example.com", "", 5000)
print(tls.state(session))
outbound = tls.take_output(session, 16384)
print(len(outbound) > 0)
tls.destroy(session)
```

标准输出为 UTF-8，使用 LF 换行。退出码为 0，标准错误为空。

<!-- b7-stdout -->
```text
handshaking
true
```
