# HTTP 回环测试对端

## 职责

在隔离回环 DNS 上响应 A / AAAA，或保留请求以观察取消、超时与清退。TLS 对端复用 B7 固定证书，以测试信任锚和固定墙钟覆盖验证、认证关闭和截断。

## 工程期

B8-1 精确入口为 `http::client::tests::b8_1_http_client`，所有 DNS 与 TLS 测试都由该入口调度。
