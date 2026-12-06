---
id: library.hash
title: 对整块二进制计算摘要
status: verified
audience: learner
module: stdlib.hash
stage: 20O-B7
version: "0.1.0"
related:
  - README.md
  - ../../DevDocs/20o-b7-0-freeze.md
---

# 对整块二进制计算摘要

示例使用 Runtime ABI 1.24。将代码保存为 `main.xiao`，以示例所列掩码授权运行。通过 `stdlib.hash` 导入同一个模块时，输出相同。 [冻结契约](../../DevDocs/20o-b7-0-freeze.md)

掩码 `0x020` 仅用于标准输出。API 接收 `int[]`，每项是 0～255 的整数，示例是 UTF-8/ASCII 的 `abc` 三个字节。可选算法为 `sha256`、`sha384`、`sha512`，单块至多 65,536 字节。`digest` 返回原始字节，`hex_digest` 返回小写十六进制。内容摘要应用需要从可信渠道获得参考值。口令存储使用经审阅的口令派生方案。

三平台教程已核对两种导入、VM 与原生 O0/O3。验收范围是单块 SHA-256、SHA-384 和 SHA-512，以及固定的原始摘要或小写十六进制输出。流式摘要和口令派生延期。字节边界的有界模糊证据仍待补齐，本页保持 `planned`。 [B7 验收裁定](../../DevDocs/20o-b7-closeout.md#验收裁定)

<!-- b7-source -->
```xiao
import std.hash as hash

message = [97, 98, 99]
print(len(hash.digest("sha256", message)))
print(hash.hex_digest("sha256", message))
```

标准输出为 UTF-8，使用 LF 换行。退出码为 0，标准错误为空。

<!-- b7-stdout -->
```text
32
ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad
```
