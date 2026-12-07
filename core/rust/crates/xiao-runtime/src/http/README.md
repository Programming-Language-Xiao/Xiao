# Runtime HTTP/1.1 内核

## 职责

每个 Runtime 请求独占监听器、出站 client、入站请求和出站响应的代际。收发在调用线程运行，共用语法依赖、消息边界、发送预检、运行控制和进程额度。应用在完整边界和最后检查点通过后取得请求或响应。

## 工程期

- `client/` 提供出站 DNS、连接池、明文和 B7 TLS 传输。 [B8-1 回执](../../../../../../docs/DevDocs/assets/20o-b8/entry-20261207-b8-1/README.md)
- `server/` 提供明文监听、同步拉取、回复与有序停机。 [B8-2 回执](../../../../../../docs/DevDocs/assets/20o-b8/entry-20261207-b8-2/README.md)
- `unsupported.rs` 为其余构建目标提供宿主预检入口。 [冻结契约](../../../../../../docs/DevDocs/20o-b8-0-freeze.md)
- `vm.rs` 管理值槽、句柄别名和请求清退。`input.rs` 与 `output.rs` 在内核的预检和额度内完成 Xiao 值借读与复制。 [B8-3A 回执](../../../../../../docs/DevDocs/assets/20o-b8/entry-20261208-b8-3a/README.md)
