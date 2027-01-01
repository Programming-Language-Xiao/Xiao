---
id: library.db.sqlite
title: 用 SQLite 操作私有内存库和本地文件
status: draft
audience: learner
module: stdlib.db.sqlite
stage: 26.P1
version: "0.1.0"
---

# 用 SQLite 操作私有内存库和本地文件

## 状态和导入

这是 Xiao 0.1.0 的可选组件教程草稿，尚未发布。使用启用了 `db-sqlite` 的核心，导入 `std.db.sqlite` 或等价的 `stdlib.db.sqlite`。不安装外部包，不使用 SQLite 命令行。只有子模块，没有 `db.xiao` 门面。参见[构建和验证记录](../../../DevDocs/26-db-sqlite-impl.md)。

## 授权

运行源码或便携载体、构建原生程序时显式传 `--allow-database`，如 `xiao run example.xiao --allow-database`。`--` 后的同名参数只传给应用。归档构建不授予权限，运行时使用 `xiao run -xar app.xar --allow-database`。
项目测试使用 `xiao test --allow-database`。

嵌入宿主的默认掩码仍是 `0x07f`。内存库需要 `database`（`0x200`）。文件库及其连接、事务、语句操作先检查 `database`，再检查 `filesystem`（合计 `0x201`），包括只读、绑定和关闭。已物化的结果只检查 `database`。缺位为 `X06-RUNTIME-026`。打印还要 `stdout`，读取程序参数还要 `process`。

纯内存程序使用 `open_memory(ms)`。便携载体和受控原生把可达的 `connect(path, mode, ms)` 调用视为可能打开文件，并预检两位。源码 VM 按实际路径检查，仍支持 `connect(":memory:", "memory", ms)`。

## 五分钟示例

以下是[内存夹具](../../../../tests/fixtures/docs/db/sqlite/memory.xiao.txt)。它在关闭连接后读取已独立保存的行，最小运行掩码 `0x220`。

```xiao
import std.db.sqlite as sq

conn = sq.open_memory(3000)
stmt = sq.prepare(conn, "SELECT ? AS label, ?, ?, ?, ?, ?", 5000)
sq.bind_text(stmt, 1, "Xiao")
sq.bind_int(stmt, 2, 42)
sq.bind_null(stmt, 3)
sq.bind_bool(stmt, 4, true)
sq.bind_float(stmt, 5, 1.5)
sq.bind_bytes(stmt, 6, [0, 255])
rows = sq.query(stmt, 5000)
sq.stmt_close(stmt, 500)
sq.close(conn, 500)
try
    print(sq.column_count(rows))
    print(sq.column_name(rows, 0))
    if sq.step(rows)
        print(sq.fetch_text(rows, 0))
        print(sq.fetch_int(rows, 1))
        print(sq.kind(rows, 2))
        print(sq.is_null(rows, 2))
        print(sq.fetch_bool(rows, 3))
        print(sq.fetch_float(rows, 4))
        print(sq.fetch_bytes(rows, 5)[1])
    print(sq.step(rows))
finally
    sq.result_close(rows)
```

预期标准输出如下，退出 0：

```text
6
label
Xiao
42
null
true
true
1.5
255
false
```

## 连接和所有权

`connect(path, mode, ms) -> SqliteConn` 每次为 `:memory:` 创建独立库，推荐 `memory` 模式，也接受 `create` 和 `rwc`。文件模式 `ro` 只读、`rw` 读写但不创建、`create` 或 `rwc` 读写并在缺失时创建。`ping(conn, ms) -> bool` 在空闲连接上检查可用性。`close(conn, ms)` 回滚未提交事务，撤销相关语句，不影响已交付结果。

四种句柄只能在本次请求的创建线程使用。赋值产生别名，不复制连接、参数或游标。显式关闭幂等，所有别名立即可见。最后引用释放和请求结束会清理资源；重要事务要显式提交。关闭后普通访问报 `X06-RUNTIME-025`。

## 参数与执行

`prepare(conn, sql, ms)` 或 `tx_prepare(tx, sql, ms)` 返回 `SqliteStmt`。只用匿名 `?`，**位置从 1 开始**。用 `bind_null(stmt, pos)` 显式绑定 NULL，或用 `bind_int`、`bind_bool`、`bind_float`、`bind_text`、`bind_bytes` 传第三个参数。整数为有符号 64 位，布尔写作 0/1，浮点必须有限，文本为无 NUL 的 UTF-8，字节使用 `[int]`，每项 0 到 255。不要用拼接代替绑定。

每轮每个位置只绑一次。进入执行时整组取走，缺绑也清空，下一轮需重新绑定。`query(stmt, ms)` 用于 SELECT；`exec(stmt, ms)` 用于建表或写入。两者均返回 `SqliteResult`，只有后者可用 `rows_affected(result)` 取直接变更行数，建表返回 0。`stmt_close(stmt, ms)` 释放语句。

## 结果与 NULL

