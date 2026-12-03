# 用独立密钥演示两种 nonce 模式

B7-0 教程草案，登记候选为 planned。预期空 stderr，退出 0。[冻结契约](../../../../20o-b7-0-freeze.md)

掩码 `0x120` 授予取熵与标准输出。两把 32 字节密钥都在运行中生成。第一把让库管理计数器，第二把由调用者提供 12 字节 nonce，按大端 96 位数递增。示例只用第二把密钥封装一次。每把密钥的封装与打开各限 2²⁰ 次及 2³² 字节（载荷加 AD）。应用负责防重放和上下文绑定。认证失败丢弃该帧。禁止在恢复 VM 快照后沿用原会话或密钥。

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

预期标准输出

```text
4
AEAD_AUTH_FAILED
true
```
