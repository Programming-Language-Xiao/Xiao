# B7-6B LLVM、C ABI、归档与原生教程

实施基线为 `fb90e14f`。适用 Runtime ABI 1.24（65560）、生成器 32、归档索引 1.1、标准库接口和 TAC 字节码 ABI 1。登记与教程状态为 `planned`，独立安全审阅待执行。 [冻结契约](../../../20o-b7-0-freeze.md) · [机器契约](../entry-20261204-b7-0/freeze.json) · [B7-6A](../entry-20261204-b7-6a/README.md) · [B6C](../../20o-b6/entry-20261203-b6c/README.md)

## 降低与 C ABI

LLVM 按声明绑定位置和命名实参，按源码顺序求值，再用稳定符号静态调用。借读槽保留引用直到调用返回，状态出边回收临时槽。长度表达式复用原生可迭代值入口，长度未知数组的单段常量下标赋值复用原生下标入口。两条接线供冻结教程使用。 [原生降低](../../../../../core/rust/crates/xiao-codegen-llvm/src/dynamic/cmath.rs) · [类型、IR 与 TAC](../../../../../core/rust/crates/xiao-driver/tests/20o_b7_carrier.rs)

`Secret`、`AeadKey`、`TlsSession` 的 TAC 标签为 25、26、27，16 字节 C 值槽标签为 24、25、26。每项参数为 `const XiaoValue *`，最后追加已初始化且独立的 `XiaoValue *out` 和 `uint64_t capabilities`，返回 `int32_t`。`none` 入口成功时写回空值。按槽类型、归属、能力、检查点及内核校验的顺序接纳调用。原生请求掩码是启动授权与实参掩码的交集。 [C 声明](../../../../../core/rust/crates/xiao-runtime-abi/src/native_crypto.rs) · [运行时适配](../../../../../core/rust/crates/xiao-runtime/src/abi_crypto.rs)

| 编号 | C ABI 符号 | 参数与结果 | 能力 |
| ---: | --- | --- | --- |
| 138 | `xiao_runtime_hash_digest` | `algorithm str, data int[] → int[]` | — |
| 139 | `xiao_runtime_hash_hex_digest` | `algorithm str, data int[] → str` | — |
| 140 | `xiao_runtime_hmac_sign` | `algorithm str, key Secret, data int[] → int[]` | — |
| 141 | `xiao_runtime_hmac_verify` | `algorithm str, key Secret, data int[], tag int[] → bool` | — |
| 142 | `xiao_runtime_csprng_read` | `count int → Secret` | `crypto` |
| 143 | `xiao_runtime_csprng_size` | `secret Secret → int` | — |
| 144 | `xiao_runtime_csprng_destroy` | `secret Secret → none` | — |
| 145 | `xiao_runtime_aead_new_key` | `mode str → AeadKey` | `crypto` |
| 146 | `xiao_runtime_aead_seal` | `key AeadKey, plaintext int[], ad int[] → int[]` | — |
| 147 | `xiao_runtime_aead_seal_with_nonce` | `key AeadKey, nonce int[], plaintext int[], ad int[] → int[]` | — |
| 148 | `xiao_runtime_aead_open` | `key AeadKey, frame int[], ad int[] → int[]` | — |
| 149 | `xiao_runtime_aead_destroy` | `key AeadKey → none` | — |
| 150 | `xiao_runtime_tls_client` | `server_name str, alpn str, timeout_ms int → TlsSession` | `clock` → `crypto` |
| 151 | `xiao_runtime_tls_feed` | `session TlsSession, wire int[] → str` | `clock` → `crypto` |
| 152 | `xiao_runtime_tls_take_output` | `session TlsSession, max_bytes int → int[]` | `clock` |
| 153 | `xiao_runtime_tls_write` | `session TlsSession, data int[] → int` | `clock` |
| 154 | `xiao_runtime_tls_read` | `session TlsSession, max_bytes int → int[]` | `clock` |
| 155 | `xiao_runtime_tls_eof` | `session TlsSession → none` | `clock` |
| 156 | `xiao_runtime_tls_finish` | `session TlsSession → none` | `clock` |
| 157 | `xiao_runtime_tls_remaining_ms` | `session TlsSession → int` | `clock` |
| 158 | `xiao_runtime_tls_state` | `session TlsSession → str` | — |
| 159 | `xiao_runtime_tls_destroy` | `session TlsSession → none` | — |

