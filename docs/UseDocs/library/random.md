---
id: library.random
title: 确定性随机
status: verified
audience: learner
module: stdlib.random
stage: 20O-B5
version: "0.1.0"
related:
  - README.md
  - ../../DevDocs/20o-b5-0-freeze.md
---

# 确定性随机

用 `std.random` 为一次模拟指定种子。将 `next` 的返回值交给下一步即可续取。保留旧状态，就能从同一点重放。

## 完整示例

使用带有 B5 数值库（Runtime ABI 1.22）的工具链，在仓库根执行下列示例。`stdlib.random` 是同一模块的完整导入路径。

```powershell
xiao run tests/fixtures/docs/random/tutorial.xiao
```

<!-- b5-executable-example -->
```xiao
import std.random as prng

start = prng.seed(lint(0))
first = prng.next(start)
second = prng.next(first)
replay = prng.next(start)
print(prng.algorithm())
print(prng.uint64(first))
print(prng.uint64(second))
print(prng.unit_float(first) == prng.unit_float(replay))

try
    prng.seed(lint(-1))
catch failure as TypeError
    print(error_code(failure))
```

预期退出码为 0，stderr 为空，stdout 如下。

<!-- b5-expected-stdout -->
```text
splitmix64-v1
16294208416658607535
7960286522194355700
true
X06-RUNTIME-012
```

`uint64` 以 `lint` 返回完整的无符号 64 位结果。`unit_float` 用同一结果的高 53 位生成 `[0,1)` 内的 `float`，读取不推进状态。种子接受 0～18,446,744,073,709,551,615。`splitmix64-v1` 是非加密生成器，适用于可复现的模拟与测试。

[B5-0 契约](../../DevDocs/20o-b5-0-freeze.md) · [冻结 stdout](../../../tests/fixtures/docs/random/tutorial.stdout) · [B5D 验收](../../DevDocs/assets/20o-b5/entry-20261203-b5d/README.md)
