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

| 服务 | 宿主地址 | 作业内地址 | 合成凭据 |
| --- | --- | --- | --- |
| PostgreSQL | `127.0.0.1:15432` | `postgres:5432` | 数据库和用户均为 `xiao_fixture`，口令 `xiao_pg_fixture_password`，SCRAM-SHA-256 |
| MySQL | `127.0.0.1:13306` | `mysql:3306` | 数据库和用户均为 `xiao_fixture`，口令 `xiao_mysql_fixture_password`，默认 `caching_sha2_password`。初始化专用 `root@localhost` 口令为 `xiao_mysql_fixture_root_password` |
| Redis | `127.0.0.1:16379` | `redis:6379` | DB 0，无认证。探针用 `redis-cli -2`，Compose 关闭 RDB 和 AOF |

Docker 在 `internal: true` 网络上跳过端口发布。三个数据库只加入此网络，且没有默认路由。HAProxy 同时加入内部网络和关闭 IP masquerade 的入口桥接网络，三个 TCP 映射仅绑定宿主 IPv4 回环。代理通过 Docker DNS 解析固定的后端服务名，配置以只读方式挂载。[转发配置](../../tools/gates/db-services/haproxy.cfg)

## 本地启停和门禁

从仓库根运行，使用 Bun 1.4.x、Docker Engine 28+ 的 Linux 容器和支持 `up --wait` 的 Compose 插件。使用本机 Docker context。缺少的固定镜像会自动拉取，也可提前执行 `docker compose -f tools/gates/db-services/docker-compose.yml pull`。

```sh
bun run db:services verify
bun run db:services up
bun run db:services check
bun run db:services down
```

- `up` 等待四个健康检查，官方客户端经转发层查询三项服务版本，并探测宿主的三个回环端口。重复执行可复用已就绪的实例。
- `check` 检查运行中的夹具并复跑探针。`verify` 启动并检查，可接受 `verify -- <命令> [参数...]` 以运行测试。测试以当前工作目录执行。
- `verify` 完成后调用 `down --volumes`。启动、探针或测试失败时打印容器日志尾部并清理，返回非零。`verify --keep` 仅在成功时保留夹具。进程被强制终止后，按同一工作树的 `down` 清理。
- `down` 按工作树真实路径派生的 Compose 项目名清理本项目拥有的容器、卷与网络。三个卷随 `down` 释放，已下载镜像留在缓存。同一 Docker 主机上串行使用这组固定端口。

本机的三个数据库镜像均从 Docker Hub 拉取成功。HAProxy 的官方引用在 registry 的 `HEAD /v2/library/haproxy/manifests/sha256:…` 超时，Docker 返回 `connectex: A connection attempt failed because the connected party did not properly respond after a period of time`。两个镜像站返回了同一 manifest 摘要。只切换 HAProxy 的 registry 前缀，标签和摘要相同。

```powershell
$env:XIAO_DB_HAPROXY_REGISTRY = 'docker.m.daocloud.io'
bun run db:services verify
```

## CI service containers

运行宿主回环用例的 Linux CI 作业使用 Compose。先准备镜像和构建依赖，再用 `bun run db:services verify -- <测试命令> [参数...]` 串联测试和清理。保留测试日志，必要时在作业的 `if: always()` 步骤再执行 `bun run db:services down`。

只需访问作业网络的用例可把以下 `services` 加到 GitHub Actions 的 Linux 容器作业。健康检查由 Actions 等待，测试容器使用上表的作业内地址。服务数据放在 `tmpfs`，作业结束由 runner 清理服务容器及其网络。GitHub Actions 的默认作业网桥允许出网，应在已限制公网出站的隔离 runner 上使用此配置。镜像拉取和依赖准备在测试阶段之前完成。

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

## 27-DB-DRIVER 互操作约定

- 所有连接只用已知回环端点或作业内隔离网络。测试阶段禁止公网访问，准备阶段先拉取镜像和依赖。固定标签、摘要和每次跑到的服务版本随验收记录保存。
- SQLite 在每次运行使用新的内存库或独占临时文件。PostgreSQL 宿主 profile 注入已核准数值 peer、TLS 主机名和一次性信任材料，验证 SCRAM。MySQL 同样由宿主注入 endpoint、TLS 信任和合成凭据，验证 `caching_sha2_password`。真实 TLS 互操作需为服务配置测试证书，并验证证书与主机名。当前服务探针只检查就绪、登录和版本。
- Redis 使用 Compose 回环地址、DB 0 和 RESP2，覆盖 `PING`、二进制键值、nil 和连接关闭。当前 Xiao `connect_local` 接受数值回环，直接用它测试时在宿主调用 Compose 入口。
- 为各驱动记录 VM 和适用的原生载体结果，SQL 覆盖绑定、NULL、事务提交与回滚，并记录失败类型。每次运行使用独立测试对象，失败时先留日志，再释放测试对象和夹具。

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

MySQL 初始化日志发出临时 `root@localhost` 空口令（MY-010453）、自签名 CA（MY-010068）及容器 PID 目录（MY-011810）警告。三个数据库和回环转发器均达到就绪状态，未见启动故障。CI 示例在本机 Docker 内部网络复现，三个容器均通过健康检查，确认使用 `tmpfs`，Redis 可通过作业内别名返回 `PONG`。实际 GitHub Actions 作业及 Xiao 四驱动的真实服务互操作留待后续执行。
