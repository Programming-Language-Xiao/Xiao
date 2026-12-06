---
id: library.aead
title: 用独立密钥演示两种 nonce 模式
status: verified
audience: learner
module: stdlib.aead
stage: 20O-B7
version: "0.1.0"
related:
  - README.md
  - ../../DevDocs/20o-b7-0-freeze.md
---

# 用独立密钥演示两种 nonce 模式

示例使用 Runtime ABI 1.24。将代码保存为 `main.xiao`，以示例所列掩码授权运行。通过 `stdlib.aead` 导入同一个模块时，输出相同。 [冻结契约](../../DevDocs/20o-b7-0-freeze.md)

掩码 `0x120` 授予取熵与标准输出。两把 32 字节密钥都在运行中生成。第一把让库管理计数器，第二把由调用者提供 12 字节 nonce，按大端 96 位数递增。示例只用第二把密钥封装一次。每把密钥的封装与打开各限 2²⁰ 次及 2³² 字节（载荷加 AD）。应用负责防重放和上下文绑定。认证失败丢弃该帧。禁止在恢复 VM 快照后沿用原会话或密钥。

三平台教程已核对两种 nonce 模式、认证失败及两种导入。验收范围是 ChaCha20-Poly1305 固定帧和完整认证后交付。密钥导入导出、跨进程持久化、快照恢复后的复用与应用层重放防护延期。nonce 状态机有界模糊和多请求压力证据仍待补齐，本页保持 `planned`。 [B7 验收裁定](../../DevDocs/20o-b7-closeout.md#验收裁定)

<!-- b7-source -->
```xiao
import std.aead as aead

auto_key = aead.new_key("auto")
payload = [88, 105, 97, 111]
context = [1, 7]
frame = aead.seal(auto_key, payload, context)
opened = aead.open(auto_key, frame, context)
print(len(opened))
try
    aead.open(auto_key, [0, 0], context)
catch failure as Error
    print(error_code(failure))
aead.destroy(auto_key)

caller_key = aead.new_key("caller")
first_nonce = [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1]
second_frame = aead.seal_with_nonce(caller_key, first_nonce, payload, context)
second_opened = aead.open(caller_key, second_frame, context)
print(second_opened[0] == 88)
aead.destroy(caller_key)
```

标准输出为 UTF-8，使用 LF 换行。退出码为 0，标准错误为空。

<!-- b7-stdout -->
```text
4
AEAD_AUTH_FAILED
true
```
