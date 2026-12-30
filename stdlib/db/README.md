# 数据库标准库

工程期 26，状态为草稿。

四个内置驱动需要各自的 Cargo feature，并通过 `std.db.<driver>` 或 `stdlib.db.<driver>` 导入。`std.db` 提供目录命名空间。数据库访问需要显式授权。

| 模块 | Feature | 教程 |
| --- | --- | --- |
| `std.db.sqlite` | `db-sqlite` | [SQLite](../../docs/UseDocs/library/db/sqlite.md) |
| `std.db.postgres` | `db-postgres` | [PostgreSQL](../../docs/UseDocs/library/db/postgres.md) |
| `std.db.mysql` | `db-mysql` | [MySQL](../../docs/UseDocs/library/db-mysql.md) |
| `std.db.redis` | `db-redis` | [Redis](../../docs/UseDocs/library/db/redis.md) |
