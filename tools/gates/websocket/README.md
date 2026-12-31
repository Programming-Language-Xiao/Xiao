# WebSocket 回环互操作门禁

工程期 27-WS-HARDENING。在仓库根目录构建 Xiao 核心并运行 Bun 夹具。需要缓存中的 Rust 依赖及 PATH 上的 Bun。

```powershell
cargo build --manifest-path core/rust/Cargo.toml --locked --offline -p xiao-driver --bin xiao-core
bun tools/gates/websocket/interop.ts
```

Bun 在 `127.0.0.1` 选择空闲端口，使用真实 Xiao VM 连接。核对双导入、文本和二进制回显、双向 Ping/Pong、分片跨 UTF-8 字符边界，以及两端发起的 Close 码和原因。若构建使用其他产物目录，将 `xiao-core` 路径作为脚本的第一个参数传入。
