---
id: library.csprng
title: 取系统随机字节并检查长度
status: verified
audience: learner
module: stdlib.csprng
stage: 20O-B7
version: "0.1.0"
related:
  - README.md
  - ../../DevDocs/20o-b7-0-freeze.md
---

# 取系统随机字节并检查长度

示例使用 Runtime ABI 1.24。将代码保存为 `main.xiao`，以示例所列掩码授权运行。通过 `stdlib.csprng` 导入同一个模块时，输出相同。 [冻结契约](../../DevDocs/20o-b7-0-freeze.md)

掩码 `0x120` 授予取熵与标准输出。随机数据只驻留于 `Secret` 句柄，`size` 返回公开长度。可在同一请求中将匹配长度的句柄交给 HMAC。取熵失败时按 `CSPRNG_ENTROPY_FAILED` 结束敏感操作，勿改用普通随机 API。销毁后同一身份的所有别名均失效。

三平台教程已调用系统熵源，并核对公开长度与错误输出。验收范围是请求内不透明 `Secret` 的取熵、长度和销毁。用户种子、秘密字节导出与可预测回退均在排除范围内。Linux fork 和独立熵等待复验仍待补齐，本页保持 `planned`。 [B7 验收裁定](../../DevDocs/20o-b7-closeout.md#验收裁定)

<!-- b7-source -->
```xiao
import std.csprng as csprng

secret = csprng.read(32)
print(csprng.size(secret))
csprng.destroy(secret)

try
    csprng.read(0)
catch failure as Error
    print(error_code(failure))
```

标准输出为 UTF-8，使用 LF 换行。退出码为 0，标准错误为空。

<!-- b7-stdout -->
```text
32
CSPRNG_INVALID_LENGTH
```
