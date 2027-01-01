# 归档 Runtime 回归分组

## 职责

归档内部单元测试按主题分文件，由 [tests.rs](../tests.rs) 统一声明：

- [limits.rs](limits.rs)：两种模式的限额 N-1/N/N+1、文本与 Deflate 边界。
- [security.rs](security.rs)：复合错误优先级、畸形记录、路径/类型安全与确定性变异。
- [host_faults.rs](host_faults.rs)：宿主读写/清刷/删除故障、短读、取消与发布竞争。
- [faults.rs](faults.rs)：仅在测试线程生效的宿主步骤故障注入器。
- [measure.rs](measure.rs)：64 MiB 峰值驻留、并发峰值与进程私有预算实测。
- [property.rs](property.rs)：固定种子清单往返差分与 Unicode NFC/折叠不变式。
- [interop.rs](interop.rs)：Python `tarfile`/`zipfile` 参考样本的扩展互操作。
- [vectors.rs](vectors.rs)：直接构造经典 ZIP 记录的测试夹具。

## 验证

运行 `cargo test --offline --locked --manifest-path core/rust/Cargo.toml -p xiao-runtime --lib archive -- --include-ignored`。 [实施记录](../../../../../../../docs/DevDocs/26-archive.md)

## 工程期

27-ARCHIVE-HARDENING 补齐限额、安全、故障、RSS 与互操作矩阵；平台证据与剩余缺口见实施记录。
