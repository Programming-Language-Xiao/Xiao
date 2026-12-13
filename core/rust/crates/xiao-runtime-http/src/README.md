# HTTP Runtime 源码

工程期 20O-B8。`http/` 处理 HTTP 输入、消息边界、同步宿主传输和请求归属。`abi_http.rs` 借用核心的原生请求上下文和输出槽，发布 HTTP C ABI 符号。`abi_http_tests.rs` 验证槽所有权、失败原子性、能力预检与关闭后的别名。 [构建与依赖](../README.md)
