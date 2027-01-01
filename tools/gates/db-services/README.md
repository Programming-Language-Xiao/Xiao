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

`verify` 通过 `up --wait-timeout 150` 等待服务就绪，检查版本及回环端口，然后运行 `--` 后的命令。失败时在 10 秒内尝试收集每容器末尾 80 行日志，随后清理该工作树的容器、卷和网络。`verify --keep` 在成功时保留项目，便于诊断。`up` 和 `down` 均可重复执行，同一 Docker 主机上的这组端口供一个运行中的夹具使用。

## CI 与驱动测试

GitHub Actions 独立 Linux 作业按 DB 相关路径在 PR 和 `main` 推送时触发，也支持手动触发。作业复用 Compose 中的固定镜像摘要和上面的宿主 smoke，验证命令限时 6 分钟，失败或取消后另有 `down` 兜底步骤。[DB 服务工作流](../../../.github/workflows/db-services.yml)

`verify --` 为子命令设置 `XIAO_DB_POSTGRES_DSN`、`XIAO_DB_MYSQL_DSN` 和 `XIAO_DB_REDIS_DSN`。当前 smoke 从宿主执行两条 `SELECT 1` 和一个 RESP2 `PING`。Xiao 真服务测试可在同一入口运行。SQL TLS 测试可使用调用方提供的 CA 文件和证书主机名。

## MySQL 真库 TLS 用例

为 `verify --` 设置 `XIAO_DB_MYSQL_TLS=1`。夹具在 MySQL 容器内以临时 CA 签发带 `mysql.xiao.test` SAN 的证书，重载 TLS，建立专用的 `caching_sha2_password` 合成账号和 InnoDB 测试表。私钥留在容器卷，子命令在收到上述三个 DSN 的同时，通过 `XIAO_DB_MYSQL_FIXTURE_CA` 收到 Base64 编码的 CA 证书。该用例固定从宿主回环 `127.0.0.1:13306` 连接并验证证书名称。

```powershell
$env:XIAO_DB_MYSQL_TLS = '1'
bun run db:services verify -- cargo test --manifest-path core/rust/Cargo.toml --offline --locked -j 4 -p xiao-runtime-mysql --all-features real_mysql_84_tls_pool -- --ignored --test-threads=1
```

## Redis 真库 TLS 用例

从仓库根执行下列 PowerShell 命令可加入 Redis TLS 夹具。此模式使用 PATH 中的 OpenSSL 在 worktree 的 `target/` 生成短期 CA 和服务器证书，使用同一固定 Redis 镜像并仅发布 `127.0.0.1:16380`。用例使用合成密码和只读 ACL。子命令通过 `XIAO_DB_REDIS_ROOT_DER` 收到 CA 文件路径，文件随门禁清退。

```powershell
$env:XIAO_DB_SERVICES_REDIS_TLS = '1'
bun run db:services verify -- cargo test --manifest-path core/rust/Cargo.toml --offline --locked -p xiao-runtime-redis --all-features -- --ignored real_redis --test-threads=1
```

Redis TLS 需要使用 `verify -- <命令>`。两个 TLS 开关可在同一次验证中开启，子命令会同时收到两个 CA 变量及上述三个 DSN。

[镜像标签与摘要、镜像站用法、连接变量、CI 配置、诊断和实测记录](../../../docs/DevDocs/27-db-services.md)
