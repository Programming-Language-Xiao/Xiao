# B8-1 Runtime HTTP 客户端回执

入口提交为 `3b3fe53695589a1e540bf07b07efea8f43d9a3aa`，基线树为 `b93b98ea3ac11262223f117394787da4f82b6dbf`。B8-1 交付 Runtime 请求内的 HTTP/1.1 客户端私有入口。产品 API、语言承载、服务端及发布验收由后续批次处理。 [冻结契约](../../../20o-b8-0-freeze.md) · [实现规划](../../../20o-b8-http-plan.md#b8-1http-客户端) · [B8-0B 签收](../entry-20261207-b8-0b/signoff.json)

## 实现映射

| 冻结范围 | 实现 |
| --- | --- |
| 能力、归属与发布 | Runtime 请求拥有 client 与响应代际。入口按所有权、network、HTTPS 的 clock 和 crypto、B3 检查点、句柄与参数检查顺序执行。单 client 活跃交换 1、队列 0。完整响应通过末次检查点后登记，响应可独立于 client 生命周期。 |
| URL 与出站 | 只收小写 scheme 和 ASCII URL，拒绝 userinfo、fragment、非规范 IP、IDNA、非法端口、控制字节和非法路径转义。Host、DNS 与 B7 SNI 使用同一规范名，保留路径和查询原始字节。方法、字段及生成的定长头在可拨号之前完成预检。 |
| HTTP/1.1 framing | 原始 CRLF 和线长守卫收齐一段头，由 httparse 解析一次。Runtime 检查单值字段、CL/TE 冲突、无体边界和分块结束，块尺寸由同一依赖解析。响应体上限 256 KiB，已有额外字节和失败交换触发销毁。 |
| DNS 与 TCP | 静态 c-ares 由调用线程轮询。每次 DNS 名请求取得一份当次 A/AAAA 快照，验证 16 条记录上限及全部地址。数值拨号至多顺序尝试两次，仅限 TCP 未建立。核对真实 peer 和池 checkout 地址。 |
| B7 TLS、期限与取消 | HTTPS 经过 B7 TLS 1.3 固定根、DNS SAN/SNI 和 `http/1.1` ALPN。共享根、总期限、阶段期限、读写进度窗和连接寿命。通知令牌直接唤醒宿主 poll，回调入口沿 B3 返回原身份。DNS 先取消并销毁 channel，再释放套接字预约。 |
| 连接池与 drain | 池按请求/client 代际、scheme、规范主机、端口、IP 及固定 TLS 策略/根/ALPN 使用。每主机 4 连接、2 空闲，全进程 8 空闲。显式关闭执行 B7 通知清退，受控宿主停机收回空闲连接并给已运行交换最多 2 秒。 |
| 错误、敏感数据与策略 | 捕获固定错误类别，句柄 Debug 只显示类型。原始 URL、地址、头值、正文和供应商错误不进入诊断。3xx 原样交付，重定向与请求重试计数为零，环境代理、Cookie jar、解压和 TLS 降级关闭。 |

[Runtime 源码与目录说明](../../../../../core/rust/crates/xiao-runtime-http/src/http/README.md)

## 测试矩阵

统一入口 `http::client::tests::b8_1_http_client`。HTTP、DNS、TLS 对端均用回环。TLS 夹具借用 B7 固定证书，保留默认 WebPKI 验证并分别注入测试根、有效墙钟和过期墙钟。

| 编号 | 回环或内核断言 |
| --- | --- |
| 正例 | 定长发送与完整物化，头排序与重复 Set-Cookie 保序，分块，HEAD 元数据长度，205 零体，3xx 原样及凭据归属，256 KiB 双向边界。 |
| N01–N02 | 响应 Host、两种 CL/TE 顺序、重复 CL、合并列表、符号和前导零，拒绝时零发布、关闭与零池归还。服务端入站 Host 由 B8-2 覆盖。 |
| N03–N04 | 裸 LF、前导空行、obs-fold、冒号前空白、控制字节、尺寸溢出、扩展、声明或实际 Trailer、非规范或残缺末块。 |
| N05–N07 | 头数、长度、词法与协议错误优先级，旧版、1xx、Expect、204/205 约束、无定界、EOF 与可见尾随字节。 |
| N08 | 请求注入、保留头、URL 和方法拒绝、超限，发送前没有 DNS、socket、poll 或传输。 |
| N09 | 本地 TLS 正常验证与连接复用、关闭通知，未认证 EOF、响应截断、名称错误、未知根、过期、ALPN 错误和 TLS 1.2 拒绝。 |
| N10 | 拒绝混合地址集合、归一 mapped 地址、16 条之后的记录，DNS 快照保留时复用原 socket，快照变化后回收旧 socket 并拨 IPv6。 |
| N11 | 0、`0x008`、`0x00a`、`0x10a` 能力组合。检查归属、能力和根取消的优先级，核对缺位入口宿主调用计数和回环监听状态。 |
| 控制与资源 | DNS 实际唤醒、阶段/总期限、根及子任务身份、真实描述符关闭、无迟到拨号、保留响应与 client 配额、速率窗、16 次连接寿命、空闲池及 drain。 |

[精确测试源码](../../../../../core/rust/crates/xiao-runtime-http/src/http/client/tests.rs)

## 依赖与验证

- 两份锁的包增量分别为 workspace 14、benchmark 15，保留既有版本。httparse 1.10.1 增加 Runtime 依赖边。静态 c-ares 由 `c-ares 13.1.0` 和 `c-ares-sys 13.0.0` 内置原生 1.34.9。Windows 复用闭包中的 windows-sys 0.61.2 WinSock 接口。 [锁、许可与公告](dependencies.json)
- RustSec 固定快照复核两份实际锁，零漏洞、零提示。原生 c-ares 2026-10-20 公告的修复版为 1.34.9，许可原文与源码摘要沿 B8-0A 归档。 [前置供给证据](../entry-20261207-b8-0a/dependencies.json)
- Windows MSVC x64 与 Linux GNU x64 的精确用例均为 1 passed、0 failed、0 ignored。Linux 使用只启用回环的网络命名空间。Darwin ARM64 交叉链接完成。文档覆盖率门禁为 90.59%，公共 API 为 100%。 [精确输出摘录](exact-results.log) · [验证与重试](verification.json)
- Windows workspace 复跑退出 0，合计 2,011 通过、0 失败、88 条既有忽略。Clippy、fmt、docs、UseDocs、layout、benchmark 锁定构建及 Git 空白检查均退出 0。 [验证与重试](verification.json)

## 未覆盖

- 本批运行环境没有 Darwin ARM64 原生宿主。前置批次的原生探针属于 B8-0B。三平台产品二进制、运行路线和性能样本由后续批次取证。
- 本地验收覆盖实际 DNS 和读取等待取消。无进展写入、连接中取消、高并发进程内存压测、分配失败注入、独立 HTTP 安全审阅仍待补证。
- 全无调用时没有后台线程。空闲连接到期后不可借出，闲置 socket 由下一次池操作、停机信号或 Runtime 请求退出回收。
