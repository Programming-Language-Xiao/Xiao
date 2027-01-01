# 数据库服务夹具

工程期 27-DB-SERVICES。此目录提供固定版本的 Compose 配置、回环 TCP 转发和服务门禁。使用 Bun 1.4.x、运行 Linux 容器的 Docker Engine 28+，以及支持 `up --wait` 的 Docker Compose。

从仓库根目录运行以下命令。

```sh
bun run db:services verify
# 分步运行
bun run db:services up
bun run db:services check
bun run db:services down
```

| 服务端点 | 夹具身份 |
| --- | --- |
| PostgreSQL `127.0.0.1:15432` | 数据库及用户 `xiao_fixture`，口令 `xiao_pg_fixture_password` |
| MySQL `127.0.0.1:13306` | 数据库及用户 `xiao_fixture`，口令 `xiao_mysql_fixture_password` |
| Redis `127.0.0.1:16379` | DB 0，单节点 RESP2，无认证 |

`verify -- <命令> [参数...]` 在探针通过后运行测试命令，退出时清理该工作树的容器、卷和网络。`verify --keep` 在成功时保留项目，便于诊断。`up` 和 `down` 均可重复执行，同一 Docker 主机上的这组端口供一个运行中的夹具使用。

从仓库根执行下列 PowerShell 命令可加入 Redis TLS 夹具。此模式使用 PATH 中的 OpenSSL 在 worktree 的 `target/` 生成短期 CA 和服务器证书，使用同一固定 Redis 镜像并仅发布 `127.0.0.1:16380`。用例使用合成密码和只读 ACL。测试构建从 `XIAO_DB_REDIS_ROOT_DER` 读取 CA，文件随门禁清退。

```powershell
$env:XIAO_DB_SERVICES_REDIS_TLS = '1'
bun run db:services verify -- cargo test --manifest-path core/rust/Cargo.toml --offline --locked -p xiao-runtime-redis --all-features -- --ignored real_redis --test-threads=1
```

[镜像标签与摘要、镜像站用法、CI 配置和实测记录](../../../docs/DevDocs/27-db-services.md)
