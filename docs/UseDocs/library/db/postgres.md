---
id: library.db.postgres
title: 使用 PostgreSQL 首版驱动
status: draft
audience: learner
module: stdlib.db.postgres
stage: "26"
version: "0.1.0"
related:
  - ../../../DevDocs/26-db-pgsql-impl.md
  - ../README.md
---

# 使用 PostgreSQL 首版驱动

## 适用范围与状态

本页对应工程期 26 的 draft 垂直切片。代码路径是 `std.db.postgres` 或等价的 `stdlib.db.postgres`；运行时必须显式开启 database、network、clock 和 crypto 能力。默认能力掩码关闭 database，profile 由宿主注入，Xiao 源码不保存密码或 DSN。

## 导入与准备

```xiao
import std.db.postgres as pg
```

宿主需将 profile 别名映射到已经核准的数值 peer、TLS 主机名、数据库、用户和临时凭据。当前实现不读取环境变量，不解析 DNS，不自动重试，也不允许 TLS 明文回退。

## 五分钟运行与完整示例

示例在事务中绑定 `$1::int8`，随后回滚并关闭连接。物化结果仍可读取，用 `step` 定位行。从仓库根目录可运行回环测试。测试宿主会注入 `tutorial` profile，启动本地协议夹具，并传入含 stdout 授权的 `0x32a` 掩码。

```sh
cargo test --manifest-path core/rust/Cargo.toml --offline --locked -j 2 -p xiao-driver --features pg-evidence --test 26_db_postgres tutorial_round_trip -- --exact --test-threads=1
```

```xiao
import std.db.postgres as pg

def load() -> PostgresResult
    conn = pg.connect("tutorial", 5000)
    try
        pg.ping(conn, 2000)
        tx = pg.begin(conn, 2000)
        try
            stmt = pg.tx_prepare(tx, "SELECT $1::int8", 2000)
            try
                pg.bind_int(stmt, 1, 42)
                return pg.query(stmt, 2000)
            finally
                pg.stmt_close(stmt, 2000)
        finally
            pg.rollback(tx, 2000)
    finally
        pg.close(conn, 2000)

rows = load()
try
    if pg.step(rows)
        print(pg.fetch_int(rows, 0))
finally
    pg.result_close(rows)
```

预期输出：

```text
42
```

## 参数与结果

使用 `bind_null`、`bind_bool`、`bind_int`、`bind_float`、`bind_text` 和 `bind_bytes`。SQL 必须是单条受限模板，首词为 `SELECT`、`INSERT`、`UPDATE` 或 `DELETE`，参数占位符从 `$1` 连续编号。列读取使用 `kind`、`is_null`、`fetch_*`；列、行、受影响行数分别用 `column_count`、`row_count`、`rows_affected` 查询。

## 事务与关闭

`begin` 返回事务句柄，随后用 `tx_prepare`、`commit` 或 `rollback`。失败事务只能显式回滚。提交未确认时，断线可返回 `DB_OUTCOME_UNKNOWN`；超时或中断保留根控制身份（`X09-DRIVER-001`/`X09-DRIVER-002`），并在报告中附带 `DB_OUTCOME_UNKNOWN` 诊断。应用应先按业务唯一键核对结果，再决定是否重试。语句、结果和连接都应在 `finally` 中关闭。

## 错误与限制

服务端 message/detail/hint、SQL 片段、参数、凭据和行数据不会出现在驱动错误中。常见稳定身份包括 `DB_AUTH_FAILED`、`DB_PERMISSION_DENIED`、`DB_SYNTAX`、`DB_CONSTRAINT`、`DB_TX_ABORTED`、`DB_TIMEOUT`、`DB_LIMIT_EXCEEDED` 和 `DB_CONNECTION_LOST`。超限或失步会丢弃连接，不发布部分结果。

## 未支持功能

Xiao 语言层首版不暴露连接池 intrinsic，不承诺 DNS、通知、COPY、流式结果、decimal 原生绑定、CancelRequest 或自动重试；Rust 宿主可通过显式有界池接口复用连接，池 drain 与限额见宿主契约。真实 PostgreSQL 18.7 隔离 TLS 夹具的证据仅用于验收，不代表公开根链或其他平台。SQLite、MySQL、Redis 由后续切片分别登记。
