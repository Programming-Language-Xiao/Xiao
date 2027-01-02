# 数据库服务夹具

工程期 27-DB-SERVICES。此目录提供固定版本的 Compose 配置、回环 TCP 转发和服务门禁。使用 Bun 1.4.x、运行 Linux 容器的 Docker Engine 28+，以及支持 `up --wait` 的 Docker Compose。

从仓库根目录运行以下命令。

```sh
bun run db:services verify -- bun tools/gates/db-services/smoke.mjs
# 分步运行
bun run db:services up
bun run db:services check
bun run db:services down
```

| 服务端点 | 夹具身份 |
| --- | --- |
| PostgreSQL 18.7 `127.0.0.1:15432` | 数据库及用户 `xiao_fixture`，口令 `xiao_pg_fixture_password` |
| MySQL 8.4.13 `127.0.0.1:13306` | 数据库及用户 `xiao_fixture`，口令 `xiao_mysql_fixture_password` |
| Redis 8.4.10 `127.0.0.1:16379` | DB 0，单节点 RESP2，无认证 |

`verify` 通过 `up --wait-timeout 150` 等待服务就绪，检查版本及回环端口，然后运行 `--` 后的命令并清理项目。失败时在 10 秒内尝试收集每容器末尾 80 行日志，再清理容器、卷、网络和临时证书。默认配置可用 `verify --keep` 保留成功启动的实例。强制终止验证进程后，从同一工作树运行 `bun run db:services down` 回收项目资源及遗留的证书目录。同一 Docker 主机上的固定端口须串行使用。

## TLS 与驱动测试

`verify --` 向子命令注入 `XIAO_DB_POSTGRES_DSN`、`XIAO_DB_MYSQL_DSN`、`XIAO_DB_REDIS_DSN`。以下 TLS 开关支持单开和组合，均使用 `verify -- <命令>` 并在该次验证结束时清退。PostgreSQL 和 Redis 需要 PATH 中的 OpenSSL。

| TLS 开关 | 服务与注入变量 |
| --- | --- |
| `XIAO_DB_POSTGRES_TLS=1` | 原 PostgreSQL 端口、TLS 1.3、`hostssl` 与 SCRAM。DNS SAN 为 `postgres.xiao.test`。子命令收到 `XIAO_DB_POSTGRES_CA_FILE`（PEM）和 `XIAO_DB_POSTGRES_TLS_SERVER_NAME`。 |
| `XIAO_DB_MYSQL_TLS=1` | 原 MySQL 端口、SAN `mysql.xiao.test`、专用 TLS 账号与 InnoDB 测试表。子命令收到 `XIAO_DB_MYSQL_FIXTURE_CA`（Base64 编码的 DER）。 |
| `XIAO_DB_SERVICES_REDIS_TLS=1` | 额外发布 `127.0.0.1:16380`，使用 TLS 1.3、SAN `redis.xiao.test`、合成密码和 ACL。子命令收到 `XIAO_DB_REDIS_ROOT_DER`（DER 文件路径）。 |

PostgreSQL 和 Redis 的临时证书在工作树的 `target/db-services-tls-*` 下按服务生成。PostgreSQL 在容器的 `tmpfs` 中以 `postgres` 用户的 `0600` 权限持有私钥。MySQL 在自己的夹具卷中签发证书并重载 TLS。材料仅供该次测试，随夹具清退。

在 Bash 中可按以下命令独立运行。在 PowerShell 中用 `$env:变量名 = '1'` 设置对应开关，跑完该轮后用 `Remove-Item Env:变量名` 清除开关。Cargo 使用锁定依赖，离线执行前可用同一组 crate 选项运行 `cargo test --locked --no-run` 预编译。

```sh
XIAO_DB_MYSQL_TLS=1 bun run db:services verify -- \
  cargo test --manifest-path core/rust/Cargo.toml --offline --locked \
  -p xiao-runtime-mysql --all-features --lib real_mysql_84_tls_pool -- --ignored --test-threads=1

XIAO_DB_SERVICES_REDIS_TLS=1 bun run db:services verify -- \
  cargo test --manifest-path core/rust/Cargo.toml --offline --locked \
  -p xiao-runtime-redis --all-features --lib -- --ignored real_redis --test-threads=1

XIAO_DB_POSTGRES_TLS=1 bun run db:services verify -- \
  cargo test --manifest-path core/rust/Cargo.toml --offline --locked \
  -p xiao-runtime-postgres --features pg-evidence --test real_service -- --ignored --test-threads=1

cargo test --manifest-path core/rust/Cargo.toml --offline --locked \
  -p xiao-runtime-sqlite --features db-sqlite --lib -- --test-threads=1
```

三个开关同开时，以下命令在同一个项目内串行跑完三个网络驱动的真实服务用例。

```sh
XIAO_DB_MYSQL_TLS=1 XIAO_DB_SERVICES_REDIS_TLS=1 XIAO_DB_POSTGRES_TLS=1 \
  bun run db:services verify -- cargo test --manifest-path core/rust/Cargo.toml --offline --locked --no-fail-fast \
  -p xiao-runtime-mysql -p xiao-runtime-redis -p xiao-runtime-postgres --all-features --lib --tests \
  -- --ignored --test-threads=1
```

## CI

`ubuntu-latest` 作业先跑默认宿主 smoke，再运行 bundled SQLite 库测试和预编译，最后用上面的三开命令执行网络驱动真服务用例。工作流按 DB 相关路径在 PR 和 `main` 推送时触发，也支持手动触发。每次夹具命令限时 6 分钟，失败或取消后另有 `down` 兜底步骤。[DB 服务工作流](../../../.github/workflows/db-services.yml)

[镜像标签与摘要、镜像站用法、连接变量、CI 配置、诊断和实测记录](../../../docs/DevDocs/27-db-services.md)
