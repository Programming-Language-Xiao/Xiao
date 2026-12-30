# Xiao MySQL Runtime

工程期 26，draft。可选 `rlib` / `staticlib`，依赖数据库公共层、声明表、核心 B7 TLS 及 C ABI。`MysqlContext::execute` 为 VM/原生共享入口。只在可信嵌入宿主用 `Profile::new` 绑定已批准地址、DNS 名、账号、取密回调和单次拨号器；用 `with_profile` 包裹同线程的一次请求，不能跨任务转交。回调必须受宿主约束，不得阻塞超期或重试。

`mysql-evidence` 只供回环测试，`legacy-auth` 只供显式旧认证兼容试验，均不默认开启。构建及证据见 [实施记录](../../../../docs/DevDocs/26-db-mysql-impl.md) 与 [源码职责](src/README.md)。
