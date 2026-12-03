# B7-3 CSPRNG 内核回执

实施基线为 `e2df9109`。本批交付 Runtime crate 内部的系统取熵和秘密缓冲。B7-6 接入语言与运行入口、每请求 64 个 Secret 的槽表及请求归属、代际和别名。 [B7-0 冻结件](../../../20o-b7-0-freeze.md) · [机器契约](../entry-20261204-b7-0/freeze.json) · [位 8 能力契约](../entry-20261204-b7-contract/README.md)

## 实现映射

| 顺序 | 实现 |
| --- | --- |
| 1 | Rust 内核签名接收一个必填值槽，检查实际类型为 `int`，类型错误为 `X06-RUNTIME-002`。ABI 槽检查随运行入口接入。 |
| 2 | 复用 `require_capability` 检查位 8 `crypto`，缺位报 `X06-RUNTIME-026`。能力检查在运行控制、分配及宿主取熵前完成。 |
| 3 | 使用 `Control::begin` 检查运行控制。根取消、根截止及子任务取消身份随调用方回调原样传递。 |
| 4 | 校验长度 1～65,536。负数、零和超长报 `CSPRNG_INVALID_LENGTH`。 |
| 5 | 依次预约进程秘密槽、取熵并发槽和保护字节。秘密槽上限 256，取熵并发上限 64，保护预算沿用单次 8 MiB 与进程 128 MiB。超限报 `CRYPTO_LIMIT_EXCEEDED`。 |
| 6 | 一次预留所需的缓冲并初始化。受控分配失败报 `X06-RUNTIME-011`。 |
| 7 | 使用 `SystemRandom::fill` 完整填充，每片最多 4,096 字节。分配与每次取熵调用前后均检查运行控制。系统源报错则交付 `CSPRNG_ENTROPY_FAILED`。 |
| 8 | 最终检查点通过后转交 `SecretBytes`。该类型持有秘密槽和保护字节直至释放，取熵槽随调用结束归还。 |

`SecretBytes::len` 提供长度元数据，`as_bytes` 提供 crate 内借读，字段保持私有。`Debug` 固定为 `SecretBytes`。析构先用 `zeroize` 擦除全部已初始化字节，再释放缓冲和额度。预分配后原地填充，秘密缓冲在生命周期内只分配一次。 [内核](../../../../../core/rust/crates/xiao-runtime/src/csprng/mod.rs) · [共享保护预算](../../../../../core/rust/crates/xiao-runtime/src/crypto.rs) · [运行检查点](../../../../../core/rust/crates/xiao-runtime/src/operation_control.rs)

## 熵源与依赖

内核按冻结目标编译，调用锁定的 `ring 0.17.14`，由其 `SystemRandom` 转到 `getrandom 0.2.17`。短读由同一系统源补齐，系统调用后的检查点负责拦住运行中断后的发布。

| 目标 | 绑定 |
| --- | --- |
| Windows x64 MSVC | `BCryptGenRandom` 使用系统首选 RNG。锁定上游在指定 NT 错误时尝试系统 `RtlGenRandom`（`SystemFunction036`），失败则上报。 |
| Linux x64 GNU | Linux 目标依赖固定 `getrandom/linux_disable_fallback`，选择阻塞的 `getrandom(2)`。`sys_fill_exact` 补齐短读并处理 `EINTR`，不可恢复错误直接返回。`ring/dev_urandom_fallback` 在锁定版本合并后仍为源代码未使用的特性。 |
| macOS ARM64 | 上游以最多 256 字节为一块调用 `getentropy(2)`，全部块成功才返回。 |

主仓和基准锁各增加 `xiao-runtime → zeroize =1.9.0` 与 Linux 特性绑定所需的 `xiao-runtime → getrandom =0.2.17` 两条边。两条边均复用原有包，版本、校验和及其余依赖边沿用基线。确定性夹具、故障注入和清理观测由 `#[cfg(test)]` 编译门控。 [清单](../../../../../core/rust/crates/xiao-runtime/Cargo.toml) · [主仓锁](../../../../../core/rust/Cargo.lock) · [基准锁](../../../../../tests/benchmarks/Cargo.lock) · [上游源冻结证据](../entry-20261204-b7-0/README.md)

## 测试矩阵

