# PostgreSQL service tests

工程期 27-DB-PG-REAL。

本目录保存 PostgreSQL 真实服务互操作测试。测试需要隔离的 PostgreSQL 18 服务、TLS 1.3、SCRAM 与一次性测试 CA。服务端使用 `hostssl … scram-sha-256`，证书包含与客户端配置一致的 DNS SAN。

- `XIAO_DB_POSTGRES_DSN` 使用数值回环地址和夹具账号。
- `XIAO_DB_POSTGRES_CA_FILE` 指向隔离 CA 的 PEM 文件。
- `XIAO_DB_POSTGRES_TLS_SERVER_NAME` 设置证书的 DNS SAN。

```powershell
cargo test --manifest-path core/rust/Cargo.toml --offline --locked -j 4 -p xiao-runtime-postgres --features pg-evidence --test real_service -- --ignored
```

默认测试将互操作用例标记为 ignored。显式运行缺少配置时失败。默认 Compose 服务提供明文探针，可附加 TLS 覆盖后通过扩展的 `bun run db:services verify --` 入口运行。参见 [PG 接线记录](../../../../../docs/DevDocs/26-db-pgsql-impl.md) 与 [服务夹具](../../../../../docs/DevDocs/27-db-services.md)。
