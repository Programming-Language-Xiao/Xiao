# 27-DB-SERVICES 固定版本数据库服务夹具

D-NEXT-2 批准的隔离服务用于后续真实数据库互操作和回归。Compose 提供 PostgreSQL 18、MySQL 8.4 和 Redis 单节点 RESP2。SQLite 用同批构建的 bundled 库，测试使用内存库或测试临时目录下的文件。[26-DB 合流回执](26-db-integration.md) · [夹具入口](../../tools/gates/db-services/README.md)

## 镜像与连接

以下是 Docker Official Images 的标签和多架构 manifest 摘要。Compose 和 CI 均使用 `tag@sha256:…`。[Compose 配置](../../tools/gates/db-services/docker-compose.yml)

| 镜像和标签 | manifest 摘要 | 服务返回版本 |
| --- | --- | --- |
| `postgres:18.7-bookworm` | `sha256:d010eedf02d9fddccef1645e12d6ea4154b2b412606e130bc2149740613fcbc0` | `18.7` |
| `mysql:8.4.13.1` | `sha256:40cbe63f35f4ebcf8261d4bf3eceabce8a7d0043fef38b36315206a0c91a60ea` | `8.4.13`，镜像包为 `8.4.13.1` |
| `redis:8.4.10-alpine3.22` | `sha256:0c0e8ac24792a847348f32f0f319315f450ce05b497cc5ca73aaaa60021e3b45` | `8.4.10` |
| `haproxy:3.2.31-alpine` | `sha256:8599e41b8a250dbec0e12c70f3a824cd3e447354aacc0083c27cfbec8cd0bcf5` | `3.2.31`，供 Compose 回环转发 |

| 服务 | 宿主地址 | 容器网络地址 | 合成凭据 |
| --- | --- | --- | --- |
| PostgreSQL | `127.0.0.1:15432` | `postgres:5432` | 数据库和用户均为 `xiao_fixture`，口令 `xiao_pg_fixture_password`，SCRAM-SHA-256 |
| MySQL | `127.0.0.1:13306` | `mysql:3306` | 数据库和用户均为 `xiao_fixture`，口令 `xiao_mysql_fixture_password`，默认 `caching_sha2_password`。初始化专用 `root@localhost` 口令为 `xiao_mysql_fixture_root_password` |
| Redis | `127.0.0.1:16379` | `redis:6379` | DB 0，无认证。探针用 `redis-cli -2`，Compose 关闭 RDB 和 AOF |

Docker 在 `internal: true` 网络上跳过端口发布。数据库服务只加入此网络，且没有默认路由。HAProxy 同时加入内部网络和关闭 IP masquerade 的入口桥接网络，TCP 映射仅绑定宿主 IPv4 回环。代理通过 Docker DNS 解析固定的后端服务名，配置以只读方式挂载。[转发配置](../../tools/gates/db-services/haproxy.cfg)

## 本地启停和门禁

从仓库根运行，使用 Bun 1.4.x、Docker Engine 28+ 的 Linux 容器和支持 `up --wait` 的 Compose 插件。使用本机 Docker context。缺少的固定镜像会自动拉取，也可提前执行 `docker compose -f tools/gates/db-services/docker-compose.yml pull`。

```sh
bun run db:services verify -- bun tools/gates/db-services/smoke.mjs
bun run db:services up
bun run db:services check
bun run db:services down
```

- `up` 等待四个健康检查，官方客户端经转发层查询三项服务版本，并探测宿主的三个回环端口。重复执行可复用已就绪的实例。
- `check` 检查运行中的夹具并复跑探针。`verify` 启动并检查，可接受 `verify -- <命令> [参数...]` 以运行测试。测试以当前工作目录执行。
- `verify` 完成后清理容器、卷、网络及临时证书。启动、探针或测试失败时最多收集每个容器末尾 80 行日志，诊断限时 10 秒，随后清理并返回非零。默认配置可用 `verify --keep` 保留通过验证的项目。
- `down` 按工作树真实路径派生的 Compose 项目名回收资源，也清退强制终止后遗留的证书目录。已下载镜像留在缓存。同一 Docker 主机上串行使用这组固定端口。

