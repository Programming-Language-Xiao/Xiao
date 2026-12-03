# 用随机句柄签名与验证

B7-0 教程草案，登记候选为 planned。预期空 stderr，退出 0。[冻结契约](../../../../20o-b7-0-freeze.md)

掩码 `0x120` 授予取熵与标准输出。示例用系统源生成 32 字节的 `Secret`，验证完整标签，再改动标签的第一个字节并验证失败。标签长度错误可通过 `error_code` 检测。SHA-384 和 SHA-512 分别需要 48 和 64 字节密钥。标签用于消息认证，密钥和业务上下文由调用方分域。

```xiao
import std.hmac as hmac
import std.csprng as csprng

key = csprng.read(32)
message = [72, 105]
tag = hmac.sign("sha256", key, message)
print(hmac.verify("sha256", key, message, tag))
tag[0] = (tag[0] + 1) % 256
print(hmac.verify("sha256", key, message, tag))
csprng.destroy(key)
```

预期标准输出

```text
true
false
```
