# PostgreSQL service tests

工程期 27-DB-PG-REAL。

本目录保存 PostgreSQL 真实服务互操作测试。测试需要隔离的 PostgreSQL 18 服务、TLS 1.3、SCRAM 与一次性测试 CA。服务端使用 `hostssl … scram-sha-256`，证书包含与客户端配置一致的 DNS SAN。

- `XIAO_DB_POSTGRES_DSN` 使用数值回环地址和夹具账号。
- `XIAO_DB_POSTGRES_CA_FILE` 指向隔离 CA 的 PEM 文件。
- `XIAO_DB_POSTGRES_TLS_SERVER_NAME` 设置证书的 DNS SAN。

```powershell
$env:XIAO_DB_POSTGRES_TLS = '1'
bun run db:services verify -- cargo test --manifest-path core/rust/Cargo.toml --offline --locked -p xiao-runtime-postgres --features pg-evidence --test real_service -- --ignored --test-threads=1
```

默认测试将互操作用例标记为 ignored。显式运行缺少配置时失败。`verify` 应用 PostgreSQL TLS 覆盖，为子命令提供上述三个变量，并在退出后清理夹具。参见 [PG 接线记录](../../../../../docs/DevDocs/26-db-pgsql-impl.md) 与 [服务夹具](../../../../../docs/DevDocs/27-db-services.md)。
