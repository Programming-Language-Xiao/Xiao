---
id: library.db.redis
title: 使用 Redis 回环客户端
status: draft
audience: learner
module: stdlib.db.redis
stage: 26DB.REDIS
version: "0.1.0"
---

# 使用 Redis 回环客户端

Xiao 0.1.0、Runtime ABI 1.26 的草稿接口从 `std.db.redis` 或 `stdlib.db.redis` 导入。运行示例需使用以 `--features db-redis` 构建的 `xiao-core`，例如 `cargo build --manifest-path core/rust/Cargo.toml -p xiao-driver --features db-redis`。连接只接受 `127.0.0.1` 或 `::1` 字面量、端口 1～65535、DB 0 和无认证的 RESP2 对端。请使用本机隔离实例。例程从第一个程序参数读取端口。

用 `xiao run --allow-database --allow-crypto client.xiao -- <port>` 运行下列源码。两个开关独立授予 `database` 和 `crypto`。CLI 默认授予 `network` 和 `clock`。嵌入宿主可为连接操作显式设置 `0x30a`，并为示例增加读取参数和打印所需的 `process` 与 `stdout`。

```xiao
import std.db.redis as redis
from std.args import argv

port = int(lfloat(argv()[0]))
conn = redis.connect_local("127.0.0.1", port, 0, 2000)
try
    saved = redis.command(conn, "SET", [[107, 0], []], 1000)
    redis.result_close(saved)
    result = redis.command(conn, "GET", [[107, 0]], 1000)
    try
        print(redis.kind(result, 0))
        print(len(redis.fetch_bytes(result, 0)))
    finally
        redis.result_close(result)
    deleted = redis.command(conn, "DEL", [[107, 0]], 1000)
    try
        print(redis.fetch_int(deleted, 0))
    finally
        redis.result_close(deleted)
    missing = redis.command(conn, "GET", [[107, 0]], 1000)
    try
        print(redis.kind(missing, 0))
    finally
        redis.result_close(missing)
finally
    redis.close(conn)
```

示例为二进制键 `[107, 0]` 写入空 bulk，读回并删除后再验证缺失。预期程序 stdout 为以下四行，退出 0。CLI 在 stderr 显示运行摘要。见[夹具源码](../../../../tests/fixtures/docs/db/redis/client.xiao.txt)。

```text
bytes
0
1
nil
```

## 命令与结果

`ping(conn, ms)` 成功时返回 `true`。`command(conn, verb, args, ms)` 接受下表中的大写命令。`args` 类型为 `[[int]]`，每个内层数组表示一个字节串，元素取值 0～255。键须为 1～1024 字节。

| 命令 | 参数 | 结果 |
| --- | --- | --- |
| `PING` | 无 | `PONG` 字节 |
| `GET` | 1 个键 | 字节或 `nil` |
| `SET` | 1 个键和 1 个值 | `OK` 字节，值可为空 |
| `DEL`、`EXISTS` | 1～3 个键 | 整数 |
| `MGET` | 1～3 个键 | 按传入顺序返回字节或 `nil` |
| `INCR`、`TTL` | 1 个键 | 整数 |
| `EXPIRE` | 1 个键和十进制秒数字节 | 0 或 1，秒数为 1～2147483647 |

`count(result)` 返回项数，标量为 1。`kind(result, index)` 从零开始索引，返回 `bytes`、`int` 或 `nil`。用 `fetch_bytes` 或 `fetch_int` 读取相同类型的值。`result_close` 和 `close` 可重复调用。结果独立物化，可在关闭连接后读取，直到结果关闭或请求结束。

## 排查错误

- `X06-RUNTIME-026` 表示缺少能力。网络操作依次检查数据库、网络、时钟、密码。结果访问与释放仅要求数据库能力。
- `DB_TARGET_DENIED` 表示目标不符合入口的地址策略。`DB_CONFIG` 表示配置、参数或期限无效。受控 Rust 宿主可通过 `with_profiles` 向 `connect(profile, ms)` 注册 TLS 1.3 的 DB0 连接，支持密码和 ACL 用户。CLI 示例使用显式明文回环入口。
- `DB_TIMEOUT`、`DB_IO`、`DB_PROTOCOL` 和入站 `DB_LIMIT_EXCEEDED` 会清退无法继续使用的连接。`DB_OUTCOME_UNKNOWN` 表示 Redis 可能已经执行写操作，但客户端缺少有效的终态确认。驱动清退连接，重放次数为零。应用应先核对业务状态。
- `DB_TYPE`、`DB_INDEX` 提示读取方式或位置有误。正常读取不打印响应值，服务端错误正文也不进入诊断。

连接、命令和 `ping` 分别限 1～10000、1～30000 和 1～2000 ms。请求帧上限 72 KiB，单个响应 bulk 上限 64 KiB，响应总长上限 256 KiB。一次受控请求及其子任务共用最多 8 个连接、8 个结果。每进程 Redis 物理连接最多 16 个，规范主机跨端口合计最多 4 个。 [实现范围和验证记录](../../../DevDocs/26-db-redis-impl.md)
