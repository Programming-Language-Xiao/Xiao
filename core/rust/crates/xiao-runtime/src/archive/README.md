# 归档 Runtime 内核

## 职责

共享 VM 与 C ABI 的借读调用、有界容器解析、直接文件流和提交语义。归档路径使用 Unicode 16.0.0 NFC 与完全默认大小写折叠。

## 结构

- [mod.rs](mod.rs) 负责调用、清单、条目选择和拥有结果。
- [ustar.rs](ustar.rs) 与 [zip.rs](zip.rs) 核对原始记录并写确定性容器。[codec.rs](codec.rs) 分块处理负载。
- [budget.rs](budget.rs)、[io.rs](io.rs) 和 [host.rs](host.rs) 管理额度、运行控制与宿主文件提交。
- [path.rs](path.rs) 和 [unicode.rs](unicode.rs) 管理名称安全及冲突检查。[Unicode 许可](UNICODE-LICENSE.txt)

## 验证

运行 `cargo test --locked --manifest-path core/rust/Cargo.toml -p xiao-runtime --lib archive::tests`。 [实施记录](../../../../../../docs/DevDocs/26-archive.md)

## 工程期

27-ARCHIVE-IMPL 提供草案入口。实跑平台与待冻结事项见实施记录。
