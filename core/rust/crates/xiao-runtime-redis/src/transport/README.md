# Redis TLS 传输测试

工程期 27-DB-REDIS-READY。

职责是验证固定测试 CA、TLS 1.3 record 分片、RESP 边界和取消清退。

边界是 crate 内的 cfg(test) 测试，不提供生产 CA、socket 或协议实现。
