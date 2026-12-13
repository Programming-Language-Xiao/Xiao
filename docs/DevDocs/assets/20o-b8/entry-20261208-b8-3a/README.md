# B8-3A HTTP 语言与 VM 接线回执

实施基线为 `2d073487`，对应 B8-1 的 `fe1528c8` 和 B8-0 的 `17e456fb`。本批接通 HTTP/1.1 客户端、HTTPS 客户端和明文服务端的 Xiao 类型、IR、TAC 及 VM Runtime。 [冻结契约](../../../20o-b8-0-freeze.md) · [机器契约](../entry-20261207-b8-0/freeze.json) · [客户端内核](../entry-20261207-b8-1/README.md) · [服务端内核](../entry-20261207-b8-2/README.md)

## 编号与版本

| 编号 | 导出 | 必需能力 |
| --- | --- | --- |
| 160 | `client_open` | 0 |
| 161–163 | `request`、`request_tls`、`client_close` | `0x008`、`0x10a`、`0x008` |
| 164–167 | `response_status`、`response_headers`、`response_body`、`response_close` | 0 |
| 168–170 | `server_listen`、`server_port`、`server_next` | `0x008`、0、`0x008` |
| 171–175 | `request_method`、`request_target`、`request_path`、`request_headers`、`request_body` | 0 |
| 176–178 | `server_reply`、`server_discard`、`server_close` | `0x008` |

Runtime ABI 从 1.24 升至 1.25（65560 → 65561），生成器从 32 升至 33。标准库接口和 TAC ABI 均为 1，`.xiaoc` 与 `.xar` 容器为 1.0，归档索引为 1.1。编号 1–159 沿用原表，100 保留墓碑，179 为未知入口。19 个预留符号由声明生成，依冻结顺序为 `xiao_runtime_http_<name>`。 [intrinsics](../../../../../core/rust/crates/xiao-intrinsics/intrinsics.json)

| 句柄 | TAC 标签 | B8-3B 预留 C ABI 标签 |
| --- | ---: | ---: |
| `HttpClient` | 28 | 27 |
| `HttpResponse` | 29 | 28 |
| `HttpServer` | 30 | 29 |
| `HttpRequest` | 31 | 30 |

## 双导入、所有权与运行控制

`std.http` 与 `stdlib.http` 归一为 `stdlib.http`。冻结签名均为必填，`[[str]]` 用作头，`[int]` 用作字节。同名普通包仍按所属包加载。内在入口校验规范模块身份。 [标准库包装](../../../../../stdlib/http.xiao)

四类句柄在所属线程和请求的局部槽、参数和返回值间传递。赋值共享强引用与同一代次，关闭或丢弃使同代访问失效。重复清理幂等，槽复用后旧令牌不能影响新代次。客户池关闭后，已交付响应独立存活。开始回复消耗该代请求的回复权，写前参数错误可修正。最后一个引用释放或 VM 请求退出时回收内核资源。 [值槽适配](../../../../../core/rust/crates/xiao-runtime-http/src/http/vm.rs)

静态与 VM 边界拦截常量、容器、捕获、动态装箱、比较、显示和日志。跨线程或 XCON 传递给出 `X06-RUNTIME-010`，值槽类型错误给出 `X06-RUNTIME-002`，异请求或已销毁代次给出 `X06-RUNTIME-025`。网络位为 3，HTTPS 依次检查 network、clock、crypto。缺位给出 `X06-RUNTIME-026`。默认掩码为 `0x07f`，已知掩码为 `0x1ff`。结果在内核的额度和复查内构造后交付。VM 将根控制与子任务令牌传入同步等待，在处理器安全点清退达到原交换期限的回复权。

## 教程与负例矩阵

| 入口 | 两种导入的最小掩码 | 黄金 stdout（UTF-8、LF） | stderr / 退出 |
| --- | --- | --- | --- |
| 回环 HTTP | `0x02c` | `200\n2\n` | 空 / 0 |
| 隔离 HTTPS | `0x12e` | `200\n6\n` | 空 / 0 |
| 明文服务端 | `0x028` | `served /hello\n` | 空 / 0 |

