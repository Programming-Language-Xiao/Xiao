# B7-CONTRACT 20D 能力契约修订回执

实施基线为 `45dc43b4`。位 8 的分配来自 B7-0 签收 `fbfa8c68`，授权范围是获取宿主密码学熵。 [20D 能力契约](../../../20d-capability-context.md) · [B7-0 冻结件](../../../20o-b7-0-freeze.md) · [能力提案](../entry-20261204-b7-0/freeze.json)

## 契约与代码差分

| 项目 | 本批结果 |
| --- | --- |
| 能力位 | 位 7 `environment` 为 `0x80`，沿用显式授权。新增位 8 `crypto`（`0x100`），由请求显式授权。位 0–6 继续使用原分配。 |
| 掩码 | 缺省沿用 `0x7f`，已知掩码从 `0xff` 扩到 `0x1ff`。位 9–63 由 `validate_capability_mask` 拒绝。 |
| 检查原语 | `Capability::Crypto.bit()` 返回 `Some(0x100)`，`as_str()` 返回 `crypto`，`missing_from()` 复用单能力位检查。授权不足使用 `X06-RUNTIME-026`。 |
| 请求与归档 | 源码、字节码和归档请求沿用共用校验。归档启动的缺位诊断补报 `crypto`，并在用户事件产生前拒绝。 |
| 版本边界 | Runtime ABI 1.23、生成器 31、`.xar` 容器 1.0、现行索引 1.1。载体升版归 B7-6。B8 的 DNS、TCP 和传输等待沿位 3 `network` 授权。 |

代码变动集中于能力位、归档缺位名称及回归测试。B7 模块接线、intrinsic 声明和标准库登记均留在原有批次。 [能力原语](../../../../../core/rust/crates/xiao-intrinsics/src/lib.rs) · [归档启动校验](../../../../../core/rust/crates/xiao-xar/src/runner.rs)

## 兼容矩阵

比较其余身份相容且请求提供足额授权的 `.xar`。`required_capabilities` 使用索引字段 16 的 `u64` varint。 [20E 归档接线](../../../20e-archive-wiring.md)

| 归档声明 | 修订前读取器（`0xff`） | 本次读取器（`0x1ff`） |
| --- | --- | --- |
| 仅含位 0–7 | 接纳 | 接纳 |
| 含位 8，位 9–63 为零 | `X17-XAR-011` | 接纳 |
| 含位 9–63 中任一位 | `X17-XAR-011` | `X17-XAR-011` |

本地实测使用修改前保留的发布核心和本轮工作区构建的开发核心。夹具由修订前核心构建，声明 `environment | stdout`（`0xa0`）。位 8 与位 9 夹具只更新字段 16 及其 ZIP CRC，沿用同一载荷。两代均执行 `0xa0` 归档。位 8 归档在旧核心报 011，在新核心以 `0xff` 报缺 `crypto` 的 026，以 `0x1ff` 执行成功。位 9 归档在两代均报 011，全部拒绝均退出 2、零用户事件。

## 测试矩阵

| 范围 | 验证内容 |
| --- | --- |
| 能力原语 | `0x7f`、`0xff`、`0x100`、`0x180`、`0x1ff` 接纳，缺省仍为 `0x7f`。`0x200`、`0x3ff` 和位 63 拒绝。核对 `Crypto` 的位、名称及缺位结果。 |
| 驱动与 VM | 显式旧掩码及新增掩码成功执行。带输出标记的真实核心协议请求加位 9 后报 `X11-PROTOCOL-002`、退出 2，响应无 VM 报告且无后续事件帧。源码、`.xiaoc` 和 `.xar` 预检同时核对事件缺席及宿主文件状态。 |
| 归档 | 字段 16 按旧、新掩码往返。位 9 和位 63 的未知声明拒绝。声明 `crypto` 时缺位报 026 并标明能力名，补授权后可用同一夹具启动。 |
| Runtime 回归 | 参数、文件系统及环境入口的未知位负例迁至位 9，核对原有错误身份、检查顺序及调用状态。 |

## 失败与重试

请求位 9 在协议预检时拒绝。移除未知位后可重新发起请求。读到含位 8 的归档时，旧读取器报 011，改用认识位 8 的读取器可继续检查授权。已知位缺失的 026 可在补足所需授权后重试，同一位 8 夹具的两次结果见 `archive-matrix.json`。

归档探针首轮使用带连字符的源码文件名，构建按 `X05-MODULE-002` 拒绝。将夹具移入独立目录并用 `main.xiao` 后重跑，七个用例均达到预期。原始错误见 `archive-fixtures.stderr.log`。

载体精确测试首轮达到外层 180 秒时限。去掉该时限后，用同一开发配置的测试程序复跑，载体用例约 206 秒完成。首轮记录保存在 `exact-tests-first.stderr.log`。

## 验证证据

验证环境为 Windows x64 MSVC、Rust `1.96.0`。下列证据位于仓库的 `target/b7-contract/`。

| 检查 | 结果 | 证据 |
| --- | --- | --- |
| 精确用例 | 16 条逐一命中。每条 1 通过、0 失败、0 忽略，均退出 0。 | `exact-results.json`、`exact-workspace-*.stdout.log` |
| 位 9 请求预检 | 源码、`.xiaoc`、`.xar` 的 `0x222` 请求均报 `X11-PROTOCOL-002`，退出 2，用户事件为零。真实核心进程另验证 `0x220` 请求只收到拒绝响应。 | `carrier-evidence/` 中的 `log-only/*-unknown-bit.json`、`exact-workspace-driver-wire.stdout.log` |
| 新旧归档实测 | 七个用例达到预期，脚本退出 0。 | `archive-matrix.json`、`archive-matrix.stdout.log` |
| Rust 工作区开发配置 | 209 组，1,978 通过、0 失败、82 忽略，退出 0。 | `workspace.stdout.log`、`workspace.stderr.log`、`verification-summary.json` |
| Clippy、fmt、docs、UseDocs、layout | 均退出 0。 | `clippy`、`fmt`、`docs`、`usedocs`、`layout` 日志及退出码 |
| 版本与空白 | ABI、生成器、归档版本、intrinsic 声明、标准库登记与 `Cargo.lock` 对基线无差分。`git diff --check` 退出 0。 | `protected-diff.exit`、`git-diff-check.exit`、`markdown-check.stdout.log` |

```powershell
rustup run 1.96.0 cargo test --locked --manifest-path core/rust/Cargo.toml --workspace --no-fail-fast
rustup run 1.96.0 cargo clippy --locked --manifest-path core/rust/Cargo.toml --workspace --all-targets -- -D warnings
rustup run 1.96.0 cargo fmt --manifest-path core/rust/Cargo.toml --all --check
```
