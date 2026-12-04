# B7-SEC 独立安全复审

2026-12-04，Xiao 独立复审会话。主审未参与 B7-1 至 B7-6B 实现。复审基线为 B7-0 已签收的威胁模型及五模块契约。第三方认证审计、FIPS 和其他合规认证均在本次范围之外。 [冻结契约](../../../20o-b7-0-freeze.md) · [机器契约](../entry-20261204-b7-0/freeze.json) · [中枢签收](../entry-20261204-b7-0/signoff.json)

**签收建议为暂缓发布及升级 registry。** 当前证据下有 **2 项中危**，严重、高危、低危各 0 项。两项中危均待关闭或按冻结流程具名书面接受。三平台、互操作和发布身份的必测证据仍有缺口。 [机器可读结论](review.json)

## 源码、依赖与产物身份

| 项目 | 绑定值 |
| --- | --- |
| 被审提交 | `05cc16c004c851e915f614ced385f37ce214ff60` |
| 被审 tree | `ad8c7d47913cf7061f5a3508056f4362421b5368` |
| 工作区 HEAD | `40dd31558cec3f4b8e33f0e65c4a56bb61e261c3`。在指定提交之后包含 `ff004b07` 的 COFF 系统库链接变更及 `40dd3155` 的换行规则变更。 |
| `core/rust/Cargo.lock` SHA-256 | `bcd99652cad35fd81f02fcab219e4f5268155306a7041421a1d2a5bb0279f625` |
| `tests/benchmarks/Cargo.lock` SHA-256 | `3dae0024138d33444017d08c42ce40380c66f064e0cc6321ae28206b91346d6c` |
| 执行环境 | Windows x64 MSVC，Windows NT 10.0.26200，`rustc 1.96.0 (ac68faa20)`，LLVM 22.1.2。外部 LLVM 工具、Cargo 和探针工具身份见清单。 |
| 发布 Runtime 静态库 SHA-256 | `2510488b5dcddeb0a433301b21a469722b700466f75fa15059bf356d543eedc1` |
| 重建 `xiao-core.exe` SHA-256 | `39a622b3cc199d7b014921fedbf5639e156b0a3421724afd815bf5d785d5da43` |
| 证据来源 | 本机独立归档重建。CI run、job、attempt 待发布方补绑定。 |

从 `05cc16c0` 导出 LF 快照，逐件复算被审文件的 Git blob 与 SHA-256。两份锁与工作区字节一致，机器和文字冻结件均与签收摘要一致。源文件、回执、依赖源码、Runtime 静态库、核心程序、教程映像和日志摘要均列在身份清单。后续若以 `40dd3155` 或更新提交签收，应绑定该候选并复验链接差异。 [原审身份清单](identity-05cc16c0.json) · [HEAD 差异](logs/worktree-head-delta.log) · [COFF 链接差异](logs/worktree-head-linker.diff)

逐操作对照冻结验证顺序、句柄状态、错误和资源边界。阅读 B7-1 至 B7-6B 实施回执，另做精确复跑、发布库探针、依赖检查及 COFF 反汇编。 [B7-1](../entry-20261204-b7-1/README.md) · [B7-2](../entry-20261204-b7-2/README.md) · [B7-3](../entry-20261204-b7-3/README.md) · [B7-4](../entry-20261204-b7-4/README.md) · [B7-5](../entry-20261204-b7-5/README.md) · [B7-6A](../entry-20261204-b7-6a/README.md) · [B7-6B](../entry-20261204-b7-6b/README.md)

## 逐项结论

下文 `runtime` 指 `core/rust/crates/xiao-runtime/src`。位置均在被审提交中。动态证据的范围为标明的本机产物及夹具。