源码以 `.xiao.txt` 保存在夹具目录，测试按原始 Xiao 源码编译。精确入口 `b8_3a_http_vm` 核对冻结源码和黄金摘要、标准库模块的唯一加载事件及线上状态、长度和正文。HTTPS 测试构建将固定名称映射到回环，使用 B7 的固定 CA、墙钟和 TLS 1.3 验证路径。服务端通过宿主的绑定确认得知端口。 [冻结夹具清单](../entry-20261207-b8-0/tutorials/fixtures.json) · [明文源码](../../../../../tests/fixtures/docs/http/client.xiao.txt) · [HTTPS 源码](../../../../../tests/fixtures/docs/http/client-tls.xiao.txt) · [服务端源码](../../../../../tests/fixtures/docs/http/server.xiao.txt) · [精确入口](../../../../../core/rust/crates/xiao-driver/tests/20o_b8_vm.rs)

| 负例或生命周期 | 观察 |
| --- | --- |
| 四种句柄进入容器、常量、捕获、比较、输出、日志或跨线程实参 | 前端拒绝，退出 1 |
| 缺 network、clock 或 crypto | 缺位退出 3，`X06-RUNTIME-026`。无 network 时未建立监听 |
| 回环响应长度冲突 | `HTTP_PROTOCOL`，退出 3，零用户输出 |
| 错误值槽、XCON、异请求 | 分别返回 002、010、025 |
| 别名关闭及槽复用 | 旧代次访问返回 025，同代清理幂等。客户池释放后响应副本独立保持 |
| 请求回复、重试与清退 | 错误头行允许修正，成功回复消费请求。处理器达到原期限后清退且线上回复为零。另一监听器保持可用。请求退出后监听端口可重绑 |
| 普通包与私有入口 | 普通包使用独立定义。尝试调用私有入口时，包加载报告中保留未定义名称诊断 |

## 便携载体兼容

| 生产 → 消费 | 既有模块 `.xiaoc` | 既有模块 `.xar` |
| --- | --- | --- |
| 32 → 32、33 → 33 | 退出 0 | 退出 0 |
| 32 → 33、33 → 32 | 退出 2、`X11-XIAOC-001` | 退出 2、`X17-XAR-007` |

两代用既有正则入口冷写、热命中并移走源码，共回放八次。生成器 33 的 HTTP 本地操作另做两次 `.xiaoc` 删源回放，旧核预检拒绝，同代核正常执行。所有拒绝均为零用户事件。HTTP 模块指纹与 intrinsic 声明摘要进入现有依赖字段。 [回放脚本](replay-matrix.py) · [兼容矩阵](compatibility.json)

Windows MSVC x64 和 Linux GNU x64 的精确入口各为 1 项通过、0 失败、0 忽略。 [精确输出](exact-results.log)

Windows 工作区以测试优化级别 1 和两个测试线程运行，2,013 项通过、0 失败、88 项既有忽略。Clippy、fmt、文档覆盖率、docs、UseDocs、layout、benchmark 锁定构建和 Git 空白检查均退出 0。文档覆盖率为 90.56%，公共 API 为 100%。 [验证记录](verification.json)

## B8-3B 交接

B8-3B 接续 LLVM 静态和动态降低、C ABI 标签与入口符号、归档可达能力、原生元数据、链接、COFF 身份检查、删源归档和原生 O0/O3 教程。交接时使用同一套冻结签名、值槽错误顺序与请求清退路径。本批的原生消费处只处理新增类型的穷尽匹配，原生方法值槽以结构化错误拒绝 HTTP 标签。兼容回放使用旧模块归档验证通用载体逻辑。

待补证据包括 Darwin ARM64 原生宿主的 VM 实跑、HTTP 专用原生和归档矩阵、受控宿主有序排空、三平台性能和独立 HTTP 安全审阅。 [验证记录](verification.json)
