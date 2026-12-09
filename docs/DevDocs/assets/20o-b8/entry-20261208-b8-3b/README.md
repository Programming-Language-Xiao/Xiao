# B8-3B HTTP 原生载体回执

实施基线为 `04ddb8a8`。Runtime ABI 为 1.25（65561），LLVM 生成器为 33，TAC ABI 和标准库接口为 1。便携容器为 1.0，归档索引为 1.1。HTTP 登记沿 B8-3A 状态，维护门禁由 B8-4 接入 CI。 [冻结契约](../../../20o-b8-0-freeze.md) · [B8-3A 回执](../entry-20261208-b8-3a/README.md) · [B7-6B 原生范式](../../20o-b7/entry-20261204-b7-6b/README.md)

## LLVM 与 C ABI

LLVM 从冻结声明取得符号及形参顺序。实参先按源码顺序求值，再按位置与名称绑定到借读槽。状态 0 移交独立拥有结果，状态 6 和 8 在归还临时槽后进入共同的错误与 `finally` 路径。四类值可经本地槽及静态签名传递。原生语句安全点观察已交付服务端交换的期限，HTTP 宿主等待沿同一 B3 根控制和子任务取消通道。 [降低](../../../../../core/rust/crates/xiao-codegen-llvm/src/dynamic/cmath.rs) · [原生控制](../../../../../core/rust/crates/xiao-runtime/src/abi_env.rs)

| TAC 标签 | C ABI 标签 | 句柄 |
| ---: | ---: | --- |
| 28 | 27 | HttpClient |
| 29 | 28 | HttpResponse |
| 30 | 29 | HttpServer |
| 31 | 30 | HttpRequest |

每个符号使用 `xiao_runtime_http_` 前缀，返回 `int32_t`。参数位为零到六个 `const XiaoValue *`，其后固定为已初始化的独立 `XiaoValue *out` 和 `uint64_t capabilities`。每槽为 16 字节。 [声明](../../../../../core/rust/crates/xiao-runtime-abi/src/native_http.rs) · [实现](../../../../../core/rust/crates/xiao-runtime-http/src/abi_http.rs)

| 上游编号 | 符号后缀 | 输入 → 输出 | 宿主位 |
| ---: | --- | --- | ---: |
| 160 | `client_open` | 空 → 客户端 | 0 |
| 161 | `request` | 客户端、方法、URL、头、字节、期限 → 响应 | 0x008 |
| 162 | `request_tls` | 同上 → 响应 | 0x10a |
| 163 | `client_close` | 客户端 → none | 0x008 |
| 164 | `response_status` | 响应 → int | 0 |
| 165 | `response_headers` | 响应 → [[str]] | 0 |
| 166 | `response_body` | 响应 → [int] | 0 |
| 167 | `response_close` | 响应 → none | 0 |
| 168 | `server_listen` | 地址、端口 → 监听器 | 0x008 |
| 169 | `server_port` | 监听器 → int | 0 |
| 170 | `server_next` | 监听器、期限 → 请求 | 0x008 |
| 171 | `request_method` | 请求 → str | 0 |
| 172 | `request_target` | 请求 → str | 0 |
| 173 | `request_path` | 请求 → str | 0 |
| 174 | `request_headers` | 请求 → [[str]] | 0 |
| 175 | `request_body` | 请求 → [int] | 0 |
| 176 | `server_reply` | 请求、状态、头、字节 → none | 0x008 |
| 177 | `server_discard` | 请求 → none | 0x008 |
| 178 | `server_close` | 监听器 → none | 0x008 |

校验顺序覆盖外层槽、拥有线程和请求，然后按 network、clock、crypto 核对能力。启动授权与 C 实参掩码取交集。输出盒在内核发布前可恢复地分配，失败保留原值。close 与 discard 按代次清理，重复清理幂等。发布 C 探针在回环验证明文双向交换，另测授权交集及取消时 ABI 状态 8、进程退出 2。错误槽沿固定 Runtime 错误码传递。 [回环探针](probe.c) · [分配失败与归属测试](../../../../../core/rust/crates/xiao-runtime-http/src/abi_http_tests.rs)

## 元数据、归档与链接

原生元数据沿用 60 字节固定头，偏移 10 的小端 16 位字段加入 network 位 3，和原有 clock、crypto 取并集。带 network 的记录要求 ABI 下界 1.25、生成器至少 33。精确回归核对 `0x102 → 0x10a` 只改动第 10 字节，旧零值和仅密码位的解码沿既有路径。构建后对照实际 LLVM 可达符号复核映像内容和能力字段。 [元数据实现](../../../../../core/rust/crates/xiao-codegen-llvm/src/native_metadata.rs) · [兼容测试](../../../../../core/rust/crates/xiao-codegen-llvm/src/native_metadata_tests.rs)

