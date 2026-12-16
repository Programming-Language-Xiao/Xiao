---
id: language.functions.labels
title: 函数标与监视变量
status: draft
audience: learner
module: rust.xiao-types-functions
stage: "25-2"
version: "0.1.0"
related:
  - README.md
  - errors.md
  - ../lexical/comments-and-indentation.md
  - ../tables/members-and-visibility.md
  - ../concurrency/README.md
  - ../../../DevDocs/25-label-fhook-plan.md
  - ../../../DevDocs/assets/25-label-fhook/entry-20261216/README.md
---

# 函数标与监视变量

[返回函数主题](README.md) · [函数错误](errors.md) · [下一步：并发执行](../concurrency/README.md)

本页介绍“标”（label）和 `fhook.moni` / `fhook.freq`。状态为 `draft`：当前实测覆盖 Windows、WSL/Linux 与 macOS arm64（另有 macOS x86_64 前端/VM/归档/基线部分验证）；页面中的例子已由真实前端与 VM 执行，原始记录见[最终示例运行日志](../../../DevDocs/assets/25-label-fhook/entry-20261216/documentation-examples-final.log)，macOS 专项证据见[macOS arm64 运行](../../../DevDocs/assets/25-label-fhook/entry-20261216/macos-arm64-49631192193/README.md)。

## 标的写法与邻接

标是独立注释行。当前 `fhook` 标接受两种形态：空括号形绑定下方函数；命名形在当前作用域按简单函数名绑定，可以写在函数声明前或后。

```xiao
# @fhook.moni()
def work(int n) -> int
    if n > 0
        return work(n - 1)
    return 17

# @fhook.freq(work())
```

`# @fhook.moni()` 是邻接形，`# @fhook.freq(work())` 是命名形。命名形只查当前模块顶层函数或当前表的方法，不接受点路径、`..`、跨表或跨模块目标；反引号函数名可用。命名形自包含，不占用下一个声明，也不截断邻接标链。

fhook 的目标必须是同作用域函数声明（顶层 `def` 或表方法）；不能穿过表头寻找函数。命名标放在函数体内、目标不存在或不唯一时报 001。同函数可以同时有 moni 和 freq；同一族重复（邻接和命名混用也算）报 002。

邻接链由连续、同缩进、已识别的标组成。`@ignore-type`、`@expect-type-error` 与空括号 fhook 标可以混排，共同绑定链后的目标；24 类型标仍可绑定它原本允许的非函数语句，fhook 只能绑定函数。标之间以及最后一个标与目标之间不能有空行、普通注释、文档注释、未知 `# @...`、表头或其他非标行。未知标当普通注释并打断邻接。fhook 标行要求精确 `# @` 拼写（井号后一个空格），名称大小写敏感；允许行尾空格/Tab，不接受尾随说明，缩进 Tab 按四个逻辑空格比较。24 类型标的既有空格/Tab 识别规则不变。已注册 fhook 名称的参数形状错误报 005，不会降级成普通注释。

`# @nochak` 仍是文件级规则：只在首个非空行有效，不参与函数标链；位置不合规时按原规则作为普通注释。完整词法规则见[注释与缩进](../lexical/comments-and-indentation.md)。

## 监视和计数引用

`\#moni(...)` 读取 bool，`\#freq(...)` 读取 int；它们是只读变量引用，能放在普通表达式和输出表达式中。反斜杠只用于转义注释起点 `#`，不是变量名的一部分。仅 `\#moni(` 和 `\#freq(` 是专用形式；其他 `\#` 仍非法。引用路径末尾必须恰好是空 `()`，路径内部不允许空白。

| 位置 | moni 示例 | freq 示例 | 解析目标 |
| --- | --- | --- | --- |
| 模块顶层 | `\#moni(work())` | `\#freq(work())` | 当前模块顶层函数 |
| 模块顶层 | `\#moni(Counter.visit())` | `\#freq(Counter.visit())` | 当前模块表方法 |
| 模块顶层 | `\#moni(mod.work())` | `\#freq(mod.work())` | 现有导入路径公开函数/可解析表方法 |
| 表体内 | `\#moni(visit())` | `\#freq(visit())` | 当前表方法 |
| 表体内 | `\#moni(..work())` | `\#freq(..work())` | 当前模块顶层函数 |
| 表体内 | `\#moni(..Other.visit())` | `\#freq(..Other.visit())` | 当前模块其他表方法 |
| 表体内 | `\#moni(..mod.work())` | `\#freq(..mod.work())` | 现有导入路径目标 |

最后一段函数名可以使用反引号，例如 ``\#freq(Counter.`访问`())``。`..` 只在表体内合法，锚定模块作用域；表外使用报 005。表名和模块名仍遵循现有标识符规则。引用必须解析到唯一且带对应族标的函数声明；不存在、未标或歧义报 003。当前导入接口未暴露跨模块表方法声明身份时，该路径报 003；本功能不扩展模块导出语义。表外读取以下划线开头的私有表方法，沿用 `X05-TYPE-003`。

