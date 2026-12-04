# B7-4 AEAD 内核回执

实施基线为 `779fd478`。B7-4 交付 Runtime 内部的整块 ChaCha20-Poly1305 内核。B7-6 负责请求内归属、别名、代际、每请求 64 个密钥槽和运行入口。独立安全审阅待执行。 [冻结件](../../../20o-b7-0-freeze.md) · [机器契约](../entry-20261204-b7-0/freeze.json)

## 实现映射

| 操作 | 顺序与结果 |
| --- | --- |
| `new_key` | 检查 `str` 槽、位 8 `crypto` 授权、入口检查点和精确模式。依次预约进程密钥槽、取熵槽及保护字节，一次预分配后由 CSPRNG 系统源填满。通过最终检查点才交付 `AeadKeyState`。 |
| `seal` | 入口检查点、存活、`auto` 模式、明文和 AD 长度、元素、方向额度、暂存预算和分配。复制完成并通过后端前检查点后，预约计数与 nonce，再原地封装和拼接标签。 |
| `seal_with_nonce` | 入口检查点、存活、`caller` 模式、nonce 长度、明文和 AD 长度。按 nonce、明文、AD 的顺序逐项查类型和值域，再核对 nonce 前沿，之后沿用封装的额度、分配及预约流程。 |
| `open` | 入口检查点、存活、帧与 AD 上限、元素及最短帧。检查打开额度并预分配，复制完成并通过后端前检查点后才预约。完整认证成功后才填充明文槽，过最终检查点后交付。 |
| `destroy` | 原位弃置存活状态并清理 nonce 状态、计数与钥材，归还资源后交付已观察到的中断。重复销毁同一内核状态幂等。 |

钥材固定 32 字节，帧为 `nonce[12] || ciphertext || tag[16]`。明文最多 65,536 字节，AD 最多 16,384 字节，帧为 28～65,564 字节。进程最多持有 256 把密钥，取熵与 CSPRNG 共用 64 个并发槽。钥材和 `auto` 的前缀直接填入一块预分配缓冲。封装与打开各一次预分配紧凑暂存和结果槽，计入单操作 8 MiB、进程 128 MiB 的共享保护预算。校验、复制和结果转换每 1,024 项检查运行控制，宿主原语前后及发布前另行检查。 [AEAD 内核](../../../../../core/rust/crates/xiao-runtime/src/aead/mod.rs) · [共用取熵](../../../../../core/rust/crates/xiao-runtime/src/csprng/mod.rs) · [共享预算](../../../../../core/rust/crates/xiao-runtime/src/crypto.rs)

