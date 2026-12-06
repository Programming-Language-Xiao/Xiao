# 压缩 Runtime 内核

## 职责

借读字节数组并交付独立的拥有数组。提供整块 gzip 与 zlib 的帧校验、确定性编码、绝对资源上限和运行控制检查。 [冻结契约](../../../../../../docs/DevDocs/20o-b6-0-freeze.md#四compression)

## 结构

- [mod.rs](mod.rs) 定义四个入口和错误身份。
- [frame.rs](frame.rs) 验证帧头和校验尾。
- [codec.rs](codec.rs) 分段推进 raw DEFLATE。
- [buffer.rs](buffer.rs) 核算私有内存，转换字节数组。
- [tests.rs](tests.rs) 回放冻结向量和 Runtime 边界。

## 验证

运行 `cargo test --locked --manifest-path core/rust/Cargo.toml -p xiao-runtime --lib compression::tests`。

## 工程期

B6B 交付共享 Rust 入口，B6C 接入语言签名、VM 和原生 ABI。