`column_count(result)`、`column_name(result, col)` 可在首行前读取，保留同名列。**列号从 0 开始**。`step(result)` 移至下一行，到末尾后一直返回 `false`。只有当前行有效时才能读取 `kind(result, col)`（`null/int/float/text/bytes`）、`is_null(result, col)` 或 `fetch_int/float/text/bytes/bool(result, col)`。NULL、异类或非 0/1 的布尔读取报 `DB_TYPE`，不会自动转型。`result_close(result)` 释放结果。

## 事务、保存点与文件例子

先关闭连接上的语句，再 `begin(conn, ms) -> SqliteTx`。不支持嵌套显式事务。事务内只用 `tx_prepare`，关闭事务语句后 `commit(tx, ms)`；`rollback(tx, ms)` 或 `tx_close(tx, ms)` 放弃变更。执行失败后应回滚；已消费的事务不能再次提交或回滚。无显式事务时一次写入独立提交。
显式提交遇 `DB_BUSY` 时，事务仍活动可在锁释放后重试提交。SQLite 已自动回滚的事务及其语句会失效。
savepoint、rollback_to_savepoint 和 release_savepoint 使用受限 ASCII 标识符，在同一显式事务内分别创建、回滚到和释放用户保存点。当前保存点按栈顶顺序管理，最多 8 个。提交前必须释放全部保存点，回滚或关闭事务会清空保存点。保存点操作失败时仍需按主事务状态决定 rollback 或 tx_close。

[完整文件示例](../../../../tests/fixtures/docs/db/sqlite/client.xiao.txt) 需要全新的本地文件路径作为首个应用参数，例如 `xiao run client.xiao --allow-database -- notes.db`。它建表、提交一行、回滚删除、关闭后只读重开。最小掩码 `0x225`，输出 `1` 加换行，退出 0。示例不删除用户文件。

## 错误恢复

捕获 `Error` 后用 `error_code(e)` 匹配，不匹配消息文本。`DB_INVALID_INPUT`、`DB_BIND`、`DB_INDEX`、`DB_TYPE`、`DB_ENCODING` 需修正输入；`DB_STATE` 检查游标或事务顺序；`DB_UNSUPPORTED`、`DB_SQL`、`DB_SCHEMA` 检查语句和结构；`DB_CONSTRAINT` 检查数据。`DB_OPEN`、`DB_DENIED`、`DB_READ_ONLY`、`DB_IO`、`DB_FULL`、`DB_CORRUPT` 检查路径和存储，切勿自动重建。`DB_BUSY` 表示锁竞争，`DB_LIMIT` 表示超额，`DB_TIMEOUT`、`DB_INTERRUPTED` 表示本地超时或中断。写入或提交中断时应先核实实际数据，不要盲目重试。根取消和根期限沿用宿主错误通道。

## 命名池

Rust 宿主使用 SqliteContext::pool_open、pool_attach、acquire、acquire_proxy 和 pool_close 接入同一个 DbRequest。池名为请求内唯一的 1–64 字节名称，文件池在首次借用时固定文件身份，内存池固定一个物理槽。借用连接必须在同一请求内显式归还，归还会回滚未提交事务、清理语句并复核文件身份。池与直连共用连接、目标、结果和私有字节额度。关闭进入 drain，截止到期的持有连接进入隔离账本，迟到销毁完成前继续占用额度。

## 安全与预算

仅在可信、独占管理的本地目录使用普通文件。路径不超过 4096 UTF-8 字节，不创建父目录，拒绝 URI、父目录跳转、设备名、已识别的链接与 WAL。不是文件沙箱。只接受单条普通 `CREATE TABLE`、`INSERT`、`UPDATE`、`DELETE` 或 `SELECT`，禁用用户 PRAGMA、ATTACH、扩展、虚表、触发器、视图、注释、事务 SQL 和 RETURNING；仅开放少量标量与聚合函数。不要把秘密放进源码、日志或示例。

每请求最多 8 个物理连接、8 个结果，每连接 8 条语句，进程上限 32 个连接。模板 64 KiB，最多 256 个参数，绑定总量 1 MiB，单值 256 KiB。结果最多 1024 行、64 列、4 MiB 逻辑预算，超限不返回部分行。SQLite C 堆、页缓存、语句状态和 journal sidecar 的观测值会保留在请求私有字节账本中，资源释放后才归还额度。`ms` 必须为正；连接上限 10000，带期限的关闭上限 2000，其他操作上限 30000。锁等待最多 250 ms。同步 I/O 可能超过期限，不能视为硬实时保证。

## 兼容与排错

本切片的 Runtime ABI 为 1.26，生成器 35，标准库接口 1。缺少模块时先检查核心是否启用 `db-sqlite`；原生链接失败检查组合静态库是否与核心同目录、同版本。升级后重新生成旧产物。结果仍是一次物化快照，没有流式游标或隔离工作线程。参见[标准库索引](../README.md)、[实现与限制](../../../DevDocs/26-db-sqlite-impl.md)和[公共池契约](../../../DevDocs/27-db-host-contract.md)。
