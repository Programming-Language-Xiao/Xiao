---
id: library.tls
title: 初始化客户端并移交待发握手数据
status: verified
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

三平台教程已核对内存传输下的客户端启动与待发片段。Windows 互操作实测范围是 OpenSSL 4.0.4 回环和一条 Mozilla 根公网链。验收范围限于 TLS 1.3 客户端、固定根与 ASCII DNS/SNI，排除 TLS 服务端、TLS 1.2、mTLS、证书固定、完整 IDNA 及通用跨平台互操作。RFC 8448 回放和记录、证书的有界模糊证据仍待补齐，本页保持 `planned`。 [B7 验收裁定](../../DevDocs/20o-b7-closeout.md#验收裁定)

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


## CLI crypto 授权

运行包含 TLS 操作的源码：`xiao run main.xiao --allow-crypto`；原生 HTTPS 程序：
`xiao build main.xiao -o client --allow-crypto`，再按示例传入 URL。
该选项显式增加 crypto 位 `0x100`，不包含环境访问；未授权仍拒绝。
证书信任、DNS 名称和 TLS 版本规则保持不变。测试根只存在于隔离夹具，不进入生产默认根。
见 [CLI 能力边界](../tooling/cli/shell.md#显式-crypto-授权) 与
[原生构建](../tooling/cli/build.md)。
