---
id: library.db.mysql
title: MySQL 预处理语句与事务
status: draft
audience: learner
module: stdlib.db.mysql
stage: "26"
version: "0.1.0"
---

# MySQL 预处理语句与事务

这是 Xiao 0.1.0 的内部草稿。MySQL 8.4.13.1 TLS、协议和池复位有 Windows 实库证据，模块状态仍为 draft。`std.db.mysql` 与 `stdlib.db.mysql` 指向同一模块。需要启用 `mysql` 的工具链，以及宿主为本次运行绑定的单次连接配置。`example` 是公开别名，不能传 DSN、账号或口令。CLI 的 `--allow-database --allow-crypto` 只加权限，不创建配置；默认缺权限报 `X06-RUNTIME-026`，有权限但没有配置报 `DB_CONFIG`。

## 在测试宿主运行

从仓库根执行下面的命令。它会启动本机 TLS 回环替身并注入临时配置，无需 Docker。只在测试构建中使用 `mysql-evidence`。

```powershell
cargo test --manifest-path core/rust/Cargo.toml --locked --offline -j 1 -p xiao-driver --features mysql-evidence --test 26_db_mysql vm_end_to_end -- --exact
```

完整 [Xiao 程序](../../../tests/fixtures/docs/db/mysql/client.xiao.txt) 先读一行，再用显式事务写入，最后演示另一笔事务的回滚。以下为读操作片段：

```xiao
import std.db.mysql as mysql

conn = mysql.connect("example", 3000)
try
    stmt = mysql.prepare(conn, "SELECT ?", 2000)
    mysql.bind_int(stmt, 0, 1)
    rows = mysql.query(stmt, 2000)
    mysql.statement_close(stmt)
    print(mysql.get_int(rows, 0, 0))
    mysql.result_close(rows)
finally
    mysql.close(conn)
```

完整样例的[预期输出](../../../tests/fixtures/docs/db/mysql/client.stdout.txt)依次是列名 `v`、值 `1`、影响行数 `1`、插入 ID `42`，均为替身固定数据。真实服务器对无类型上下文的 `?` 可以返回不同列类型，读取前检查 `column_kind`。

## Windows MySQL 8.4.13 TLS 夹具

从仓库根目录使用 Bun 1.4.5、Rust 1.96.0 和 Docker Desktop 启动 MySQL 服务端测试。夹具导出本次测试的 CA，签发一天有效期的服务证书。Rust 测试使用合成账号。HAProxy 镜像源可按环境设置。

    $env:XIAO_DB_MYSQL_TLS = '1'
    $env:XIAO_DB_HAPROXY_REGISTRY = 'docker.m.daocloud.io'
    bun run db:services verify -- cargo test --manifest-path core/rust/Cargo.toml --offline --locked -j 4 -p xiao-runtime-mysql --all-features --lib real_mysql_84_tls_pool -- --ignored --test-threads=1
    Remove-Item Env:XIAO_DB_MYSQL_TLS, Env:XIAO_DB_HAPROXY_REGISTRY

验收目标镜像为固定 MySQL 8.4.13.1，服务返回版本 8.4.13。实测覆盖 TLS 1.3 下 `caching_sha2_password` 的完整和快速认证、证书错名、错口令、明文拒绝、utf8mb4 与二进制绑定、提交和回滚、SQLSTATE、InnoDB 锁等待超时及取消、结果限额，以及 1,000 次池借还和 1,000 次排队取消。复位后服务端会话 ID 保持一致，临时表、用户变量和命名锁已清除，初始化参数已恢复。Linux 工作流配置了同一 TLS 真库测试，本批执行回执来自 Windows。[测试输出与平台范围](../../DevDocs/26-db-mysql-impl.md#27-db-mysql-ready-验证记录)

## 约束

- `ms` 是正整数毫秒。连接最大 5000，`ping` 最大 2000，准备、执行和事务操作最大 30000。一个请求同时仅一连接、一语句、一事务、两份结果。事务内只用 `tx_prepare`；提交或回滚前先关语句。连接关闭尝试回滚尚未完成的事务，失步或取消则断开，不能假设服务端已经回滚。
- 表名与列名来自受信结构。外部值只用 `?` 和 `bind_null/int/float/bool/text/bytes` 系列，参数、行与列都从 0 开始。重复或缺失绑定报 `DB_BIND`；`clear` 清除全部绑定，重新执行需重新绑定。仅支持单条受限 SELECT、INSERT、UPDATE、DELETE。
- `query` 全量成功才发布。通过 `row_count`、`column_count`、`column_name`、`is_null` 和对应 `get_*` 读取；布尔只接受整数 0/1。`exec` 结果只提供 `rows_affected`、`insert_id`、`warning_count`。整数超出有符号 64 位报 `DB_RANGE`。结果可在断连后读取，使用完调用 `result_close`。
- 超过 64 列、1024 行、单值 256 KiB 或结果 4 MiB 时拒绝，不返回截断结果。不要打印参数、凭据或业务行。写入或提交失去确认时 `DB_OUTCOME_UNKNOWN` 不能直接重试。完整边界见[实施记录](../../DevDocs/26-db-mysql-impl.md)。
