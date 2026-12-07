# Runtime HTTP 客户端

## 职责

每个 Runtime 请求独占 client 和响应代际。出站先检查归属、能力、运行控制和请求参数，随后在调用线程上推进可取消的名称解析、建连、收发与清退。响应通过完整消息边界和最后检查点后才进入请求资源表。

## 工程期

B8-1 交付 HTTP/1.1 客户端私有入口。`client/` 包含有界同步传输，`unsupported.rs` 提供其他目标的入口拒绝。 [冻结契约](../../../../../../docs/DevDocs/20o-b8-0-freeze.md) · [B8-1 回执](../../../../../../docs/DevDocs/assets/20o-b8/entry-20261207-b8-1/README.md)
