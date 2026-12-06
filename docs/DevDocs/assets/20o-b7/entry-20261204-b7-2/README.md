# B7-2 HMAC 内核回执

入口提交为 `83f6daeb`。本批交付 Runtime crate 内部的整块 HMAC。调用方在根检查点后检查 `Secret` 存活并借出密钥字节，句柄接线归 B7-6。 [B7-0 冻结件](../../../20o-b7-0-freeze.md) · [机器契约](../entry-20261204-b7-0/freeze.json) · [B7-1 回执](../entry-20261204-b7-1/README.md)

## 实现映射

| 冻结要求 | 实现 |
| --- | --- |
| 算法及宽度 | 精确匹配 `sha256`、`sha384`、`sha512`，映射到 `ring::hmac` 的三个 SHA-2 常量。密钥和完整标签分别固定为 32、48、64 字节，数据可含 0～65,536 项。 |
| 校验顺序 | 内核先查运行控制，再验算法、密钥长度、数据长度和 `verify` 的来端标签长度。随后按 data、tag 和递增索引检查元素类型及 0～255 值域。长度、类型和值域拒绝分别按冻结错误码返回。 |
| 额度及分配 | 通过元素检查后预约紧凑数据缓冲及 `sign` 的完整整数结果槽或 `verify` 的紧凑来端标签缓冲。`hash` 与 `hmac` 共用 8 MiB 单次、128 MiB 进程额度。受控分配失败走 `X06-RUNTIME-011`，预约超限走 `CRYPTO_LIMIT_EXCEEDED`。 |
| 签名 | 调用 `ring::hmac::sign`，独立核对实际输出宽度，构造完整的 `Vec<RuntimeValue>`。最终检查点通过后转交结果。 |
| 验证 | 来端长度在扫描元素前独立检查，错误为 `HMAC_TAG_LENGTH`。计算后分别用预期宽度核对计算标签及已复制的来端标签，内部宽度异常为 `CRYPTO_INTERNAL`。通过后调用一次 `subtle::ConstantTimeEq::ct_eq`，取一次布尔结果，等长内容不符返回 `false`。最终检查点通过后交付。 |
| 检查点 | 校验和复制按每 1,024 项检查，分配及 ring 调用前后检查，验证另在比较前和结果交付时检查。根取消、根截止、子任务取消沿调用方的中断通道返回。 |

[HMAC 内核](../../../../../core/rust/crates/xiao-runtime/src/hmac/mod.rs) · [共用预约和字节检查](../../../../../core/rust/crates/xiao-runtime/src/crypto.rs) · [运行控制](../../../../../core/rust/crates/xiao-runtime/src/operation_control.rs)

## 向量与测试矩阵

RFC 4231 §4.2 用例 1 直接读取冻结表中三条 HMAC 行。测试将 20 字节公开夹具按相应宽度零扩展，回放原始的完整标签。用例 6 追加三条 §4.7 完整标签，先断言原始 131 字节密钥被两种入口拒绝，再以对应 SHA-2 摘要作为 RFC 的等价密钥回放。原文与 B7-0 记录的 SHA-256 一致，密钥适配只在向量夹具中执行。 [冻结向量](../entry-20261204-b7-0/vectors/known-answer.tsv) · [冻结来源](../entry-20261204-b7-0/vectors/sources.json) · [用例 6](rfc4231-case-6.tsv)

| 范围 | 核对内容 |
| --- | --- |
| 签名与验证 | 三种算法各两条完整标签向量，逐条重复签名并验证。检查输出整数槽、固定宽度与确定性。 |
| 数据与标签边界 | 接纳空块和覆盖完整字节值域的 65,536 项，拒绝 65,537 项。拒绝截断标签，等长标签首项或尾项改变时返回 `false`。 |
| 错误优先级 | 同时传入无效参数，检查入口中断、算法白名单、密钥长度、数据长度、标签长度、data 再 tag、按索引的类型和值域，以及元素校验先于预约。 |
| 比较实现 | 源码断言验证入口使用实际 ring 后端，来端长度先于元素扫描和计算，双方实际长度先于单次 `subtle` 调用，结果经最终检查点发布。 |
| 资源与故障 | 校验单次及进程预算，填满进程预算时 `hash` 和两种 HMAC 入口均拒绝。对两种入口注入两处缓冲分配失败和全部检查点中断，另注入后端宽度异常与异常展开。断言临时缓冲及额度回收，再用原输入重试。 |

覆盖集中在 `hmac::tests::frozen_contract`，源码断言及运行记录供独立比较路径审阅。 [契约测试](../../../../../core/rust/crates/xiao-runtime/src/hmac/tests.rs)

## 依赖差分

Runtime 新增 `subtle =2.6.1` 的直接依赖，关闭其默认特性。`ring =0.17.14` 沿用现有声明。主仓和基准锁均只新增 `xiao-runtime → subtle` 一条边，复用既有包、版本、校验和及传递闭包。 [Runtime 清单](../../../../../core/rust/crates/xiao-runtime/Cargo.toml) · [主仓锁](../../../../../core/rust/Cargo.lock) · [基准锁](../../../../../tests/benchmarks/Cargo.lock)

## 失败与重试

校验拒绝可按诊断修正实参。预约或分配失败、中断和后端异常由作用域回收缓冲和额度，调用方只在最终检查通过时收到签名或验证结果。测试在释放预算、移除故障或恢复运行控制后用原输入重试。密钥字节由调用方持有，内核借读切片，错误和断言只报告静态描述或非敏感元数据。

布局首轮报 `A0-LAYOUT-001`，目录说明缺少工程阶段标记。补齐 `B7-2 阶段` 后复跑通过。 [目录说明](../../../../../core/rust/crates/xiao-runtime/src/hmac/README.md)

## 验证证据

本机标准输出和标准错误保存在仓库下的 `target/b7-2/`。验证环境为 Windows x64 MSVC、Rust `1.96.0`。

| 检查 | 结果 | 日志前缀 |
| --- | --- | --- |
| HMAC 精确契约测试 | 开发和发布配置各 1 通过、0 失败、0 忽略，均退出 0。 | `exact-hmac-final`、`exact-hmac-release` |
| B7-1 精确契约复跑 | 1 通过、0 失败、0 忽略，退出 0。 | `exact-hash` |
| Rust 工作区发布配置 | 1,978 通过、0 失败、82 忽略，退出 0。 | `workspace-release` |
| 全目标 Clippy 与 fmt | 退出 0。 | `clippy`、`fmt` |
| docs、layout、UseDocs | 最终运行均退出 0。 | `docs`、`layout-final`、`usedocs` |
| 主仓与基准锁定依赖解析 | 退出 0。 | `workspace-tree`、`benchmarks-tree` |
| 冻结件复算、范围及空白检查 | 均退出 0。 | `freeze`、`boundary`、`git-diff-check` |

```powershell
cargo test --locked --manifest-path core/rust/Cargo.toml -p xiao-runtime --lib hmac::tests::frozen_contract -- --exact
cargo test --locked --release --manifest-path core/rust/Cargo.toml --workspace --no-fail-fast
```