`AeadKeyState` 的 `Debug` 为固定类型文本，`len` 和 `raw` 只供 crate 内借读存活密钥。`ring 0.17.14` 执行加解密和认证，每次运算短时借用钥材。销毁、析构和未发布输出经 `zeroize 1.9.0` 清理 Runtime 持有的已初始化缓冲，包括紧凑明文与中断前写入的结果槽。依赖内部和平台残留的覆盖边界沿用冻结件。 [锁文件](../../../../../core/rust/Cargo.lock) · [秘密生命周期](../../../20o-b7-0-freeze.md#四csprng-与秘密生命周期)

## Nonce 和额度

`auto` 从同一系统源填入 32 字节密钥和独立的 8 字节前缀。单密钥的 nonce 按 `prefix[8] || counter_u32_be` 从 0 递增。计数器可表示末值用完后的耗尽状态。正常调用先受 `2²⁰` 次尝试额度约束。`caller` 接受任意首枚 12 字节 nonce，之后按整个无符号大端 96 位值严格递增。前沿随密钥存续，重复或回退报 `AEAD_NONCE_ORDER`，错用封装入口报 `AEAD_INVALID_MODE`。

nonce 保证限于同一个存活的密钥状态。重启时重建密钥与计数。透明内存复制、快照回滚和 VM 克隆无法由内核检测，复原后的宿主需为后续封装重新建钥。句柄别名共享状态及 fork 后的归属校验由 B7-6 接入。`open` 使用帧内 nonce，同一有效帧可以重复认证，业务协议负责拒绝重放。 [冻结的 AEAD 边界](../../../20o-b7-0-freeze.md#五aead)

封装与打开各自以检查算术累计最多 `2²⁰` 次及 `2³²` 字节。字节按等长负载加 AD 计量，nonce 与标签开销另计暂存。空负载也占一次，零字节请求仍受剩余次数约束。达到边界的合法调用可以完成。额度不足报 `AEAD_KEY_LIMIT`。

## 失败与重试

| 失败位置 | 状态与重试 |
| --- | --- |
| 参数、模式、长度、元素、nonce 顺序、短帧、预算、分配或预约前中断 | 密钥计数和 nonce 前沿无消耗。修正输入、释放资源或按上层运行控制开启可执行请求后，可以重新调用。分配失败使用 `X06-RUNTIME-011`。 |
| 创建密钥时熵源失败或中断 | 错误返回前擦除钥材缓冲并归还进程槽和保护预算。源失败报 `CSPRNG_ENTROPY_FAILED`。重试新建密钥并重新取熵。 |
| 预约后后端内部失败、认证失败或中断 | 暂存和待发布结果全部丢弃并擦除，已预约额度和封装 nonce 保留。继续封装时由 `auto` 取下一枚，或为 `caller` 提供更大的 nonce。再次打开会额外消耗一次打开额度。 |
| 短帧或认证材料不一致 | 统一 `AEAD_AUTH_FAILED` 和静态诊断。短帧在预约前拒绝，进入认证的失败计入打开方向。认证失败时结果槽始终为空，错误与调试文本省略密钥、nonce 和明文。 |

## 测试矩阵

| 场景 | 断言 |
| --- | --- |
| RFC 8439 §2.8.2 | 读取冻结 TSV，含 AD。分别比较帧的 nonce、密文与完整标签，并对标准帧独立验证明文。 |
| 负认证 | 改动 nonce、密文、标签、AD，另用错误密钥。检查统一错误、空结果槽、暂存擦除与打开计数。重复认证原始有效帧成功。 |
| 顺序与长度 | 核对类型、能力、入口中断、存活、模式和成对冲突的错误优先级。覆盖 11/13 字节 nonce、`int` 类型与值域、短帧和三项单次长度的上下边界。 |
| Nonce 与双向额度 | 核对 `auto` 从 0 及 u32 末值耗尽，`caller` 大端进位、重复、回退及最大值。覆盖两个方向的次数边界、字节边界、空负载和负认证计费。 |
| 资源与分配 | 填满进程密钥槽、CSPRNG 共用取熵槽及共享保护预算。分别注入钥材、暂存和结果槽的实际分配失败，检查归还与同 nonce 重试，并观察成功操作的两次预分配。 |
| 后端、检查点与清理 | 注入密钥后端初始化失败、熵部分填充失败、根取消、根截止和子任务取消。观察预约前后计数、复制中断、明文槽填充中断、最终发布中断、显式销毁和析构前的擦除。 |

用例集中在 `aead::tests::frozen_contract`。确定性填充、后端错误注入和擦除观测仅编入单测。系统源测试只核对成功路径的长度和生命周期。 [契约测试](../../../../../core/rust/crates/xiao-runtime/src/aead/tests.rs) · [冻结向量](../entry-20261204-b7-0/vectors/known-answer.tsv)

## 验证证据

运行环境为 Windows x64 MSVC、Rust 1.96.0。命令日志和退出码位于仓库的 `target/b7-4/`。本批的运行验证覆盖 Windows。

| 检查 | 结果与证据 |
| --- | --- |
| AEAD 精确用例 | 开发与优化配置各 1 通过、0 失败、0 忽略，退出 0。见 `exact-aead-final`、`exact-aead-release-final`。 |
| CSPRNG 精确回归 | 1 通过、0 失败、0 忽略，退出 0。见 `exact-csprng`。 |
| Runtime 单测 | 最终版本 408 通过、0 失败、1 既有忽略，退出 0。见 `runtime-lib-final`。 |
| Rust 工作区 | 209 组，1,980 通过、0 失败、82 既有忽略，退出 0。见 `workspace`、`workspace-summary.json`。 |
| Clippy、fmt、docs、layout、UseDocs | 均退出 0。见 `clippy-final`、`fmt`、`docs`、`layout-final`、`usedocs`。 |
| 普通发布库与可见性 | 构建退出 0。外部 crate 导入报私有模块 `E0603`，静态库扫描未命中 AEAD C ABI 和单测观测符号。见 `release-lib`、`release-boundary-final`。 |
| 依赖、范围与空白 | 锁文件与清单相对基线无差分。源码范围、文档链接、新文件空白和 `git diff --check` 均退出 0。见 `lock-boundary`、`source-boundary`、`git-diff-check`。 |

首次目录检查指出模块 README 缺少工程期小节，补齐后通过。首次发布可见性探针的 Rust 库路径漏写 `lib` 前缀，修正后得到 `E0603` 并通过符号扫描。原始记录见 `layout` 和 `release-boundary`。

```powershell
cargo test --locked --manifest-path core/rust/Cargo.toml -p xiao-runtime --lib aead::tests::frozen_contract -- --exact
cargo test --locked --release --manifest-path core/rust/Cargo.toml -p xiao-runtime --lib aead::tests::frozen_contract -- --exact
cargo test --locked --manifest-path core/rust/Cargo.toml --workspace --no-fail-fast
cargo clippy --locked --manifest-path core/rust/Cargo.toml --workspace --all-targets -- -D warnings
cargo fmt --manifest-path core/rust/Cargo.toml --all --check
bun run check:docs
bun run check:layout
bun run check:usedocs
cmd /c git diff --check
```