| 审查项 | 结论及证据 |
| --- | --- |
| 类型、长度、能力、检查点 | `runtime/crypto_vm.rs:342` 至 `:365` 校验外层类型和归属，再查能力和借读。复合能力按 clock → crypto 查缺位。`runtime/crypto.rs:55`、`:80` 验证真 `int` 和字节范围。各内核先查长度再扫描元素。`runtime/operation_control.rs:69`、`:98`、`:115` 在入口、每 1,024 项或 4,096 字节、依赖调用和最终交付检查控制。独立 C 探针观察到缺能力的 `csprng.read`、`aead.new_key`、`tls.client`、`tls.feed` 均为零取时、零取熵，并用授权正例验证计数生效。该计数的边界为操作调用期间。 [能力位](../../../../../core/rust/crates/xiao-intrinsics/src/lib.rs#L268) · [C 观测输出](logs/probe-c-abi.stdout.log) |
| 归属、代际、别名 | `runtime/crypto_vm.rs:109`、`:202`、`:246` 共享同一材料并以代际核销。`:284`、`:369` 按进程 PID、线程和请求拒绝失配。`:442` 在中断返回之前撤销登记及释放载荷。`:303` 和 `:264` 在请求清退后使残余别名失活。VM 在 `xiao-vm/src/semantics/exec.rs:431` 清退，原生在 `runtime/abi_env.rs:107` 恢复线程作用域。跨线程 C ABI 实测 `6` / `X06-RUNTIME-010`，销毁后旧别名 `6` / `X06-RUNTIME-025`，重复销毁幂等且新代际继续可用。 [请求测试](logs/exact-release-request_owner_and_generation.stdout.log) · [C 观测输出](logs/probe-c-abi.stdout.log) |
| 类型逃逸 | 类型检查拒绝句柄与动态类型互转，VM 入口拒绝向宿主返回句柄，传输编码拒绝越线程句柄。序列化、容器、全局、闭包、格式化和跨请求边界抽样使用已有用例。C ABI 通用值转换的拒绝与密码专用借读分开，值复制保留同一身份。 [类型转换](../../../../../core/rust/crates/xiao-types/src/conversion.rs#L140) · [VM 出口](../../../../../core/rust/crates/xiao-vm/src/semantics/exec.rs#L435) · [VM 边界](logs/exact-release-vm_handle_type_boundaries.stdout.log) · [C ABI 单测](logs/exact-release-abi_owned_borrowed_and_boundaries.stdout.log) |
| 擦除与预算 | `runtime/csprng/mod.rs:56` 擦除秘密缓冲，`runtime/aead/mod.rs:102`、`:397`、`:409` 擦除密钥状态、暂存和未发布整数槽。`runtime/tls/mod.rs:284`、`:843`、`:856` 和 `runtime/tls/buffer.rs:110`、`:179`、`:198`、`:237` 清退会话、已用队列和待发布数据。`runtime/crypto.rs:29` 用原子 RAII 计 8 MiB 单操作与 128 MiB 进程保护预算。Runtime 拥有的 hash/HMAC 消息暂存存在擦除缺口，见 B7-SEC-002。依赖内部派生副本、栈与寄存器、分配器历史、换页及异常终止的保障边界仍按冻结件。 [共享预算](../../../../../core/rust/crates/xiao-runtime/src/crypto.rs#L29) · [秘密生命周期](../../../20o-b7-0-freeze.md#四csprng-与秘密生命周期) |
| hash 与 HMAC | `runtime/hash/mod.rs:56`、`:87` 约束精确小写 SHA-2 和 65,536 字节，输出为完整摘要或小写 ASCII。`runtime/hmac/mod.rs:57` 至 `:80` 先确认来端标签长度再扫元素和计算，随后分别确认实际长度，只经一次 `subtle::ConstantTimeEq` 转结果。发布 COFF 在调用前检查两边长度，比较循环按公开长度步进，每项加载位置相同，用 `sete` 和累积 `and`，内容差异不改变循环分支。生成物观察限此 Windows 优化产物。 [SHA 入口](logs/exact-release-hash.stdout.log) · [HMAC 入口](logs/exact-release-hmac.stdout.log) · [调用点反汇编](logs/hmac-call-site-disassembly.log) · [比较反汇编](logs/hmac-comparison-disassembly.log) |
| CSPRNG | `runtime/csprng/mod.rs:124`、`:165` 先查能力和长度，共用 64 取熵槽，预分配后分段填满，短读在同一来源补齐，失败和取消经析构擦除。Windows 的 `BCryptGenRandom` 与 `RtlGenRandom` 均属于已签收的系统源。Linux `getrandom 0.2.17` 合并 `linux_disable_fallback`，macOS 锁定实现调用 `getentropy`，后两项是源码与目标特性证据。`ring` 的 `dev_urandom_fallback` 在该版本仅有清单声明。生产路径无固定 seed 或非系统回退。 [CSPRNG 入口](logs/exact-release-csprng.stdout.log) · [Windows 实测](logs/probe-c-abi.stdout.log) · [Linux 特性](logs/tree-runtime-x86_64-unknown-linux-gnu.stdout.log) |
| AEAD | `runtime/aead/mod.rs:256` 至 `:333` 先验模式、长度、元素及 caller 前沿，再按方向配额预约。auto 的 32 位大端计数只增，caller 用 96 位大端全序拒绝重复及回退。预约后失败或中断不回退 nonce、次数或字节。`:348` 至 `:391` 短帧在预约前拒绝，等长篡改统一 `AEAD_AUTH_FAILED`，认证完成前没有部分明文可取得。独立探针确认两次封装 nonce 不同、篡改任一认证部分拒绝、合法原帧可再次认证。业务防重放仍由上层承担。 [AEAD 入口](logs/exact-release-aead.stdout.log) · [独立探针](logs/probe-kernel.stdout.log) |
| TLS 认证与协议 | `runtime/tls/config.rs:25`、`:59` 校验 DNS/ALPN，`:100`、`:127`、`:132` 固定 ring、三套件、X25519/secp256r1、Mozilla 根和 TLS 1.3。默认证书验证器校验链、期限、用途和 DNS SAN。恢复、0-RTT、客户端证书、密钥日志及秘密提取关闭。`runtime/tls/mod.rs:228` 在明文进入应用队列前确认握手及 ALPN。独立探针验证生产拒绝本地测试 CA 和仅 TLS 1.2 的对端，另以同版 WebPKI 与测试根独立区分错误 SAN 和过期。已提交 TLS 精确用例使用单测信任夹具单独复跑这两个失败原因。完整核心的构建特性和上游证书追踪点见 B7-SEC-001。 [TLS 入口](logs/exact-release-tls.stdout.log) · [独立探针](logs/probe-kernel.stdout.log) |
| TLS 资源与终态 | `runtime/tls/mod.rs:31` 起定义 16 KiB 片段、128 KiB 队列、每向 256 KiB 握手、每向 16 MiB 线上额度和每会话 2 MiB 预约；`:309`、`:330` 用绝对单调期限并优先交付根中断。`:537`、`:607`、`:699` 依序控制背压、队列合并及发布，`:747` 只接纳有认证关闭通知且记录完整的 EOF。测试复跑覆盖失败和取消清退、背压重试、认证前禁读以及峰值的一项本地夹具。真实压力与依赖峰值仍待补测。 [TLS 入口](logs/exact-release-tls.stdout.log) · [原生队列与期限](logs/exact-release-abi_tls_queue_and_deadline.stdout.log) |
| C ABI 输出及脱敏 | `runtime/abi_crypto.rs:91`、`:124` 校验指针、重叠、类型及旧输出，`:130` 取请求授权交集，`:154` 只在成功后替换。`:34` 和 `runtime/crypto_vm.rs:700` 在状态提交前预留结果盒和容器。`runtime/abi.rs:359` 及 `runtime/abi_data.rs:176` 映射状态和错误。C 探针确认 `0/1/2/3/6` 及取消 `8`，失败保留旧槽，取消时销毁先发生。`runtime/tls/mod.rs:73` 用闭合类别吸收底层结构，其他内核仅给稳定码和静态诊断。依赖日志通路单列 B7-SEC-001。 [C ABI 声明](../../../../../core/rust/crates/xiao-runtime-abi/src/native_crypto.rs#L8) · [C 状态](logs/probe-c-abi.stdout.log) · [取消状态](logs/probe-c-fixed-cancel.stdout.log) · [分配可重试](logs/exact-release-abi_output_allocation_can_retry.stdout.log) |
| LLVM、归档、预检 | `xiao-codegen-llvm/src/dynamic/cmath.rs:49` 按绑定签名降低并复用借读槽，`src/artifact.rs:1447` 由实际密码调用推导原生掩码。`src/native_metadata.rs:185`、`:235`、`:277` 校验元数据格式、ABI、生成器与授权。`xiao-xar/src/runner.rs:530`、`:564` 在执行前检查归档授权，`xiao-driver/src/protocol/run.rs:314` 检查字节码密码依赖指纹。精确用例验证归档和受控原生缺位 026、退出 2、零用户事件。两代便携产物复跑 28 格，同代成功，混代 `.xiaoc` 为 001、`.xar` 为 007，均零用户事件。原生元数据的旧 ABI 拒绝由精确入口覆盖。 [受控原生](logs/exact-release-native_product_preflight_and_metadata.stdout.log) · [归档掩码](logs/exact-release-archive_required_capabilities.stdout.log) · [两代回放](logs/carrier-matrix.json) |

## 最终锁、特性与许可证

- 两份最终锁用 `cargo-audit 0.23.0`、RustSec `7a3b44c6877a878e00632e8177af5636e07403ee` 扫描。远端 HEAD 与冻结快照一致，扫描器和库压缩包摘要复算一致。工作区与基准锁分别含 102、100 项（含本地包），均为 0 条公告及 0 条警告。另查两份锁合计 80 个去重 registry 版本的在线 sparse index，逐项命中确切版本与校验和，0 个 yanked。 [工作区 RustSec](logs/rustsec-final-workspace.stdout.log) · [基准 RustSec](logs/rustsec-final-benchmarks.stdout.log) · [在线索引结果](logs/supply.json)
- 八个主要密码依赖及版本为 `ring 0.17.14`、`subtle 2.6.1`、`getrandom 0.2.17`、`rustls 0.23.48`、`rustls-webpki 0.103.17`、`rustls-pki-types 1.15.1`、`webpki-roots 1.0.12`、`zeroize 1.9.2`。包摘要依双锁核验。B7-0 候选为 `rustls-pki-types 1.16.0`，产品锁沿用 `1.15.1`，最终扫描按 `1.15.1`。Mozilla 根源码摘要是 `450571c348b121e61b516aaaaf3f3754354faabaf67f24b6bb3f18ca007b360b`，与签收候选一致。 [候选身份](../entry-20261204-b7-0/candidates.json) · [产品依赖清单](logs/supply.json)
- 逐包读取锁校验后的 `.crate` 归档清单并计算原文许可摘要。`ring` 为 Apache-2.0 AND ISC，`subtle` 为 BSD-3-Clause，`rustls` 为 Apache-2.0 OR ISC OR MIT，`rustls-webpki` 为 ISC，`webpki-roots` 为 CDLA-Permissive-2.0。`getrandom`、`rustls-pki-types`、`zeroize` 为 MIT/Apache-2.0 双许可。其余传递依赖及各原文路径见清单。 [最终许可清单](logs/supply.json) · [冻结候选许可原文](../entry-20261204-b7-0/probe/licenses.zip)
- 三目标普通构建的 `cargo tree --frozen -e no-dev` 分别覆盖独立 Runtime、整核、全工作区及基准。锁内未进入这些图的项另列，主要为 WASI 和非目标 Windows 架构 crate，另含未选中的 `aho-corasick`。未发现 B7 闭包引入 AWS-LC、OpenSSL provider 或 RustCrypto 对照实现。`xiao-package → ureq → rustls` 的特性合并进入整核、工作区及基准，独立 Runtime 发布库只有 `ring,std`。 [完整目标清单](logs/supply.json) · [整核 rustls 反向特性图](logs/tree-core-rustls-inverse.stdout.log)

## 发现与处置

| 编号和级别 | 位置、可达条件与影响 | 最小核对入口 | 建议责任及处置 |
| --- | --- | --- | --- |
| **B7-SEC-001 中危** | `core/rust/crates/xiao-package/Cargo.toml:27` 的 `ureq` 合并 `rustls` 的 `tls12`、`logging`，违反冻结的关闭 TLS 1.2 构建特性。`rustls-0.23.48/src/client/tls13.rs:1178` 在证书验证前有证书链追踪点。独立探针链接整核实际依赖，安装仅计数的 trace 记录器，实测不受信链的失败流程触达该点，立即丢弃格式化参数。普通 CLI 复跑未观察到证书输出，B7 客户端拒绝仅 TLS 1.2 的对端。 | 合并链路用 `cargo +1.96.0 tree --frozen --manifest-path core/rust/Cargo.toml -p xiao-driver --target x86_64-pc-windows-msvc -e features,no-dev -i rustls`，动态入口见下方 `dynamic.py`。 [特性原始输出](logs/tree-core-rustls-inverse.stdout.log) · [整核特性探针](logs/probe-kernel-merged.stdout.log) | 建议 `xiaoCZX` 负责 Runtime 和包管理器发布构建的特性约束，消除 B7 产物的特性合并，复验脱敏及 TLS 1.2 拒绝。若书面接受，应在 B7-7 申请转 verified 前说明适用产物、记录器条件、理由和整改限期。 |
| **B7-SEC-002 中危** | `runtime/hash/mod.rs:69` 至 `:83` 与 `runtime/hmac/mod.rs:28`、`:70`、`:130` 把用户消息复制入 Runtime 拥有的普通 `Vec<u8>`。四个入口的正常路径在释放前均保留 8,179 个合成夹具字节，复制期间中断保留 1,024 个。依赖返回错误也沿同一普通析构路径。此缺口涉及冻结的自有临时明文擦除。密钥输入仍为借读。 | 静态检查用 `rg -n 'copy_bytes|reserve|zeroize|Zeroizing' core/rust/crates/xiao-runtime/src/hash/mod.rs core/rust/crates/xiao-runtime/src/hmac/mod.rs`，动态入口见下方 `dynamic.py`。 [释放前计数](logs/probe-kernel.stdout.log) · [hash](../../../../../core/rust/crates/xiao-runtime/src/hash/mod.rs#L69) · [HMAC](../../../../../core/rust/crates/xiao-runtime/src/hmac/mod.rs#L130) | 建议 `xiaoCZX` 负责将两处消息暂存接入与 AEAD/TLS 同等的擦除生命周期，复验正常、部分拷贝、后端失败和取消。若书面接受，应在 B7-7 申请转 verified 前说明适用数据、理由和整改限期。 |

`xiaoCZX` 是被审实现提交的作者，也是本报告建议的整改责任人。调度中枢须确认本人接单并登记具名发布责任人。两项发现目前均为开放，尚无书面接受记录。严重、高危必须修复并独立复验。 [冻结分级与发布条件](../../../20o-b7-0-freeze.md#九向量与独立审阅)

## 执行证据

- 41 条精确执行最终均命中并通过，覆盖五内核的开发与发布配置，运行时句柄及 C ABI、VM 范例和语言边界，以及归档、原生元数据、五份教程的两种导入和原生 O0/O3。首轮部分过滤器未命中真实模块路径。四条 VM 教程因共用证据目录产生 Windows 文件重名。复跑修正过滤器并按测试入口分目录。同一提交和同一锁用于两轮。 [最终精确用例及命令](logs/replay.json) · [首轮记录](logs/initial-replay.json)
- 独立 Windows C 探针直接链接发布库，对系统取时、取熵调用计数。Rust 探针分别链接独立 Runtime 和整核实际使用的 rlib，用 B7-5 公开夹具做进程内 TLS 对端。日志记录状态、退出码、类别、计数和摘要。初次 C 链接需显式补入 MSVC 系统库，Rust 独立链接与 Cargo 构建错开后完成。 [探针入口](probes/dynamic.py) · [独立探针索引](logs/dynamic.json)
- 兼容回放配对已有 B7-6A 代际 31 基线以及本次重建的代际 32 核心，旧核心摘要与既有回执一致。28 格便携矩阵覆盖冷写、热命中、删源回放。另跑 4 格原生元数据校验，同代成功、混代为 007 并退出 2，新原生 TLS 映像的必需掩码为 `0x102`。 [两代便携回放](logs/carrier-matrix.json) · [便携矩阵原始结果](logs/carrier-matrix-raw.zip) · [两代原生校验](logs/native-compatibility.json)

在仓库根目录复跑主要证据时可用以下命令。先备好 MSVC x64、冻结缓存和对应外部 LLVM 工具。`target/b7-0/sources` 下为已校验的审计工具及公告快照。

```powershell
$entry = 'docs/DevDocs/assets/20o-b7/entry-20261204-b7-sec'
$snapshot = 'target/b7-sec/s-lf'
New-Item -ItemType Directory -Force $snapshot | Out-Null
cmd /c git -c core.autocrlf=false -c core.eol=lf archive --format=tar --output=target/b7-sec/05cc16c0-lf.tar 05cc16c0
tar -xf target/b7-sec/05cc16c0-lf.tar -C $snapshot
python -B "$entry/probes/replay_snapshot.py" $snapshot --dev-kernels
$logPath = (Resolve-Path "$entry/logs").Path
Push-Location $snapshot
cargo +1.96.0 build --release --frozen --manifest-path core/rust/Cargo.toml -p xiao-driver --bin xiao-core --message-format=json-render-diagnostics 1> "$logPath/core-build.stdout.log" 2> "$logPath/core-build.stderr.log"
Pop-Location
python -B "$entry/probes/dynamic.py" $snapshot
python -B "$entry/probes/coff_hmac.py" $snapshot
python -B "$entry/probes/supply.py" $snapshot target/b7-0/sources/cargo-audit.exe target/b7-0/sources/rustsec.tar.gz
python -B "$entry/probes/identity.py" $snapshot
```

## 未覆盖与签收条件

- Linux GNU x64 与 macOS ARM64 的 VM、原生 O0/O3、系统熵实调、Linux fork 实跑、三平台性能和压力、两种平台的目标生成物检查仍待补。Windows 的长证书私有夹具通过只覆盖单项峰值；128 MiB 总预算多请求压力、完整证书最坏工况及不可抢占段实测仍待补。
- 真实 Mozilla 链正例、OpenSSL 4.0.4 双端互操作、RFC 8448 固定交互回放、记录和证书模糊测试均未在本次产品复审完成。TLS 公开负例使用本地链，错误主机名和过期的原因区分来自冻结的单测信任配置与独立 WebPKI 夹具。
- 微架构侧信道、物理攻击、宿主或内核失陷、同权限内存窃取、换页和异常退出残留、透明快照回滚均属于冻结模型的覆盖边界。根 CA 误签与无实时撤销是冻结保留风险。
- 发布前需按 B7-0 绑定实际候选的提交、双锁、特性、三平台产物和 CI 证据，补齐必测项并对依赖再扫。正式签收由调度中枢登记的发布责任人完成。 [冻结发布条件](../../../20o-b7-0-freeze.md#九向量与独立审阅)

## B7-REVIEW-DELTA 差异复审

2026-12-05，小雪（Codex）独立复审 `05cc16c0..8ca9d195`，未参与 B7 实现与修复。以上为原审历史记录，原身份清单按原字节归档。差异复跑从 `8ca9d195` 的 Git 归档重建，绑定候选 tree、双锁、九个差异文件、Windows x64 MSVC 和 Rust 1.96.0。两份锁与原审一致，B7-0 机器及文字契约的摘要均与签收一致。本机复跑时间和产物摘要见新清单。 [原审身份](identity-05cc16c0.json) · [差异身份](identity.json) · [机器可读裁定](review.json)

### B7-SEC-002 已关闭（CLOSED）

四个入口先完成长度和元素验证，一次预留消息暂存及各自的第二块缓冲，通过分配后检查点再复制。`SensitiveBytes` 从第一次申请成功起持有暂存。容量覆盖完整消息，复制中断时向量长度保留已写入边界。`Drop` 先对该区间执行 `zeroize`，随后由字段析构归还分配。 [封装与析构](../../../../../core/rust/crates/xiao-runtime/src/crypto.rs#L62) · [冻结秘密生命周期](../../../20o-b7-0-freeze.md#四csprng-与秘密生命周期)

| 入口 | 成功 | 分配失败 | 后端异常 | 复制中断 |
| --- | --- | --- | --- | --- |
| `hash.digest` | 交付完整整数摘要，暂存全擦除 | 消息申请失败无暂存，摘要槽申请失败回收空暂存 | 摘要调用异常映射为 `CRYPTO_INTERNAL`，擦除完整暂存 | 原中断返回，擦除已写入前缀 |
| `hash.hex_digest` | 交付小写十六进制，暂存全擦除 | 消息申请失败无暂存，十六进制缓冲申请失败回收空暂存 | 走同一摘要异常边界，擦除完整暂存 | 原中断返回，擦除已写入前缀 |
| `hmac.sign` | 交付完整标签，暂存全擦除 | 消息申请失败无暂存，标签槽申请失败回收空暂存 | 标签计算异常映射为 `CRYPTO_INTERNAL`，擦除完整暂存 | 原中断返回，擦除已写入前缀 |
| `hmac.verify` | 两侧标签长度核验后作一次常量时间比较，交付布尔值并擦除暂存 | 消息申请失败无暂存，接收标签缓冲申请失败回收空暂存 | 标签计算异常映射为 `CRYPTO_INTERNAL`，擦除完整暂存 | 复制消息时擦除已写入前缀，复制标签时擦除完整消息 |

两处申请失败均保留原分配错误。后端检查点保留原中断通道。HMAC 密钥由后端借读。冻结件对依赖内部副本、栈、寄存器、分配器历史、换页及异常终止的保障边界适用。 [hash 执行](../../../../../core/rust/crates/xiao-runtime/src/hash/mod.rs#L49) · [HMAC 验证](../../../../../core/rust/crates/xiao-runtime/src/hmac/mod.rs#L53) · [HMAC 申请与后端](../../../../../core/rust/crates/xiao-runtime/src/hmac/mod.rs#L122)

- 开发和发布配置各精确运行 `crypto::tests::message_scratch_zeroized` 以及 hash、HMAC、AEAD、CSPRNG、TLS 的 `frozen_contract`，共 12 条通过。擦除回归以 2,049 个合成字节逐入口观测归还分配前的擦除，覆盖两处申请失败、可展开的后端异常及全部检查点。复制中断分别确认 1,024、2,048 字节清零，操作退出后堆存活字节及保护预约归零。 [回归源码](../../../../../core/rust/crates/xiao-runtime/src/crypto_tests.rs#L36) · [命令、退出码及原始输出](logs/delta/exact-replay.json)
- 独立探针连接同一快照的发布 Runtime，通过公开 `CryptoRequest` 在 `hash.digest` 首批复制后返回根取消。分配器归还前读取已初始化的探针夹具，匹配一次分配，观测到 1,024 个已写入字节全部为零，未写入的 2,049 字节保留标记，进程退出 0。 [探针源码](probes/delta/hash_copy_cancel.rs) · [编译、链接与运行输出](logs/delta/hash-copy-cancel.json)
- AEAD 的密钥与操作暂存共用提取后的封装。密钥填充、帧布局、AD 切片和复制检查点与基线一致。创建依次检查模式参数类型、能力、入口检查点与模式值，再预约并分配，随后取熵。封装检查存活、模式与 nonce 长度、数据长度与元素、nonce 前沿或计数上界及用量，随后分配、预留结果并复制。nonce 与用量在后端调用前提交，后端失败及此后中断仍消耗预约。解封检查存活、长度及元素后拒绝短帧，再计算用量。后端认证失败返回统一认证错误，未交付整数槽仍由 `PendingOutput` 擦除。精确契约复跑覆盖 RFC 向量、错误顺序、nonce 两种模式、失败与中断。 [AEAD 内核](../../../../../core/rust/crates/xiao-runtime/src/aead/mod.rs#L180) · [AEAD 契约用例](../../../../../core/rust/crates/xiao-runtime/src/aead/tests.rs#L54) · [修复回执](../entry-20261204-b7-fix-sec/README.md)

### B7-SEC-001 残余风险已书面接受（ACCEPTED）

依据 B7-REVIEW-DELTA 批次书面指令，登记接受日期为 2026-12-05，接受人为星崽（产品负责人）与调度中枢。接受范围为 `8ca9d195` 的 B7 客户端和当前整核产品默认入口。 [书面接受记录](review.json)

B7 客户端只协商 TLS 1.3。原整核特性探针实测仅 TLS 1.2 对端被拒绝。候选的 TLS 冻结用例在本机重跑中再次拒绝该对端。候选整核的反向特性图确认 `tls12` 与 `logging` 来自 `xiao-package` 的 `ureq` 依赖。当前产品入口不初始化 Rust 全局 logger。 [客户端配置](../../../../../core/rust/crates/xiao-runtime/src/tls/config.rs#L145) · [整核特性探针](logs/probe-kernel-merged.stdout.log) · [候选特性及记录器核对](logs/delta/tls-features.json) · [候选 TLS 复跑](logs/delta/exact-replay.json)

整核仍编入 TLS 1.2 路径。宿主安装并放行该追踪条目的 trace logger 时，依赖可在证书验证前记录对端证书链。发生以下任一变化须复验接受边界。

- `ureq` 或日志策略变化。
- 产品引入 logger。
- 上游发布 `rustls` 安全公告。

### 三次提交的差异结论

| 提交 | 核对结果 |
| --- | --- |
| `ff004b07` | 变动限于链接 Runtime 静态库时，COFF 统一附加 `bcrypt.lib`、`advapi32.lib`。参数补齐解决基础 CGU 也可能带入的系统符号引用。能力选择、Runtime 导出和密码调用路径沿用原逻辑。 [COFF 链接分支](../../../../../core/rust/crates/xiao-codegen-llvm/src/toolchain.rs#L591) |
| `40dd3155` | 仅在 `.gitattributes` 为五份教程页与兼容夹具声明 `text eol=lf`。 [换行属性](../../../../../.gitattributes#L26) |
| `8ca9d195` | 变动限于缓冲擦除、对应测试观测与修复回执。API、密码后端、依赖锁和冻结契约与基线一致。 [候选差异清单](identity.json) |

三次提交的差异中未发现新增严重或高危问题。SEC-001 的接受与 SEC-002 的关闭仅对清单绑定的候选及证据范围有效。 [机器可读结论](review.json)

### B7-7 收口裁定

可以进入 B7-7 补证。正式收口、发布及 registry 转 `verified` 仍暂缓，待冻结必测和发布签收完成。 [冻结发布门禁](../../../20o-b7-0-freeze.md#九向量与独立审阅) · [B7-7 计划](../../../20o-b7-security-plan.md#b7-7安全审阅测试与收口)

- Linux x64 GNU 与 macOS ARM64 的产品 VM、原生 O0/O3、系统熵实调和目标生成物，Linux fork 实跑，以及三平台载体、根取消与期限竞争的证据待补。
- 三平台性能与压力、128 MiB 多请求总预算、证书最坏工况和不可抢占段待实测。
- 真实 Mozilla 链正例、OpenSSL 4.0.4 互操作、RFC 8448 固定交互回放，以及字节边界、nonce 状态机、TLS 记录与证书的有界模糊测试待补。
- 三平台实际发布候选与 CI run/job/attempt、教程和工程门禁待绑定。本候选 HMAC 比较的生成物复核及最终双锁公告复扫待补。本次产物只用于本地差异复跑与探针。 [差异身份](identity.json)
- 调度中枢须按 B7-0 登记具名发布责任人并完成签收。SEC-001 的整改责任人认领、补救计划和期限仍待记录。

原审列出的微架构、平台残留及信任模型边界仍适用。 [原审覆盖边界](#未覆盖与签收条件)
