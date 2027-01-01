---
id: language.modules.imports
title: 导入本地模块
status: verified
audience: learner
module: rust.xiao-modules
stage: "05"
version: "0.1.0"
related:
  - README.md
  - project-layout.md
  - scope-and-exports.md
  - errors.md
  - ../../../DevDocs/05-tables-and-projects.md
---

# 导入本地模块

Xiao 使用以文件为基础的绝对导入。普通 `.xiao` 文件由项目根目录下的路径映射为模块，
导入时不需要额外的初始化文件。

## 导入整个模块

```xiao
import app.http
import app.http as http
```

没有 `as` 时，绑定的是路径的第一个名称（上例中的 `app`）；有 `as` 时，绑定完整目标
（上例中的 `http`）。一个语句可以列出多个模块：

```xiao
import app.http, app.models as models
```

模块路径段只能使用大小写精确匹配的 ASCII 标识符。路径中的反引号名称、相对前缀、动态
字符串和括号续行不属于当前语法。

## 选择模块符号

```xiao
from app.models import User
from app.models import User as ModelUser, `显示名` as `用户显示名`
```

选择项可以有多个，也可以使用普通或反引号名称作为符号和别名。通配导入（`*`）不支持。
从文件模块选择出的值遵守 Xiao 的类型锁定规则；从目录命名空间选择出的子模块仍是限定符，
不是普通运行时值。

## 位置与加载边界

导入语句可以出现在顶层、函数、分支和循环体。编译期会静态发现所有导入边并检查目标；
Runtime 只有执行到对应语句时才初始化目标模块，同一模块在一次运行中至多初始化一次。
05 阶段的模块发现与依赖图分析不执行模块初始化；11B-I4a2 的 `run` 已在 VM 内执行
实际加载。执行到 `import` 时初始化文件模块并绑定模块名，`from … import …` 取得导出值；
未执行到的分支不初始化。重复导入在**同一次运行**中复用已初始化模块；失败不缓存。
`from` 导入的值可以按类型规则重新赋值，内层同名绑定不修改外层导入。

环境包是另一种引用：包根由当前环境的只读视图登记，`lib.api.value` 不需要先写
`import lib`；首次访问模块内容才在 VM 内加载。同包模块内部可以使用普通 `import`。
只读的包枚举与接口查询不会执行初始化代码。每次 `run` 目前创建独立 VM，跨运行请求的
模块状态复用属于后续 REPL 会话工作，不保证跨请求只初始化一次。

模块中的单例表可以作为导出值读取；实例表声明不会阻断所在模块的导入，
但实例表类型本身暂不能跨模块构造或作为运行时值引用，访问时返回明确的错误。

## 一次导入已验证官方库

```xiao
import day1
print(text.length("雪😀"))
print(hash.hex_digest("sha256", []))
```

`import day1` 等价于逐条写出冻结清单中的 `import std.<模块> as <模块>`。
本批清单包含 32 个模块：aead、archive、args、base64、cli、cmath、compression、concurrent、
csprng、csv、decimal、env、fmt、fractions、fs、hash、hex、hmac、http、json、log、
math、path、random、regex、set、statistics、text、time、tls、toml、url。

直接使用 `json`、`http` 等名字；`day1.xxx`、`import day1 as api` 和
`from day1 import http` 会报 `X05-DAY1-001`。与显式导入或用户声明同名报
`X05-DAY1-002`。如只需要部分库，也可继续逐条显式导入。
未 verified 库不会加入，清单不会随构建机器上的 registry 动态变化。
导入不授予网络、文件、时钟或密码能力；实际调用仍要求原有能力。

[冻结规则和目标范围](../../../DevDocs/05a-import-syntax.md#批次-220import-day1-聚合导入)
描述了三个原生平台、VM/归档、诊断和缓存身份。
