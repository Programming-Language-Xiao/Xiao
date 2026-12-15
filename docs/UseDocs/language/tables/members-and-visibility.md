---
id: language.tables.members
title: 表成员与可见性
status: verified
audience: learner
module: rust.xiao-types-tables
stage: "05C"
version: "0.1.0"
related:
  - README.md
  - definitions.md
  - errors.md
  - ../../../DevDocs/05c-table-static-closure.md
---

# 表成员与可见性

字段和方法共享同一个表成员名称空间。成员名以下划线开头时默认私有，其余成员默认公开：

```xiao
[Config]
    _token = "internal"
    host = "localhost"

    def public_host(self) -> str
        return self.host
```

表内部可以使用 `self.member` 访问自身成员；单例表可以使用 `Config.member` 访问公开成员。
实例字段使用 `instance.member`。表外访问 `_token` 之类的私有成员会产生稳定的可见性错误，
而不是被静默当作动态值。

字段支持普通赋值和类型允许的复合赋值，写入同样受可见性与字段类型约束。方法不能被
赋值覆盖；调用 `instance.method(...)` 时隐式传入 `self`，其余参数按普通函数的位置、
关键字及缺省参数规则匹配。

## 类型锁定

字段初始化后类型由显式声明或初始化表达式确定。显式声明的初值必须可赋给声明类型：

```xiao
[Config]
    int port = 8080
```

字段初始化器只能使用字面量、已知常量、纯运算和纯容器；`input`、`print`、普通函数调用、
`new`、成员链和选择器不能作为表字段初始化器。


表方法可使用函数标生成 moni/freq 状态，状态按方法声明共享，不按表实例创建。表内简单函数名引用指向本表方法；表体中用 `..foo()`、`..Other.foo()` 或 `..mod.foo()` 锚定模块作用域。表外读取方法状态可写 `Table.foo()`；`..` 只在表体内合法。表外读取 `_` 私有方法状态仍报告 `X05-TYPE-003`。详见[函数标与监视变量](../functions/labels.md)。