本机的三个数据库镜像均从 Docker Hub 拉取成功。HAProxy 的官方引用在 registry 的 `HEAD /v2/library/haproxy/manifests/sha256:…` 超时，Docker 返回 `connectex: A connection attempt failed because the connected party did not properly respond after a period of time`。两个镜像站返回了同一 manifest 摘要。只切换 HAProxy 的 registry 前缀，标签和摘要相同。

```powershell
$env:XIAO_DB_HAPROXY_REGISTRY = 'docker.m.daocloud.io'
bun run db:services verify
```

## GitHub Actions

作业 `db-services-smoke` 在 `ubuntu-latest` 上通过同一份 Compose 配置运行。触发范围包括 DB 夹具、驱动运行时、标准库、测试与测试数据、本页、`package.json`、Rust 工作区清单和锁文件、Cargo 配置及工作流文件。相关 PR 和推送到 `main` 的变更会触发。工作流进入默认分支后可用 `workflow_dispatch` 手动运行。Actions 固定到提交，权限为 `contents: read`。[DB 服务工作流](../../.github/workflows/db-services.yml)

作业先运行默认 smoke，从宿主回环验证两条 `SELECT 1` 和 Redis RESP2 `PING`。随后使用 Rust 1.96.0 跑 bundled SQLite 库测试，并预编译三个网络驱动的测试目标。最后一次 `verify` 同开三套 TLS 夹具，由 Cargo 串行运行真实服务用例。网络驱动测试在夹具启动前准备依赖和构建产物，进入夹具后使用 `--offline --locked`。[本地复现命令](../../tools/gates/db-services/README.md)

Compose 使用 `up --wait-timeout 150` 等待服务就绪。两次验证各限时 6 分钟，超时发送 `SIGTERM`，再留至多 45 秒处理日志和清理。验证步骤各限时 8 分钟，SQLite 测试和预编译步骤限时 10 分钟，整个作业限时 28 分钟。验证步骤失败或取消时另用限时 1 分钟的步骤重试 `down`。

### 容器作业的 service containers 示例

只需访问作业网络的用例可把以下 `services` 加到 GitHub Actions 的 Linux 容器作业。健康检查由 Actions 等待，测试容器使用上表的容器网络地址。服务数据放在 `tmpfs`，作业结束由 runner 清理服务容器及其网络。GitHub Actions 的默认作业网桥允许出网，应在已限制公网出站的隔离 runner 上使用此配置。镜像拉取和依赖准备在测试阶段之前完成。

```yaml
services:
  postgres:
    image: docker.io/library/postgres:18.7-bookworm@sha256:d010eedf02d9fddccef1645e12d6ea4154b2b412606e130bc2149740613fcbc0
    env:
      POSTGRES_DB: xiao_fixture
      POSTGRES_USER: xiao_fixture
      POSTGRES_PASSWORD: xiao_pg_fixture_password
      POSTGRES_INITDB_ARGS: --auth-local=scram-sha-256 --auth-host=scram-sha-256
    options: >-
      --tmpfs /var/lib/postgresql
      --health-cmd "PGPASSWORD=$POSTGRES_PASSWORD psql -X -h 127.0.0.1 -U $POSTGRES_USER -d $POSTGRES_DB -v ON_ERROR_STOP=1 -Atc 'SELECT 1'"
      --health-interval 2s --health-timeout 5s --health-start-period 45s --health-retries 30
  mysql:
    image: docker.io/library/mysql:8.4.13.1@sha256:40cbe63f35f4ebcf8261d4bf3eceabce8a7d0043fef38b36315206a0c91a60ea
    env:
      MYSQL_DATABASE: xiao_fixture
      MYSQL_USER: xiao_fixture
      MYSQL_PASSWORD: xiao_mysql_fixture_password
      MYSQL_ROOT_PASSWORD: xiao_mysql_fixture_root_password
      MYSQL_ROOT_HOST: localhost
    options: >-
      --tmpfs /var/lib/mysql
      --health-cmd "MYSQL_PWD=$MYSQL_PASSWORD mysql --no-defaults --protocol=TCP -h 127.0.0.1 -u $MYSQL_USER -D $MYSQL_DATABASE -Nse 'SELECT 1'"
      --health-interval 2s --health-timeout 5s --health-start-period 60s --health-retries 30
  redis:
    image: docker.io/library/redis:8.4.10-alpine3.22@sha256:0c0e8ac24792a847348f32f0f319315f450ce05b497cc5ca73aaaa60021e3b45
    options: >-
      --tmpfs /data
      --health-cmd "redis-cli -2 -e -h 127.0.0.1 PING | grep -qx PONG"
      --health-interval 2s --health-timeout 5s --health-retries 30
```

