# 对整块二进制计算摘要

B7-0 教程草案，登记候选为 planned。预期空 stderr，退出 0。[冻结契约](../../../../20o-b7-0-freeze.md)

掩码 `0x020` 仅用于标准输出。API 接收 `int[]`，每项是 0～255 的整数，示例是 UTF-8/ASCII 的 `abc` 三个字节。可选算法为 `sha256`、`sha384`、`sha512`，单块至多 65,536 字节。`digest` 返回原始字节，`hex_digest` 返回小写十六进制。内容摘要应用需要从可信渠道获得参考值。口令存储使用经审阅的口令派生方案。

```xiao
import std.hash as hash

message = [97, 98, 99]
print(len(hash.digest("sha256", message)))
print(hash.hex_digest("sha256", message))
```

预期标准输出

```text
32
ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad
```