| 状态 | C 探针路径 |
| ---: | --- |
| 0 | 公开值与三种句柄的成功交付，合法别名重复销毁 |
| 1 | 空输入指针 |
| 2 | 输出与输入重叠 |
| 3 | 标签对应的句柄无效 |
| 6 | 动态类型错、能力缺位、资源失活、认证失败、会话阶段拒绝 |
| 8 | 运行级取消，销毁先作废，原输出槽值保留，进程退出 2 |

合法别名共享同一材料和代际。原生和 VM 复用请求句柄表。C ABI 的结果盒子在内核提交点之前预留，分配失败保持旧输出，AEAD 可用同一尚未预约的 nonce 重试，TLS 可再次取得尚未取走的记录。跨线程或异请求返回 `X06-RUNTIME-010`，销毁后的使用返回 `X06-RUNTIME-025`。释放或请求清退擦除 Runtime 拥有的材料。 [C 探针](probe.c) · [故障注入](../../../../../core/rust/crates/xiao-runtime/src/abi_crypto_tests.rs)

## 归档、元数据与兼容

归档从可达 intrinsic 闭包推导必需掩码。SHA-2 和 HMAC 自身不取熵，教程中 HMAC 的 `crypto` 来自 `csprng.read`。AEAD 生成密钥用 `crypto`，TLS 启动与 feed 用 `clock | crypto`。原生元数据根据可达的密码 C 调用登记两位。缺位时，归档执行入口和受控原生入口预检返回 `X06-RUNTIME-026`、退出 2、零用户事件。原生先报缺 clock，再报缺 crypto。源码和独立 VM 字节码继续在调用点按既有 VM 契约处理缺位。 [归档与原生预检测试](../../../../../core/rust/crates/xiao-driver/tests/20o_b7_carrier.rs)

原生元数据沿用固定长度头，在偏移 10 的两个字节记录必需能力，旧记录为零。带密码能力的记录要求 ABI 下界至少为 1.24 并使用生成器 32 或更新；本批实际产物固定区间为 `[65560,65560]`。代码生成指纹包含目标、优化、ABI、生成器、可达符号所处的 LLVM 文本及运行组件。工具链指纹另绑定发布 Runtime 和工具版本。便携产物沿用规范模块 IR 摘要、intrinsics 摘要和接口版本，B7 对象追加 Rust 锁与 Runtime 依赖清单身份。锁中的 crate 校验和绑定固定根包。 [元数据](../../../../../core/rust/crates/xiao-codegen-llvm/src/native_metadata.rs) · [便携依赖](../../../../../core/rust/crates/xiao-driver/src/data_dependencies.rs)

| 生产 → 消费 | `.xiaoc` | `.xar` | Windows 原生 `verify` |
| --- | --- | --- | --- |
| 31 → 31 | 退出 0 | 退出 0 | 退出 0 |
| 32 → 32 | 退出 0 | 退出 0 | 退出 0 |
| 31 → 32 | `X11-XIAOC-001` | `X17-XAR-007` | `X17-XAR-007` |
| 32 → 31 | `X11-XIAOC-001` | `X17-XAR-007` | `X17-XAR-007` |

使用 B7-6A 脚本复跑 28 次，两代对共享旧源的冷写、热命中和移源后回放与此前结论一致。另用五模块和两种拼写构建 10 份归档，逐份对账热命中、掩码和删源回放。跨代预检退出 2、零用户事件。历史夹具以 `previous.*` 保持原字节。 [兼容夹具](../../../../../tests/fixtures/compatibility/b7/README.md) · [回放脚本](../entry-20261204-b7-6a/replay-matrix.py)

## 教程、组件与产物