## 真服务 TLS 与连接变量

`verify -- <测试命令> [参数...]` 为子进程设置固定 DSN，凭据均为合成数据。TLS 测试从注入的变量读取信任材料及名称，并设置宿主 profile。

| 环境变量 | 用途 |
| --- | --- |
| `XIAO_DB_POSTGRES_DSN` | `postgresql://xiao_fixture:xiao_pg_fixture_password@127.0.0.1:15432/xiao_fixture` |
| `XIAO_DB_MYSQL_DSN` | `mysql://xiao_fixture:xiao_mysql_fixture_password@127.0.0.1:13306/xiao_fixture` |
| `XIAO_DB_REDIS_DSN` | `redis://127.0.0.1:16379/0`，RESP2 |
| `XIAO_DB_POSTGRES_CA_FILE`、`XIAO_DB_POSTGRES_TLS_SERVER_NAME` | `XIAO_DB_POSTGRES_TLS=1` 时注入 PEM CA 路径及 `postgres.xiao.test`，仍拨号到 `127.0.0.1:15432` |
| `XIAO_DB_MYSQL_FIXTURE_CA` | `XIAO_DB_MYSQL_TLS=1` 时注入 Base64 编码的 DER CA，证书 SAN 为 `mysql.xiao.test` |
| `XIAO_DB_REDIS_ROOT_DER` | `XIAO_DB_SERVICES_REDIS_TLS=1` 时注入 DER CA 路径，TLS 用例使用 `127.0.0.1:16380` 与 SAN `redis.xiao.test` |

PostgreSQL 和 Redis 各用 OpenSSL 签发独立的一日 CA 和带 DNS SAN 的服务器证书。PostgreSQL 覆盖在容器内把私钥以 `0600` 放入 `tmpfs`，配置 `hostssl` 和 SCRAM-SHA-256，并在 TLS 1.3 下通过 CA 及名称验证。Redis 覆盖增加 TLS 1.3 实例和只读 ACL。MySQL 在自己的卷中签发证书，重载 TLS 并配置使用 `caching_sha2_password` 的 TLS 专用账号。[PostgreSQL 覆盖](../../tools/gates/db-services/postgres-tls.yml) · [Redis 覆盖](../../tools/gates/db-services/redis-tls.yml)

三套 TLS 可单独启用或同时启用。TLS 模式用 `verify -- <测试命令>` 一次完成启停。PostgreSQL 和 Redis 的宿主证书目录位于 `target/db-services-tls-*`，MySQL 的私钥留在测试数据卷。每次运行使用临时测试材料，SQLite 使用独立内存库或临时文件。[单开、组合及 SQLite 命令](../../tools/gates/db-services/README.md)

`26_db_postgres`、`26_db_mysql` 和 `26_db_redis` 集成测试使用各自的协议夹具，`db_sqlite_tutorial` 使用本地 SQLite。真实服务用例通过本页的回环端点连接固定镜像，宿主 profile 使用相应的临时信任材料及合成凭据。

## 本机记录

2026-12-31，Windows x64，Docker Desktop 4.102.0，Engine 29.10.1（Linux amd64），Compose 5.8.1，Bun 1.4.5。Compose 四个健康状态均为 `healthy`，宿主三个回环端口可达。

```text
PostgreSQL SELECT version() => PostgreSQL 18.7 (Debian 18.7-1.pgdg12+5) on x86_64-pc-linux-gnu, compiled by gcc (Debian 12.2.0-14+deb12u1) 12.2.0, 64-bit
MySQL SELECT VERSION() => 8.4.13
Redis RESP2 PING => PONG
Redis INFO server => redis_version:8.4.10 redis_mode:standalone
Host TCP => 127.0.0.1:15432, 127.0.0.1:13306, 127.0.0.1:16379
```

宿主经两个回环 SQL 端口复查了登录和版本，Redis 命令返回 `+PONG`。检查三个数据库容器的路由表均无 IPv4 默认路由。

