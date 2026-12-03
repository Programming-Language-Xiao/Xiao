# B7-1 整块摘要内核回执

B7-1 以 `fbfa8c68` 为入口，交付 Runtime 内部 SHA-2 摘要和本机验证记录。验证环境为 Windows x64 MSVC、Rust `1.96.0`。 [B7-0 签收](../entry-20261204-b7-0/signoff.json)

## 实现映射

| 冻结要求 | 实现 |
| --- | --- |
| `digest` 和 `hex_digest` | 接收已核对外层类型的 `&str` 和 `&[RuntimeValue]`。`digest` 交付独立拥有的 `Vec<RuntimeValue>`，各槽为 `Int`。`hex_digest` 在预留缓冲直接编码为小写 ASCII，交付独立拥有的 `String`。三种算法的摘要宽度为 32 / 48 / 64 字节，十六进制为 64 / 96 / 128 个字符。 |
| 算法、长度、元素 | 入口检查运行控制，再按精确小写白名单、0～65,536 项、索引递增的类型和值域顺序检查。范围拒绝为 `CRYPTO_INVALID_BYTE`，元素类型拒绝沿用 `X06-RUNTIME-002`。 |
| 资源和分配 | 校验完成后按请求字节数预约紧凑输入及结果缓冲，受 8 MiB 单次和 128 MiB 进程额度约束。输入长度和额度超限为 `CRYPTO_LIMIT_EXCEEDED`，受控缓冲分配失败为 `X06-RUNTIME-011`，两者走 `ResourceError`。 |
| 摘要与交付 | 一次调用 `ring::digest`，核对后端算法及输出宽度。后端违约或可展开异常映射为 `CRYPTO_INTERNAL`。算法拒绝 `CRYPTO_UNSUPPORTED_ALGORITHM`、字节越界及内部失败走 `Error`，均使用固定诊断文本。 |
| 检查点与回收 | 两次输入遍历每 1,024 项检查，受控分配和后端调用前后检查，编码完成后在最终检查点交付。继续传播调用方传入的根取消、根截止或子任务取消。失败时释放输入和结果暂存，并归还预约额度。 |

本批产物是 crate 内部函数。资源恢复或运行中断解除后可重试原输入，参数错误按相应诊断修正。 [冻结文档](../../../20o-b7-0-freeze.md) · [机器契约](../entry-20261204-b7-0/freeze.json) · [内核](../../../../../core/rust/crates/xiao-runtime/src/hash/mod.rs) · [运行控制](../../../../../core/rust/crates/xiao-runtime/src/operation_control.rs)

## 向量与测试矩阵

三条冻结向量来自 NIST CAVP 字节向量包中的 `SHA256ShortMsg.rsp`、`SHA384ShortMsg.rsp` 和 `SHA512ShortMsg.rsp`，均取 `Len = 24`。测试直接读取冻结表中 `hash` 行。 [冻结向量](../entry-20261204-b7-0/vectors/known-answer.tsv) · [来源、成员及摘要](../entry-20261204-b7-0/vectors/sources.json)

九条补充向量以 Python 3.12.8 `hashlib` 生成，逐条用 OpenSSL 3.5.5 的 `openssl dgst -<算法> -binary` 复算。每种算法输入分别为空字节串、ASCII `abc` 和 `bytes(range(256)) * 256`。补充向量文件的 SHA-256 是 `73237c1bd6062fe14075e1984c8b0cba31c4fd293594511f44236ccc4c65780b`。 [补充向量](vectors.tsv)

| 范围 | 核对内容 |
| --- | --- |
| 三种 SHA-2 算法 | 12 条向量逐字比较整数摘要与十六进制。每条重复执行，核对确定性、固定长度和小写 ASCII。 |
| 输入边界 | 0 和 65,536 项接纳，65,537 项超限。长块覆盖 0～255 全域，拒绝 -1、256 和非 `int` 槽，含最后索引。 |
| 白名单与优先级 | 拒绝 `md5`、`sha1`、大小写变体、空串和末尾空格。先观察入口中断，再检查算法、长度及首个无效元素。字节检查先于额度申请。 |
| 资源与失败原子性 | 8 MiB 单次预约和 128 MiB 总额边界，暂存与两种结果缓冲的分配失败，后端异常和宽度异常。逐一中断两种入口的全部检查点，核对无结果、无存活缓冲和额度归还，随后重试。 |

覆盖矩阵集中在 `hash::tests::frozen_contract`，精确运行得到 `1 passed / 0 failed / 0 ignored`。 [契约测试](../../../../../core/rust/crates/xiao-runtime/src/hash/tests.rs)

## 依赖差分

`xiao-runtime` 的依赖声明固定 `ring =0.17.14`，关闭默认特性并启用 `std`，与 B7-0 首选探针一致。主仓与基准锁各增加一条 `xiao-runtime → ring` 边，复用锁内现有 `ring` 包及传递依赖。两份锁各自与入口提交核对，包、版本和校验和逐项一致。 [Runtime 清单](../../../../../core/rust/crates/xiao-runtime/Cargo.toml) · [主仓锁](../../../../../core/rust/Cargo.lock) · [基准锁](../../../../../tests/benchmarks/Cargo.lock) · [探针清单](../entry-20261204-b7-0/probe/selected/Cargo.toml)

## 失败与重试

- 布局首轮报 `A0-LAYOUT-001`，新模块的 README 缺少可识别的职责段。补齐后复跑退出 0。 [模块说明](../../../../../core/rust/crates/xiao-runtime/src/hash/README.md) · [首轮与复跑记录](verification.json)
- 契约测试注入暂存与结果分配失败，并在输入扫描、依赖调用及结果交付等检查点中断。两种入口均回收临时缓冲及预约额度，随后用原输入重试。 [失败与重试断言](../../../../../core/rust/crates/xiao-runtime/src/hash/tests.rs)

## 验证证据

| 门禁 | 结果 |
| --- | --- |
| 精确契约测试 | 1 通过、0 失败、0 忽略，退出 0。 |
| Rust 工作区发布配置 | 1,977 通过、0 失败、82 忽略，退出 0。 |
| 全目标 Clippy、fmt、docs、layout、UseDocs | 均退出 0。 |
| 锁定依赖树、B7-0 冻结件复算、变更范围及 Git 空白检查 | 均退出 0。 |

核验文件记录各项命令、退出码、测试计数、输出摘要及文件身份。本机标准输出和标准错误的原件位于仓库根下的 `target/b7-1/`。 [验证记录](verification.json)
