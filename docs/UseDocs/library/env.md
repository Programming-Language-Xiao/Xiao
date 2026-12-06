---
id: library.env
title: 运行环境变量
status: verified
audience: learner
module: stdlib.env
stage: 20O-B3-4
version: "0.1.0"
related:
  - README.md
  - ../../DevDocs/assets/20o-b3/entry-20261123-b3-0c/contract-draft.md
---

# 运行环境变量

`std.env` 使用 `environment` 能力读取和修改本次运行的环境快照，示例的打印需要 `stdout`。可从 `std.env` 或 `stdlib.env` 导入，模块身份为 `stdlib.env`。本页为标准库接口版本 1 的教程草稿。

## 完整示例

将示例保存为 `demo.xiao`。在运行命令的宿主环境中设置初始值。本页示例在进程内改动这份快照。

```bash
XIAO_B3_TUTORIAL_VALUE=initial xiao run demo.xiao --allow-environment
```

在 PowerShell 中，先执行 `$env:XIAO_B3_TUTORIAL_VALUE = 'initial'`，再执行 `xiao run demo.xiao --allow-environment`。

<!-- b3-executable-example -->
```xiao
from std.env import get as get_env, set as set_env, unset as unset_env

name = "XIAO_B3_TUTORIAL_VALUE"
for value in get_env(name)
    print("snapshot=[" + value + "]")

set_env(name = name, value = "")
for value in get_env(name)
    print("empty=[" + value + "]")

set_env(name, "local")
for value in get_env(name)
    print("updated=[" + value + "]")

print(unset_env(name))
print(unset_env(name))
for value in get_env(name)
    print("unexpected=[" + value + "]")
```

```text
snapshot=[initial]
empty=[]
updated=[local]
true
false
```

`get(str name) -> [str]` 返回零项或一项数组。`set(str name, str value) -> none` 在本次运行的快照中写入值。记录 `empty=[]` 来自一个空字符串。`unset(str name) -> bool` 删除存在项时返回 `true`，名称缺失时返回 `false`。删除后 `get` 返回零项，循环没有输出。[源码夹具](../../../tests/fixtures/docs/env/tutorial.xiao) · [合成输入](../../../tests/fixtures/docs/env/tutorial.input.json) · [独立黄金](../../../tests/fixtures/docs/env/tutorial.stdout)

## 快照与限额

缺少 `environment` 能力时，环境调用报 `X06-RUNTIME-026`。

同一运行的 Xiao 并发任务共享局部写删，运行结束后释放。`std.os.spawn` 继续继承宿主环境。嵌入请求省略环境时使用空快照。Windows 使用宿主的序号不区分大小写规则，Linux 和 macOS 精确比较名称。

名称和值都使用严格 Unicode 解码。名称必须非空，且排除等号和 NUL。值允许空串，排除 NUL。名称最多 256 个 UTF-8 字节，值最多 65,536 字节。每次运行至多 1,024 对，名称与值合计最多 1 MiB。快照非法或超限在应用入口分别报告 `X09-DRIVER-006` 和 `X09-DRIVER-007`。运行中的超限更新报告 `ENV_LIMIT_EXCEEDED` 并保留旧值。[资源与错误表](../../DevDocs/assets/20o-b3/entry-20261123-b3-0c/contract-draft.md)