## 状态、调用与并发

每个函数声明在每个程序/VM 实例的模块加载期有一份状态，不随表实例复制；运行期不写入磁盘，独立执行从初值开始。moni 初值为 `false`，每次进入函数体后为 `true`；freq 初值为 `0`，每次进入函数体加一。入口更新发生在原有参数绑定/检查完成后、第一条函数体语句前。调用在进入函数体之前被原有逻辑拒绝时状态不更新；函数体内提前返回或运行时错误不会撤销已发生的更新。

状态槽在模块用户代码执行前初始化；跨模块读取遵循现有模块初始化顺序，初始化中已经发生的函数调用也计入状态。字节码与归档保存监视声明、读取和入口更新语义，重放不依赖源码重新解释标，也不恢复上次运行的计数。

用户不能赋值或重置这些值。读取和更新使用 relaxed 原子操作，避免监视槽本身的数据竞争；它不提供其他内存操作的先后保证，也不承诺其他线程立即观察到某次更新，不能用作锁或发布数据的同步手段。freq 溢出沿用现有整数溢出错误 `X06-RUNTIME-009`，不会回绕。

普通赋值、复合赋值、分组/成员/选择器的可写根以及声明或参数等名称绑定槽都不能写入监视引用。当前语言没有 ref/out、可写借用或解构赋值语法；普通值参数传递与索引表达式中的读取仍是读取。

VM、Windows 原生、WSL/Linux 原生与 macOS arm64 原生执行已有实际测试；O0–O3 原生样本及优化/内联证据见[实施回执](../../../DevDocs/assets/25-label-fhook/entry-20261216/README.md)与[macOS 专项证据](../../../DevDocs/assets/25-label-fhook/entry-20261216/macos-arm64-49631192193/README.md)。示例页记录的是 VM 实际输出，不把它表述为每个平台原生执行结果。

## 诊断

下列 `message_id` 与语言包登记一致。位置指向触发错误的标或引用；005 定位最小非法引用/标参数，004 定位写入目标。

| 编号 | message_id | 阶段与含义 |
| --- | --- | --- |
| `X25-LABEL-FHOOK-001` | `x25.label.fhook.invalid_target` | 标绑定/类型检查：标链或命名标没有当前作用域内唯一合法函数目标。 |
| `X25-LABEL-FHOOK-002` | `x25.label.fhook.duplicate` | 标绑定/类型检查：同一函数同一族重复，定位第二个及后续重复标。 |
| `X25-LABEL-FHOOK-003` | `x25.label.fhook.unresolved_reference` | 名称解析/类型检查：引用找不到唯一且带对应族标的函数。 |
| `X25-LABEL-FHOOK-004` | `x25.label.fhook.read_only` | 语法/类型检查写上下文：只读监视值被用作写目标。 |
| `X25-LABEL-FHOOK-005` | `x25.label.fhook.invalid_reference` | 词法/语法/形式检查：已注册标参数畸形，或监视引用语法/作用域形式非法。 |

表外私有方法访问复用 `X05-TYPE-003`。这些 X25 语言/标诊断不被 `@ignore-type`、`@expect-type-error` 过滤，也不会满足 expect；`@nochak` 同样不会抑制它们。24 指令的其他语义不变，标链扩展只允许跨连续已识别标绑定目标。函数错误与 24 指令见[函数错误](errors.md)。

## 示例与限制

### 顶层递归函数：邻接 moni 与命名 freq

```xiao
# @fhook.moni()
def work(int n) -> int
    if n > 0
        return work(n - 1)
    return 17

# @fhook.freq(work())
print(\#moni(work()))
print(\#freq(work()))
print(work(2))
print(work(1))
print(\#moni(work()))
print(\#freq(work()))
```

VM 输出为 `false, 0, 17, 17, true, 5`（每项一行），退出码 0。递归调用也逐次计数。

### 两个实例共享表方法声明计数

```xiao
[[Counter]]
    # @fhook.moni()
    # @fhook.freq()
    def `访问`(self) -> int
        return \#freq(`访问`())

first = new Counter()
second = new Counter()
print(\#moni(Counter.`访问`()))
print(\#freq(Counter.`访问`()))
print(first.`访问`())
print(second.`访问`())
print(\#moni(Counter.`访问`()))
print(\#freq(Counter.`访问`()))
```

VM 输出为 `false, 0, 1, 2, true, 2`（每项一行），退出码 0。两个实例调用同一方法声明的计数槽。该特定双实例示例以 VM 实测为证；原生实测覆盖表方法，但不据此宣称原生后端已支持同一表实例调用形式。

当前语言没有嵌套表。没有编程式重置/写入接口。跨模块表方法只在现有接口提供唯一声明身份时可解析；否则按 003 拒绝。后端的动态默认参数、关键字参数、`*args` / `**kwargs` 和普通函数值槽等既有受限形态仍按原规则拒绝，加标不改变接受/拒绝结果；不据此宣称这些调用形态均受 VM/原生支持。
