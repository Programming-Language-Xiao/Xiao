# 确定性随机教程草案

用 `std.random` 为一次模拟指定种子。将 `next` 的返回值交给下一步即可续取。保留旧状态，就能从同一点重放。 [B5-0 契约](../../../../20o-b5-0-freeze.md)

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

预期 stdout 如下。程序退出 0，stderr 为空。

```text
splitmix64-v1
16294208416658607535
7960286522194355700
true
X06-RUNTIME-012
```

`uint64` 以 `lint` 返回完整的无符号 64 位结果。`unit_float` 用同一结果的高 53 位生成 `[0,1)` 内的 `float`，读取不推进状态。种子接受 0～18,446,744,073,709,551,615。`splitmix64-v1` 是非加密生成器，适用于可复现的模拟与测试。

两种导入形式均进入 B5D 的 VM、原生 O0/O3 验收。候选语法和黄金由 B5-0 核对，产品执行待接线。正式路径为 `tests/fixtures/docs/random/tutorial.xiao` 和 `tests/fixtures/docs/random/tutorial.stdout`。 [候选源码](../candidates/tests/fixtures/docs/random/tutorial.xiao) · [stdout 黄金](../candidates/tests/fixtures/docs/random/tutorial.stdout) · [验收矩阵](../tutorials.json)
