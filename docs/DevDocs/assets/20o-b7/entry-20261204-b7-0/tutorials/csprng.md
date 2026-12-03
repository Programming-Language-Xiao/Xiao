# 取系统随机字节并检查长度

B7-0 教程草案，登记候选为 planned。预期空 stderr，退出 0。[冻结契约](../../../../20o-b7-0-freeze.md)

掩码 `0x120` 授予取熵与标准输出。随机数据只驻留于 `Secret` 句柄，`size` 返回公开长度。可在同一请求中将匹配长度的句柄交给 HMAC。取熵失败时按 `CSPRNG_ENTROPY_FAILED` 结束敏感操作，勿改用普通随机 API。销毁后同一身份的所有别名均失效。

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

预期标准输出

```text
32
CSPRNG_INVALID_LENGTH
```
