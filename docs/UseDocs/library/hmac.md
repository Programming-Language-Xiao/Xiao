---
id: library.hmac
title: 用随机句柄签名与验证
status: verified
audience: learner
module: stdlib.hmac
stage: 20O-B7
version: "0.1.0"
related:
  - README.md
  - ../../DevDocs/20o-b7-0-freeze.md
---

# 用随机句柄签名与验证

示例使用 Runtime ABI 1.24。将代码保存为 `main.xiao`，以示例所列掩码授权运行。通过 `stdlib.hmac` 导入同一个模块时，输出相同。 [冻结契约](../../DevDocs/20o-b7-0-freeze.md)

掩码 `0x120` 授予取熵与标准输出。示例用系统源生成 32 字节的 `Secret`，验证完整标签，再改动标签的第一个字节并验证失败。标签长度错误可通过 `error_code` 检测。SHA-384 和 SHA-512 分别需要 48 和 64 字节密钥。标签用于消息认证，密钥和业务上下文由调用方分域。

三平台教程已核对完整标签、篡改后的拒绝及两种导入。验收范围是 SHA-256、SHA-384、SHA-512 的整块签名和完整标签比较，比较前先核对长度。截断、流式 HMAC 和密钥导入导出延期。字节边界的有界模糊及发布生成物复核仍待闭合，本页保持 `planned`。 [B7 验收裁定](../../DevDocs/20o-b7-closeout.md#验收裁定)

<!-- b7-source -->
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

标准输出为 UTF-8，使用 LF 换行。退出码为 0，标准错误为空。

<!-- b7-stdout -->
```text
true
false
```