打包器从 18B 可达调用闭包计算 `.xar` 字段 16 的能力，HTTP 对象使用 `.xiaoc` 既有依赖元数据保存同一掩码。纯本地操作、明文和 HTTPS 分别贡献 `0`、`0x008`、`0x10a`，HTTPS 加 stdout 为归档 `0x12a`。历史无能力条目的便携件沿原读取路径。读取器拒绝无效掩码及归档索引与对象能力条目不符。有效产物缺授权时报 `X06-RUNTIME-026`、退出 2、零用户事件。 [归档闭包](../../../../../core/rust/crates/xiao-driver/src/archive_closure.rs) · [便携元数据](../../../../../core/rust/crates/xiao-bytecode/src/xiaoc.rs)

19 个冻结符号归入 `http`，逐个独立链接均保留强释放入口。Windows HTTP 映像链接 WinSock、IP Helper 和系统 UCRT，VC Runtime 为静态链接。Darwin 链接参数登记 `libresolv`。Windows 验收核对发布映像的 COFF `Complete`、组件和符号，绑定同次产出的 exe 与 map 双摘要。 [组件](../../../../../core/rust/crates/xiao-codegen-llvm/src/artifact_components.rs) · [系统链接](../../../../../core/rust/crates/xiao-codegen-llvm/src/toolchain.rs) · [Windows 产物](windows-artifacts.json)

## 教程与复跑

| 示例 | 最小掩码 | 黄金 stdout（UTF-8、LF） | stderr / 退出 |
| --- | ---: | --- | --- |
| 明文客户端 | 0x02c | `200\n2\n` | 空 / 0 |
| TLS 客户端 | 0x12e | `200\n6\n` | 空 / 0 |
| 明文服务端 | 0x028 | `served /hello\n` | 空 / 0 |

双导入分别使用 B8-0 冻结源码及黄金字节。明文客户端直接执行发布映像。TLS 和服务端分别用同源、另建的 `b8-evidence` Runtime 执行固定证书及端口确认路径，三例同时链接和检查发布产物。回环 TLS 使用已有 B7 测试根、证书、固定验签墙钟和受控名称解析。 [冻结夹具](../entry-20261207-b8-0/tutorials/fixtures.json) · [原生验证源码](../../../../../core/rust/crates/xiao-driver/tests/support/b8_carrier.rs)

维护脚本接受 Windows MSVC x64、Linux GNU x64 和 macOS ARM64 本机目标。分别使用独立 Cargo 目标目录锁定构建 `-p xiao-runtime --release` 的默认库和 `--features b8-evidence` 库，保存 `--message-format=json-render-diagnostics` 日志。指定 `XIAO_RUNTIME_LIBRARY`、`XIAO_B8_FIXTURE_LIBRARY`、`XIAO_CLANG`、`XIAO_LLVM_AS`、`XIAO_LLC` 和 `XIAO_LLVM_NM`，调用脚本并传入 `--target`、`--output-dir`、`--runtime-build-log` 和 `--fixture-build-log`。 [维护入口](../../../../../tools/gates/b8-native.py)

## Windows 验收与平台记录

| 检查 | 结果 |
| --- | --- |
| 四条 B8-3B 精确入口与 B8-3A VM 复跑 | 每条 1 通过、0 失败、0 忽略 |
| 教程运行 | 6 次 VM、12 次原生，stdout 与冻结字节一致，stderr 为空，退出 0 |
| 工作区 | 213 组，2,016 通过、0 失败、89 忽略，需外部 LLVM 的本批教程另由精确入口执行 |
| Clippy、fmt、docs、UseDocs、layout、锁定 benchmark 构建、Git 空白检查 | 全部退出 0 |
| 文档覆盖率 | 总体 90.56%，公共 API 100% |
| 兼容与取消 | B8-3A HTTP 字节码回放退出 0，旧 ABI 原生映像预检退出 2。O3 服务端回环取消退出 2，零用户输出和回复字节 |

产物清单绑定各次运行所用映像、LLVM、map、黄金运行输出和便携件。Linux GNU x64 与 macOS ARM64 的本批原生差分已由 CI 运行 48222380758 的三平台作业实际执行并通过；Windows 侧另有本机产物记录。 [精确输出](exact-results.log) · [验证清单](verification.json)