完整 `verify` 起停通过。重复 `up` 保持四个容器 ID，`check` 和重复 `down` 通过。显式 `--keep` 成功保留了四个容器，实测后执行 `down`。用退出码 7 模拟驱动测试失败时，门禁返回非零并打印日志、清理项目。按项目标签检查，容器、卷和网络残留均为 0。

MySQL 初始化日志发出临时 `root@localhost` 空口令（MY-010453）、自签名 CA（MY-010068）及容器 PID 目录（MY-011810）警告。三个数据库和回环转发器均达到就绪状态。service containers 示例在本机 Docker 内部网络复现，三个容器均通过健康检查，确认使用 `tmpfs`，Redis 可通过作业内别名返回 `PONG`。

### 2027-01-02 统一 TLS 复验

Windows x64 MSVC，Docker Engine 29.10.1（Linux amd64），Compose 5.8.1，Rust 1.96.0，Bun 1.4.5，OpenSSL 4.1.0。以下 PowerShell 命令在同一工作树依次执行。

```powershell
$env:XIAO_DB_HAPROXY_REGISTRY = 'docker.m.daocloud.io'
bun run db:services verify -- bun tools/gates/db-services/smoke.mjs

$env:XIAO_DB_MYSQL_TLS = '1'
bun run db:services verify -- cargo test --manifest-path core/rust/Cargo.toml --offline --locked -p xiao-runtime-mysql --all-features --lib real_mysql_84_tls_pool -- --ignored --test-threads=1
Remove-Item Env:XIAO_DB_MYSQL_TLS

$env:XIAO_DB_SERVICES_REDIS_TLS = '1'
bun run db:services verify -- cargo test --manifest-path core/rust/Cargo.toml --offline --locked -p xiao-runtime-redis --all-features --lib -- --ignored real_redis --test-threads=1
Remove-Item Env:XIAO_DB_SERVICES_REDIS_TLS

$env:XIAO_DB_POSTGRES_TLS = '1'
bun run db:services verify -- cargo test --manifest-path core/rust/Cargo.toml --offline --locked -p xiao-runtime-postgres --features pg-evidence --test real_service -- --ignored --test-threads=1

$env:XIAO_DB_MYSQL_TLS = '1'
$env:XIAO_DB_SERVICES_REDIS_TLS = '1'
bun run db:services verify -- cargo test --manifest-path core/rust/Cargo.toml --offline --locked --no-fail-fast -p xiao-runtime-mysql -p xiao-runtime-redis -p xiao-runtime-postgres --all-features --lib --tests -- --ignored --test-threads=1
Remove-Item Env:XIAO_DB_MYSQL_TLS, Env:XIAO_DB_SERVICES_REDIS_TLS, Env:XIAO_DB_POSTGRES_TLS

cargo test --manifest-path core/rust/Cargo.toml --offline --locked -p xiao-runtime-sqlite --features db-sqlite --lib -- --test-threads=1
```

| 验证 | 结果 | Compose 容器 / 卷 / 网络 / 宿主证书目录残留 |
| --- | --- | --- |
| 默认 smoke | PostgreSQL 18.7、MySQL 8.4.13 登录并返回 `SELECT 1`，Redis 8.4.10 standalone 返回 RESP2 `PONG` | 0 / 0 / 0 / 0 |
| MySQL TLS 单开 | 1 项通过 | 0 / 0 / 0 / 0 |
| Redis TLS 单开 | 3 项通过，TLS 探针返回 `PONG` | 0 / 0 / 0 / 0 |
| PostgreSQL TLS 单开 | 1 项通过，`pg_stat_ssl` 报 `TLSv1.3` | 0 / 0 / 0 / 0 |
| 三套 TLS 同开 | 5 项通过，MySQL 1、Redis 3、PostgreSQL 1 | 0 / 0 / 0 / 0 |
| SQLite bundled | 22 项通过 | 使用本地内存库和临时文件 |

按 Compose 项目标签检查容器、卷和网络，同时比较每轮 Docker 卷列表并检查工作树里的临时证书目录。三开夹具另复跑宿主 smoke，核对三个 CA 不同、PostgreSQL 拒绝明文登录。子命令主动退出 7 后，门禁记录诊断并退出 1，四项残留计数均为 0。强制终止三开验证进程后，另跑 `bun run db:services down`，实测将容器、卷、网络和宿主证书目录的计数从 5 / 3 / 2 / 1 清到 0 / 0 / 0 / 0。远端 GitHub Actions 作业待执行。