| 场景 | 断言 |
| --- | --- |
| 类型、能力、长度 | 同时传入错误类型与缺位掩码，先报类型错误。缺位时熵源和入口检查点的 panic 夹具均未调用。入口中断先于长度错误。拒绝 0、65,537 以及负数和整数极值。 |
| 真实源与不透明性 | 用系统源完成 1 和 65,536 字节读取，仅核对长度、固定 Debug 文本及释放行为。 |
| 并发与资源 | 同时阻塞 64 个取熵线程，第 65 个在调用熵源前拒绝，释放后可再读。另填满 256 个秘密槽和 128 MiB 共享保护预算，检查超限、回收和重试。 |
| 熵源与分配故障 | 短读逐段补齐。立即失败、中途失败、零进度和无效写入计数均交付熵错误。命中实际预分配的受控失败，验证熵源未调用。 |
| 中断 | 8,193 字节分 3 片，两片分别短读一次，得到 5 次取熵调用和 14 个检查点。对每个检查点分别注入根取消、根截止和子任务取消。另测取熵失败与取熵后检查点同时观察到中断。 |
| 析构 | 用非零私有夹具验证成功释放、部分填充失败、中断与异常展开时释放前字节清零。检查堆、秘密槽、取熵槽和保护字节归还。 |

用例集中在 `csprng::tests::frozen_contract`。取熵错误与限额错误使用静态诊断，类型与缺能力错误沿用 Runtime 既有诊断参数。测试记录长度、账本和判断结果。 [契约测试](../../../../../core/rust/crates/xiao-runtime/src/csprng/tests.rs)

## 失败与重试

类型、能力和长度错误须修正请求。超限或分配失败在资源可用后可发起新读取。源失败或运行中断时，暂存缓冲和预约随作用域回收，调用方只得到错误。重试重新校验、预约并向系统源取熵。已经进入的系统调用返回后才能执行下一个检查点。清理范围为 Runtime 独占的已初始化缓冲，依赖及平台边界沿用冻结件。

首次普通库构建去除测试夹具分支后，填充闭包的错误类型推断失败。显式标注 `RuntimeError` 后复跑。首轮的工作区和 Clippy 日志保留为 `workspace-first` 和 `clippy-first`。

## 验证证据

本机运行环境为 Windows x64 MSVC、Rust 1.96.0。日志与退出码位于仓库的 `target/b7-3/`。Linux 和 macOS 的检查覆盖目标依赖解析与上游源绑定。

| 检查 | 结果与证据 |
| --- | --- |
| CSPRNG 精确用例 | 开发及发布配置各 1 通过、0 失败、0 忽略，退出 0。见 `exact-csprng-final`、`exact-csprng-release`。 |
| Rust 工作区 | 209 组，1,979 通过、0 失败、82 忽略，退出 0。见 `workspace`、`workspace-summary.json`。 |
| 全目标 Clippy 与 fmt | 均退出 0。见 `clippy`、`fmt`。 |
| docs、layout、UseDocs | 均退出 0。见 `docs`、`layout`、`usedocs`。 |
| 锁与系统源 | 均退出 0。见 `benchmarks-tree`、`windows-entropy-tree`、`linux-entropy-tree`、`macos-entropy-tree`、`source-binding`。 |
| 普通发布库与可见性 | 构建成功。外部 crate 导入私有模块报 `E0603`，静态库扫描未命中 CSPRNG 的 C ABI 和夹具符号。见 `release-lib`、`visibility`、`release-symbols`。 |
| 范围与空白 | 均退出 0。见 `boundary`、`git-diff-check`、`new-files-whitespace`。 |

```powershell
cargo test --locked --manifest-path core/rust/Cargo.toml -p xiao-runtime --lib csprng::tests::frozen_contract -- --exact
cargo test --locked --release --manifest-path core/rust/Cargo.toml -p xiao-runtime --lib csprng::tests::frozen_contract -- --exact
cargo test --locked --manifest-path core/rust/Cargo.toml --workspace --no-fail-fast
cargo clippy --locked --manifest-path core/rust/Cargo.toml --workspace --all-targets -- -D warnings
cargo fmt --manifest-path core/rust/Cargo.toml --all --check
bun run check:docs
bun run check:layout
cmd /c git diff --check
```