正式页保留冻结 `xiao` 与 `text` 围栏的 UTF-8/LF 字节，并以 `b7-source`、`b7-stdout` 标记。双导入共 10 次 VM、20 次受控原生 O0/O3。每次原生执行核对 stdout、空 stderr 和退出 0。Windows 映像均为 COFF `Complete`，同次链接 map 绑定映像摘要。工作区 `target/b7-6b/products` 保存 LLVM、映像、map、运行字节和归档原件。 [教程索引](../../../../UseDocs/library/README.md#b7-密码与-tls) · [教程入口](../../../../../core/rust/crates/xiao-driver/tests/20o_b7_tutorial.rs) · [三平台调用器](../../../../../tools/gates/b7-tutorials.py) · [Windows 原件清单](windows-artifacts.json)

发布静态库的 ABI 导出由 257 增至 279。新增 22 个符号归属 `crypto`。逐个独立链接都保留强释放。B6 正则额外保留弱释放，JSON/TOML 的 `parse_bytes` 与 B7 值槽仅保留强释放。产品的通用值复制引用 `weak`。20 份映像都登记 `crypto`、`env`、`rc`、`value`、`weak`，其中 12 份还登记 `containers`。PE 导出表为空，动态导入均为系统库。Windows 系统熵链接使用 `bcrypt.lib` 和 `advapi32.lib`。 [符号审计脚本](audit-coff.py)

## TLS 队列与期限的证据边界

| 场景 | 本批证据 |
| --- | --- |
| 客户端启动、阶段查询、移交待发握手字节 | 发布 C 探针和两种导入的 Windows 原生教程 |
| 空 feed、待发排空、握手中 read/write/finish 拒绝、截断 EOF | 发布 C 探针 |
| C 结果分配失败、待发队列保留、绝对期限、终态和销毁 | 原生 C ABI 单测使用受控时钟和分配故障，TLS provider 和信任根沿产品配置 |
| 已认证明文队列、背压、证书与分片场景 | 共享 TLS 内核私有单测，覆盖测试对端和固定时钟 |
| Linux GNU x64、macOS ARM64 | 精确入口可调用，产品原生运行待 B7-7 实测 |

## 失败与重试

| 首轮现象 | 修正与复验 |
| --- | --- |
| Windows clang 链接返回 1120 | 按 COFF 组件接上两个系统库，教程与单符号链接复验 |
| C 探针将 bool 读作 64 位，控制握手使用了短标记和错误环境变量名 | 只读取布尔载荷字节，使用 32 个十六进制字符的握手文本和正式环境变量，普通调用及状态 8 复验 |
| 单测引用了错误的故障注入模块，结构失败后漏清挂起槽 | 改用既有测试模块，按 ABI 规定在下一次错误前清除挂起状态 |
| 文档覆盖率发现一个新增转导出缺说明 | 补齐 Rustdoc 并复跑公共门禁 |

## 维护回归入口

用 `cargo build --release --locked --manifest-path core/rust/Cargo.toml -p xiao-runtime --message-format=json-render-diagnostics` 保存发布 Runtime 构建日志。向 `tools/gates/b7-tutorials.py` 传入该日志、目标三元组和证据目录，环境中提供 `XIAO_RUNTIME_LIBRARY`、`XIAO_CLANG`、`XIAO_LLVM_AS`、`XIAO_LLC`。脚本按宿主架构和日志确认 Runtime 身份，再逐个执行精确入口，保存标准输出、标准错误和产物记录。其他载体与 ABI 精确入口见验收清单。 [维护脚本](../../../../../tools/gates/b7-tutorials.py)

## Windows 本机验收

| 检查 | 结果 |
| --- | --- |
| 16 条新增精确入口 | 每条 1 通过、0 失败、0 忽略 |
| Rust workspace 发布测试 | 212 组，2,007 通过、0 失败、88 忽略。五条原生教程及一条受控原生预检另行精确执行 |
| Clippy、fmt、docs、UseDocs、layout、Git 空白检查 | 全部退出 0 |
| 文档覆盖率 | 全仓 14,071/15,559（90.44%），公共 API 6,517/6,517（100.00%） |
| C 探针 | 普通执行退出 0，进程内取消返回 ABI 8、进程退出 2 |
| 发布 Runtime | `x86_64-pc-windows-msvc`，rustc 1.96.0、LLVM 22.1.2，静态库 SHA-256 `5cf025d3e3cdfc6ff406ef0f76f514dd71447984f0b5c2840ec5363af5837c37` |

验收清单绑定原始输出、退出码、便携产物、C 探针和首轮失败日志。Windows 映像清单记录每件产物的路径、字节数、摘要及目标验证结果。已复制发布库和核心至工区 `target/b7-6b/release`。本机根包源码与冻结摘要逐字一致。 [验收清单](validation.json) · [Windows 映像清单](windows-artifacts.json)
